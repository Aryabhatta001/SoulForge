//! Draft static inventory v2 inspection, separate from committed v1 IR.
use super::{JobStore, directory, exists, read_file};
use crate::project::{JobState, SourceSnapshot, SymbolKind, invalid, sha256};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::io;

const MAX_BYTES: usize = 16_000_000;
const MAX_ROWS: usize = 100_000;
const MAX_TEXT: usize = 65_536;
const MAX_VALUES: usize = 4096;

fn nullable<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    Option::deserialize(deserializer)
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct InventoryV2 {
    version: String,
    job_id: String,
    sha256: String,
    analyzer_python_version: String,
    symbols: Vec<Symbol>,
    entry_points: Vec<EntryPoint>,
    cli_arguments: Vec<CliArgument>,
    imports: Vec<Import>,
    dynamic_imports: Vec<DynamicImport>,
    side_effects: Vec<SideEffect>,
    unknowns: Vec<Unknown>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Symbol {
    id: u32,
    kind: SymbolKind,
    name: String,
    qualified_name: String,
    #[serde(deserialize_with = "nullable")]
    parent_id: Option<u32>,
    line: u32,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum EntryKind {
    MainGuard,
    ArgparseParser,
    ArgparseParseArgs,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct EntryPoint {
    kind: EntryKind,
    api: String,
    line: u32,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct CliArgument {
    flags: Vec<String>,
    #[serde(rename = "type", deserialize_with = "nullable")]
    type_name: Option<String>,
    default: Value,
    #[serde(deserialize_with = "nullable")]
    required: Option<bool>,
    #[serde(deserialize_with = "nullable")]
    help: Option<String>,
    line: u32,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum ImportClassification {
    Stdlib,
    Relative,
    ThirdParty,
    Unresolved,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Import {
    module: String,
    names: Vec<String>,
    classification: ImportClassification,
    line: u32,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct DynamicImport {
    api: String,
    #[serde(deserialize_with = "nullable")]
    target: Option<String>,
    line: u32,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum SideEffectCategory {
    File,
    Process,
    Network,
    Environment,
    EvalExec,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct SideEffect {
    category: SideEffectCategory,
    api: String,
    line: u32,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Unknown {
    line: u32,
    reason: String,
}

fn text(value: &str) -> bool {
    value.len() <= MAX_TEXT
}

fn label(value: &str) -> bool {
    !value.trim().is_empty() && text(value)
}

fn text_list(values: &[String]) -> bool {
    values.len() <= MAX_VALUES && values.iter().all(|value| text(value))
}

fn ordered(lines: impl Iterator<Item = u32>, source: &SourceSnapshot) -> bool {
    let mut previous = 0;
    for line in lines {
        if line == 0 || line < previous || line > source.lines {
            return false;
        }
        previous = line;
    }
    true
}

impl InventoryV2 {
    fn validate(&self, job_id: &str, source: &SourceSnapshot) -> io::Result<()> {
        if self.version != "2" || self.job_id != job_id || self.sha256 != source.sha256 {
            return Err(invalid(
                "inventory v2 identity differs from the committed job/source",
            ));
        }
        let version: Vec<&str> = self.analyzer_python_version.split('.').collect();
        if version.len() != 3
            || version
                .iter()
                .any(|v| v.is_empty() || v.len() > 4 || !v.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(invalid("invalid analyzer version metadata"));
        }
        let rows = [
            self.symbols.len(),
            self.entry_points.len(),
            self.cli_arguments.len(),
            self.imports.len(),
            self.dynamic_imports.len(),
            self.side_effects.len(),
            self.unknowns.len(),
        ];
        if rows.iter().sum::<usize>() > MAX_ROWS {
            return Err(invalid("inventory v2 exceeds row limit"));
        }
        if !ordered(self.symbols.iter().map(|r| r.line), source)
            || !ordered(self.entry_points.iter().map(|r| r.line), source)
            || !ordered(self.cli_arguments.iter().map(|r| r.line), source)
            || !ordered(self.imports.iter().map(|r| r.line), source)
            || !ordered(self.dynamic_imports.iter().map(|r| r.line), source)
            || !ordered(self.side_effects.iter().map(|r| r.line), source)
            || !ordered(self.unknowns.iter().map(|r| r.line), source)
        {
            return Err(invalid(
                "inventory v2 contains invalid or unordered source lines",
            ));
        }
        for (index, symbol) in self.symbols.iter().enumerate() {
            if symbol.id as usize != index || !label(&symbol.name) || !label(&symbol.qualified_name)
            {
                return Err(invalid("invalid inventory v2 symbol fields or identity"));
            }
            let parent = match symbol.parent_id {
                Some(parent) if (parent as usize) < index => {
                    let parent = &self.symbols[parent as usize];
                    if matches!(parent.kind, SymbolKind::Import | SymbolKind::ImportFrom) {
                        return Err(invalid("inventory v2 parent is not a scope"));
                    }
                    Some(parent)
                }
                Some(_) => return Err(invalid("inventory v2 parent must precede its child")),
                None => None,
            };
            let valid_qualified =
                if matches!(symbol.kind, SymbolKind::Import | SymbolKind::ImportFrom) {
                    // Current producer does not prefix imports nested within scopes.
                    symbol.qualified_name == symbol.name
                } else if let Some(parent) = parent {
                    symbol
                        .qualified_name
                        .strip_prefix(parent.qualified_name.as_str())
                        .and_then(|suffix| suffix.strip_prefix('.'))
                        == Some(symbol.name.as_str())
                } else {
                    symbol.qualified_name == symbol.name
                };
            if !valid_qualified {
                return Err(invalid(
                    "inventory v2 qualified name differs from parent scope",
                ));
            }
        }
        for entry in &self.entry_points {
            let expected = match entry.kind {
                EntryKind::MainGuard => "__name__ == \"__main__\"",
                EntryKind::ArgparseParser => "argparse.ArgumentParser",
                EntryKind::ArgparseParseArgs => "parse_args",
            };
            if entry.api != expected {
                return Err(invalid("invalid inventory v2 entry point API"));
            }
        }
        for arg in &self.cli_arguments {
            if !text_list(&arg.flags)
                || arg
                    .type_name
                    .as_deref()
                    .is_some_and(|value| !matches!(value, "str" | "int" | "float" | "bool"))
                || arg.help.as_deref().is_some_and(|value| !text(value))
                || match &arg.default {
                    Value::String(value) => !text(value),
                    Value::Object(_) | Value::Array(_) => true,
                    _ => false,
                }
            {
                return Err(invalid("invalid inventory v2 CLI argument"));
            }
        }
        for import in &self.imports {
            if !text(&import.module)
                || import.names.is_empty()
                || !text_list(&import.names)
                || import.names.iter().any(|name| !label(name))
                || (import.module.is_empty()
                    && !matches!(import.classification, ImportClassification::Unresolved))
                || (import.module.starts_with('.')
                    != matches!(import.classification, ImportClassification::Relative))
            {
                return Err(invalid("invalid inventory v2 import"));
            }
        }
        for dynamic in &self.dynamic_imports {
            if !matches!(
                dynamic.api.as_str(),
                "__import__" | "importlib.import_module"
            ) || dynamic.target.as_deref().is_some_and(|value| !text(value))
            {
                return Err(invalid("invalid inventory v2 dynamic import"));
            }
        }
        if self.side_effects.iter().any(|row| !label(&row.api))
            || self.unknowns.iter().any(|row| !label(&row.reason))
        {
            return Err(invalid("invalid inventory v2 observation"));
        }
        Ok(())
    }
}

/// A scoped draft inspection of an uncommitted producer file, never v1 IR.
#[derive(Debug, Serialize)]
pub struct InventoryV2Inspection {
    version: &'static str,
    kind: &'static str,
    revision: u64,
    inventory_sha256: String,
    authority: &'static str,
    qualification: &'static str,
    inventory: InventoryV2,
}

impl JobStore {
    pub fn inspect_inventory_v2(&self) -> io::Result<InventoryV2Inspection> {
        let lock = self.project.join(".soulforge/lock");
        if exists(&lock)? {
            return Err(invalid("job has an observed writer lock"));
        }
        let project = self.project()?;
        if project.state == JobState::Imported
            || project.active_action.is_some()
            || project.ir.is_none()
        {
            return Err(invalid(
                "inventory v2 requires committed v1 analysis and no unfinished action",
            ));
        }
        directory(&self.artifacts)?;
        let path = self.artifacts.join("inventory.json");
        let bytes = read_file(&path, MAX_BYTES)?;
        let inventory: InventoryV2 = serde_json::from_slice(&bytes).map_err(invalid)?;
        inventory.validate(&project.id, &project.source)?;
        directory(&self.artifacts)?;
        if self.project()? != project || exists(&lock)? || read_file(&path, MAX_BYTES)? != bytes {
            return Err(invalid("job or inventory changed during inspection"));
        }
        Ok(InventoryV2Inspection {
            version: "1",
            kind: "inventory_v2_inspection",
            revision: project.revision,
            inventory_sha256: sha256(&bytes),
            authority: "none",
            qualification: "Draft static observations only; producer authenticity, evidence accuracy, compatibility, permissions and approval are not established. Inventory is not committed v1 IR; no operation is authorized. Inspection is not atomic.",
            inventory,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn proposal_example_and_current_nested_import_convention_are_distinct_from_v1() {
        let mut sample: Value = serde_json::from_slice(include_bytes!(
            "../../../../intelligence/proposals/inventory-v2.example.json"
        ))
        .unwrap();
        // Structural unit fixture only; actual source binding is tested via JobStore.
        let snapshot = SourceSnapshot {
            path: "source.py".into(),
            sha256: sample["sha256"].as_str().unwrap().to_owned(),
            bytes: 852,
            lines: 32,
        };
        let validate = |value: &Value| {
            let report: InventoryV2 = serde_json::from_value(value.clone()).unwrap();
            report.validate("sample-report-cli", &snapshot)
        };
        assert!(validate(&sample).is_ok());
        // Nested imports keep their unparsed name, not a parent-qualified prefix.
        sample["symbols"][7] = json!({
            "id": 7, "kind": "Import", "name":"import os",
            "qualified_name":"import os", "parent_id":6, "line":10
        });
        assert!(validate(&sample).is_ok());
        sample["symbols"][7]["qualified_name"] = json!("ReportWriter.import os");
        assert!(validate(&sample).is_err());
        sample["symbols"][7]["qualified_name"] = json!("import os");
        sample["symbols"][7]["parent_id"] = json!(0); // import, not a scope
        assert!(validate(&sample).is_err());
    }
}

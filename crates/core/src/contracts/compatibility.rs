//! Deterministic supplied-observation comparator. No program execution or verification attestation.
use super::{ContractError, read_regular_file};
use crate::project::{is_digest, sha256};
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{Error as _, MapAccess, SeqAccess, Visitor},
};
use serde_json::{Map, Value};
use std::{collections::BTreeMap, fmt, path::Path};

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Format {
    Utf8Exact,
    JsonValue,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileEvidence {
    path: String,
    sha256: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Observation {
    invocation_sha256: String,
    exit_code: i32,
    stdout: String,
    stderr: String,
    files: Vec<FileEvidence>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Evidence {
    version: String,
    case_id: String,
    stdout_format: Format,
    expected: Observation,
    candidate: Observation,
}
#[derive(Debug, Serialize)]
pub struct CompatibilityReport {
    pub version: &'static str,
    pub case_id: String,
    pub evidence_sha256: String,
    pub matches: bool,
    pub differences: Vec<&'static str>,
    pub authority: &'static str,
    pub qualification: &'static str,
}
fn key(s: &str) -> bool {
    (1..=48).contains(&s.len())
        && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}
fn file_label(s: &str) -> bool {
    if s.len() > 128 {
        return false;
    }
    let Some((stem, extension)) = s.rsplit_once('.') else {
        return false;
    };
    matches!(extension, "json" | "csv" | "txt") && stem.split('/').all(key)
}
fn validate(o: &Observation) -> Result<BTreeMap<&str, &str>, ContractError> {
    if !is_digest(&o.invocation_sha256)
        || o.stdout.len() > 16 * 1024
        || o.stderr.len() > 16 * 1024
        || o.files.len() > 32
    {
        return Err(ContractError::Invalid(
            "invalid observation size or invocation digest",
        ));
    }
    let mut files = BTreeMap::new();
    for f in &o.files {
        if !file_label(&f.path)
            || !is_digest(&f.sha256)
            || files.insert(f.path.as_str(), f.sha256.as_str()).is_some()
        {
            return Err(ContractError::Invalid(
                "invalid or duplicate logical output file label",
            ));
        }
    }
    Ok(files)
}

// Do not silently collapse duplicate JSON object keys. Numeric Value equality
// retains JSON representation semantics provided by serde_json, no coercion.
struct Strict(Value);
impl<'de> Deserialize<'de> for Strict {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Strict;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("ordinary JSON value without duplicate keys")
            }
            fn visit_bool<E: serde::de::Error>(self, v: bool) -> Result<Strict, E> {
                Ok(Strict(Value::Bool(v)))
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Strict, E> {
                Ok(Strict(Value::Number(v.into())))
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Strict, E> {
                Ok(Strict(Value::Number(v.into())))
            }
            fn visit_f64<E: serde::de::Error>(self, _v: f64) -> Result<Strict, E> {
                Err(E::custom(
                    "fractional or exponent JSON numbers are not in this exact integer subset",
                ))
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Strict, E> {
                Ok(Strict(Value::String(v.into())))
            }
            fn visit_string<E: serde::de::Error>(self, v: String) -> Result<Strict, E> {
                Ok(Strict(Value::String(v)))
            }
            fn visit_unit<E: serde::de::Error>(self) -> Result<Strict, E> {
                Ok(Strict(Value::Null))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Strict, A::Error> {
                let mut items = Vec::new();
                while let Some(Strict(v)) = seq.next_element::<Strict>()? {
                    items.push(v);
                }
                Ok(Strict(Value::Array(items)))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Strict, A::Error> {
                let mut items = Map::new();
                while let Some((key, Strict(v))) = map.next_entry::<String, Strict>()? {
                    if items.insert(key, v).is_some() {
                        return Err(A::Error::custom("duplicate JSON object key"));
                    }
                }
                Ok(Strict(Value::Object(items)))
            }
        }
        d.deserialize_any(V)
    }
}

pub fn compare_observations(path: &Path) -> Result<CompatibilityReport, ContractError> {
    let bytes = read_regular_file(path, 128 * 1024)?;
    if bytes.len() > 128 * 1024 {
        return Err(ContractError::Invalid(
            "observation evidence exceeds 128 KiB",
        ));
    }
    let e: Evidence = serde_json::from_slice(&bytes)?;
    if e.version != "1" || !key(&e.case_id) {
        return Err(ContractError::Invalid(
            "invalid observation version or case ID",
        ));
    }
    let expected = validate(&e.expected)?;
    let candidate = validate(&e.candidate)?;
    if e.expected.invocation_sha256 != e.candidate.invocation_sha256 {
        return Err(ContractError::Invalid(
            "observations do not share invocation identity",
        ));
    }
    let mut differences = Vec::new();
    if e.expected.exit_code != e.candidate.exit_code {
        differences.push("exit_code");
    }
    let stdout_equal = match e.stdout_format {
        Format::Utf8Exact => e.expected.stdout == e.candidate.stdout,
        Format::JsonValue => {
            let a: Strict = serde_json::from_str(&e.expected.stdout).map_err(|_| {
                ContractError::Invalid("expected stdout is not supported strict JSON")
            })?;
            let b: Strict = serde_json::from_str(&e.candidate.stdout).map_err(|_| {
                ContractError::Invalid("candidate stdout is not supported strict JSON")
            })?;
            a.0 == b.0
        }
    };
    if !stdout_equal {
        differences.push("stdout");
    }
    if e.expected.stderr != e.candidate.stderr {
        differences.push("stderr");
    }
    if expected.keys().ne(candidate.keys()) {
        differences.push("file_set");
    }
    if expected
        .iter()
        .any(|(key, d)| candidate.get(key).is_some_and(|other| other != d))
    {
        differences.push("file_digest");
    }
    Ok(CompatibilityReport {
        version: "1",
        case_id: e.case_id,
        evidence_sha256: sha256(&bytes),
        matches: differences.is_empty(),
        differences,
        authority: "none",
        qualification: "Comparison of supplied observations only. Exact UTF-8 or strict integer-only JSON stdout, exact stderr, exit and reported file hashes. No execution, observation capture, file reading, unsupported format equivalence, or independent verification claim.",
    })
}

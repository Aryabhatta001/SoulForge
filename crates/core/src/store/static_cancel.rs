//! Revision-bound cooperative cancellation for the contained static supervisor.
use super::{JobStore, JobWriter, directory, exists};
use crate::project::{EventData, JobAction, JobEvent, Project, invalid, sha256};
use serde::Serialize;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StaticCancelPlan {
    pub version: &'static str,
    pub kind: &'static str,
    pub authority: &'static str,
    pub job_id: String,
    pub revision: u64,
    pub action: JobAction,
    pub source_sha256: String,
    pub approval_sha256: String,
    pub lock_observed: bool,
    pub supervisor_ready_observed: bool,
    pub request_observed: bool,
    pub supervisor_acknowledged: bool,
    pub termination_proven: bool,
}

struct Markers {
    root: PathBuf,
    digest: String,
}
impl Markers {
    fn named(&self, kind: &str) -> PathBuf {
        self.root
            .join(format!("static-cancel-v1-{kind}-{}", self.digest))
    }

    fn observed(&self, kind: &str) -> io::Result<bool> {
        directory(&self.root)?;
        let path = self.named(kind);
        if !exists(&path)? {
            return Ok(false);
        }
        directory(&path)?;
        if fs::read_dir(&path)?.next().is_some() {
            return Err(invalid("unexpected cancellation marker contents"));
        }
        Ok(true)
    }

    fn create(&self, kind: &str) -> io::Result<()> {
        directory(&self.root)?;
        fs::create_dir(self.named(kind))
    }
}

fn identity(
    root: &Path,
    project: &Project,
    records: &[JobEvent],
) -> io::Result<(JobAction, Markers)> {
    let action = project
        .active_action
        .filter(|a| matches!(a, JobAction::Analyze | JobAction::Draft))
        .ok_or_else(|| invalid("no unfinished static action"))?;
    let started = records
        .last()
        .filter(|record| {
            record.sequence == project.revision
                && record.job_id == project.id
                && matches!(&record.event, EventData::Started { action: a } if *a == action)
        })
        .ok_or_else(|| invalid("no matching committed start"))?;
    // Hash the canonical workspace and exact start event; never emit the path.
    let bytes = serde_json::to_vec(&(
        "soulforge_static_cancel_v1",
        fs::canonicalize(root)?,
        started,
        &project.source.sha256,
    ))
    .map_err(invalid)?;
    Ok((
        action,
        Markers {
            root: root.to_path_buf(),
            digest: sha256(&bytes),
        },
    ))
}

impl JobStore {
    /// A trusted-local observation, not liveness, cancellation, or resume proof.
    pub fn static_cancel_plan(&self) -> io::Result<StaticCancelPlan> {
        let root = self.project.join(".soulforge");
        directory(&root)?;
        let lock = root.join("lock");
        let locked_first = exists(&lock)?;
        let project = self.project()?;
        let records = self.records()?;
        let (action, markers) = identity(&root, &project, &records)?;
        let ready = markers.observed("ready")?;
        let requested = markers.observed("request")?;
        let acknowledged = markers.observed("ack")?;
        if acknowledged && !requested {
            return Err(invalid("cancellation acknowledgement lacks request"));
        }
        if self.project()? != project || self.records()? != records {
            return Err(invalid(
                "static action changed during cancellation inspection",
            ));
        }
        Ok(StaticCancelPlan {
            version: "1",
            kind: "static_cancel_plan",
            authority: "request_only",
            job_id: project.id,
            revision: project.revision,
            action,
            source_sha256: project.source.sha256,
            approval_sha256: markers.digest,
            lock_observed: locked_first && exists(&lock)?,
            supervisor_ready_observed: ready,
            request_observed: requested,
            supervisor_acknowledged: acknowledged,
            termination_proven: false,
        })
    }

    /// Publish only an immutable request marker; never signal a PID or clear a lock.
    pub fn request_static_cancel(
        &self,
        approve: bool,
        digest: &str,
    ) -> io::Result<StaticCancelPlan> {
        let plan = self.static_cancel_plan()?;
        if !approve
            || !plan.lock_observed
            || !plan.supervisor_ready_observed
            || plan.approval_sha256 != digest
        {
            return Err(invalid(
                "current contained static action and exact cancellation approval required",
            ));
        }
        if !plan.request_observed {
            let root = self.project.join(".soulforge");
            let markers = Markers {
                root,
                digest: plan.approval_sha256.clone(),
            };
            match markers.create("request") {
                Ok(()) => {}
                Err(e)
                    if e.kind() == io::ErrorKind::AlreadyExists
                        && markers.observed("request")? => {}
                Err(e) => return Err(e),
            }
        }
        // A completion race may have won. Never report a stop from this receipt.
        self.static_cancel_plan()
    }
}

/// A ticket held by the same writer that started the action.
pub struct StaticCancelTicket {
    markers: Markers,
}
impl StaticCancelTicket {
    pub fn requested(&self) -> io::Result<bool> {
        self.markers.observed("request")
    }

    /// Persist only the owning supervisor's observation, not a stop receipt.
    pub fn acknowledge_request(&self) -> io::Result<bool> {
        if !self.requested()? {
            return Ok(false);
        }
        if !self.markers.observed("ack")? {
            self.markers.create("ack")?;
        }
        Ok(true)
    }
}
impl JobWriter {
    /// Only the contained supervisor calls this after committing its start.
    pub fn prepare_static_cancel(&self) -> io::Result<StaticCancelTicket> {
        let project = self.store.project()?;
        let (_, markers) = identity(
            &self.store.project.join(".soulforge"),
            &project,
            &self.store.records()?,
        )?;
        if markers.observed("request")? {
            return Err(invalid("preexisting cancellation marker"));
        }
        markers.create("ready")?;
        Ok(StaticCancelTicket { markers })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_active_action_request_preserves_journal_and_fails_closed() {
        let tmp = tempfile::tempdir().unwrap();
        let workspace = tmp.path().join("workspace");
        crate::init_workspace(&workspace).unwrap();
        let input = tmp.path().join("fixture.py");
        fs::write(&input, b"print('fixture')\n").unwrap();
        let store = JobStore::import(&workspace, "demo", &input).unwrap();
        assert!(store.static_cancel_plan().is_err());
        let writer = store.writer().unwrap();
        writer.start_worker_action(JobAction::Analyze).unwrap();
        let initial = store.static_cancel_plan().unwrap();
        assert!(!initial.supervisor_ready_observed);
        assert!(
            store
                .request_static_cancel(true, &initial.approval_sha256)
                .is_err()
        );
        let ticket = writer.prepare_static_cancel().unwrap();
        let plan = store.static_cancel_plan().unwrap();
        assert!(plan.lock_observed && plan.supervisor_ready_observed);
        assert!(!ticket.requested().unwrap());
        let events = store.events().unwrap();
        assert!(
            store
                .request_static_cancel(false, &plan.approval_sha256)
                .is_err()
        );
        assert!(store.request_static_cancel(true, "bad").is_err());
        assert!(
            store
                .request_static_cancel(true, &plan.approval_sha256)
                .unwrap()
                .request_observed
        );
        assert!(
            store
                .request_static_cancel(true, &plan.approval_sha256)
                .unwrap()
                .request_observed
        );
        assert!(ticket.requested().unwrap());
        assert!(!store.static_cancel_plan().unwrap().supervisor_acknowledged);
        assert!(ticket.acknowledge_request().unwrap());
        assert!(ticket.acknowledge_request().unwrap());
        assert!(store.static_cancel_plan().unwrap().supervisor_acknowledged);
        assert_eq!(store.events().unwrap(), events);
        assert!(!store.static_cancel_plan().unwrap().termination_proven);
        drop(writer);
        assert!(!store.static_cancel_plan().unwrap().lock_observed);
        assert!(
            store
                .request_static_cancel(true, &plan.approval_sha256)
                .is_err()
        );
        assert!(
            store
                .writer()
                .unwrap()
                .start_worker_action(JobAction::Analyze)
                .is_err()
        );
    }
}

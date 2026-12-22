"""Project-scoped experience memory for approved repair lessons (roadmap 0.1.3)."""
from dataclasses import asdict, dataclass
from hashlib import sha256
import json


@dataclass(frozen=True)
class LessonRecord:
    """An auditable, project-local candidate or approved lesson linked to evidence."""

    lesson_id: str
    project_id: str
    diagnostic_fingerprint: str
    summary: str
    evidence_ref: str
    approved: bool = False
    revoked: bool = False


class ExperienceStore:
    """In-memory project-scoped lesson store preventing cross-project leakage."""

    def __init__(self, project_id: str) -> None:
        if not isinstance(project_id, str) or not project_id.strip():
            raise ValueError("project_id must be a non-empty string")
        self.project_id = project_id
        self._records: dict[str, LessonRecord] = {}

    def record_candidate(
        self,
        *,
        project_id: str,
        diagnostic_fingerprint: str,
        summary: str,
        evidence_ref: str,
    ) -> LessonRecord:
        """Record an unapproved candidate lesson from a verified fix."""
        if project_id != self.project_id:
            raise ValueError("cross-project lesson write rejected")
        if not diagnostic_fingerprint or not summary.strip() or not evidence_ref.strip():
            raise ValueError("fingerprint, summary, and evidence_ref are required")
        lesson_id = sha256(
            f"{project_id}|{diagnostic_fingerprint}|{summary.strip()}|{evidence_ref.strip()}".encode("utf-8")
        ).hexdigest()[:16]
        if lesson_id in self._records:
            raise ValueError(f"lesson already exists: {lesson_id}")
        rec = LessonRecord(
            lesson_id=lesson_id,
            project_id=project_id,
            diagnostic_fingerprint=diagnostic_fingerprint,
            summary=summary.strip(),
            evidence_ref=evidence_ref.strip(),
            approved=False,
            revoked=False,
        )
        self._records[lesson_id] = rec
        return rec

    def approve(self, lesson_id: str, *, reviewer: str) -> LessonRecord:
        """Approve a non-revoked local candidate lesson."""
        if not reviewer.strip():
            raise ValueError("reviewer is required for approval")
        rec = self._records.get(lesson_id)
        if rec is None:
            raise ValueError(f"unknown lesson_id: {lesson_id}")
        if rec.revoked:
            raise ValueError(f"cannot approve revoked lesson: {lesson_id}")
        updated = LessonRecord(**{**asdict(rec), "approved": True})
        self._records[lesson_id] = updated
        return updated

    def revoke(self, lesson_id: str) -> LessonRecord:
        """Immutably revoke a lesson so it is never retrieved again."""
        rec = self._records.get(lesson_id)
        if rec is None:
            raise ValueError(f"unknown lesson_id: {lesson_id}")
        updated = LessonRecord(**{**asdict(rec), "revoked": True})
        self._records[lesson_id] = updated
        return updated

    def retrieve(self, *, project_id: str, diagnostic_fingerprint: str) -> list[LessonRecord]:
        """Return only approved, non-revoked lessons belonging strictly to this project."""
        if project_id != self.project_id:
            return []
        matches = [
            rec
            for rec in self._records.values()
            if rec.project_id == self.project_id
            and rec.diagnostic_fingerprint == diagnostic_fingerprint
            and rec.approved
            and not rec.revoked
        ]
        matches.sort(key=lambda r: r.lesson_id)
        return matches

    def dumps(self) -> str:
        """Serialize store state deterministically."""
        ordered = [asdict(self._records[k]) for k in sorted(self._records)]
        return json.dumps({"project_id": self.project_id, "lessons": ordered}, indent=2, ensure_ascii=False) + "\n"

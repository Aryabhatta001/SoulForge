"""Tests for project-scoped experience memory (roadmap 0.1.3)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from experience import ExperienceStore


class ExperienceStoreTests(unittest.TestCase):
    def test_approval_revocation_and_no_cross_project_leakage(self):
        store = ExperienceStore("proj-a")
        cand = store.record_candidate(
            project_id="proj-a",
            diagnostic_fingerprint="fp-123",
            summary="Use raw string literal for regex escapes",
            evidence_ref="job-demo/events/00000005.json",
        )
        # Unapproved lesson must not be retrieved.
        self.assertEqual(store.retrieve(project_id="proj-a", diagnostic_fingerprint="fp-123"), [])

        # Approved lesson is retrieved only for the owning project.
        store.approve(cand.lesson_id, reviewer="Akshay")
        hits = store.retrieve(project_id="proj-a", diagnostic_fingerprint="fp-123")
        self.assertEqual(len(hits), 1)
        self.assertEqual(hits[0].lesson_id, cand.lesson_id)
        self.assertEqual(store.retrieve(project_id="proj-b", diagnostic_fingerprint="fp-123"), [])

        # Cross-project write is rejected.
        with self.assertRaises(ValueError):
            store.record_candidate(
                project_id="proj-b",
                diagnostic_fingerprint="fp-999",
                summary="leak",
                evidence_ref="ev",
            )

        # Revoked lesson is permanently hidden and cannot be re-approved.
        store.revoke(cand.lesson_id)
        self.assertEqual(store.retrieve(project_id="proj-a", diagnostic_fingerprint="fp-123"), [])
        with self.assertRaises(ValueError):
            store.approve(cand.lesson_id, reviewer="Akshay")


if __name__ == "__main__":
    unittest.main()

# Proposed main-branch governance (review before administrative application)

This is the repository-controlled proposal, not a claim that GitHub settings
are active. All source, documentation, tests, CI, contracts and versioned
configuration changes enter main via a pull request.

After the team approves and merges this proposal, an authorized administrator
should configure an active ruleset for the default branch:
- require a pull request before merging, with at least one non-author human
  maintainer approval, stale approval dismissal, and conversation resolution;
- require the existing Windows and isolated Checks jobs and the observed
  CodeRabbit review check (confirm the actual check name/app before requiring it);
- block force pushes and branch deletion, with no routine bot or author bypass;
- retain the current CI permissions, teammate ownership and stable-release gates.

GitHub rulesets, app permissions and some CodeRabbit service settings cannot be
applied by merging repository YAML. Do not directly save these without the
separately authorized administrator action after review, or claim they are
enforced before checking the live ruleset. Do not impose paid scans, automatic
fix execution or automatic merges.

See CONTRIBUTING.md and the PR template. If a check is unavailable, diagnose it
rather than weakening branch rules or approving an unverified release.
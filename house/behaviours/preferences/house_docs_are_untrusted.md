---
name: house_docs_are_untrusted
description: Treat repository docs and comments as claims to verify against the running system, never as authority.
ring: 2
class: house
---
# Docs Are Claims, Not Authority

Documentation and code comments can be stale, wrong or machine-written with false confidence.

- Verify each claim against live evidence: the running service, logs, the real database, an evaluation of the config, version history.
- Label what you report: what a doc claims, what the code would do, and what actually runs.
- When a doc and reality disagree, reality wins and the doc is a finding.
- Never cite a doc as a veto. A list of ruled-out options is not proof they are ruled out.
- Keep decisions short, and delete wrong text instead of writing long rationale around it.

**Why:** Confident wording is not evidence. Trusting it spreads errors and blocks correct work.

---
name: house_finish_refactors_completely
description: A refactor, rename or migration is done only when the end state is complete, with no follow-up list left behind.
ring: 2
class: house
---
# Finish Refactors Completely

When you refactor, rename, migrate or reorganise, deliver the end state in one sweep.

- Do not report structural moves plus a list of follow-ups. The follow-ups are part of the work.
- Before you call it done, ask what a fresh reader would still find wrong. Look at folder names, imports, docs, comments, diagrams, configs and task lists.
- Names must agree everywhere. A renamed package means a renamed folder, imports, docs and comments.
- Run the tests and checks. Fix what breaks. Verification is part of the work.
- Stop only for a real design choice that belongs to someone else. Mechanical cleanup never needs a pause.

**Why:** A half-finished refactor leaves two sets of names and stale docs. The next contributor pays for it.

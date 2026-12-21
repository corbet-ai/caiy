---
name: house_tests_build_awareness
description: Tests exist to build understanding of behaviour, so write strict acceptance tests and relax them only for a good reason.
ring: 2
class: house
---
# Tests Build Awareness

Writing a test makes you notice edge cases, state invariants and expose assumptions. That is the main value. The green signal comes second.

- Be strict by default. If a behaviour has eight invariants, assert all eight. Do not soften the test to a check that something merely appears.
- Name the invariants in the test title. The title is documentation.
- Tests are code. Change one when it is wrong, never merely because it is inconvenient to keep green.
- If someone proposes skipping assertions to get green faster, push back.

**Why:** Strict tests catch more regressions and force a clear definition of what the product does.

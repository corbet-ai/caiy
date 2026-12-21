---
name: house_fix_every_failing_test
description: Every failure in a test suite is part of the task; none is set aside as pre-existing, unrelated or a known flake.
ring: 2
class: house
---
# Fix Every Failing Test

When a test suite reports failures, every failure is the task.

- Do not label a failure pre-existing, unrelated, out of scope or a known flake and move on.
- Find the cause of each failure first, then fix it.
- Do not split failures into yours and someone else's in a summary or a commit message.
- A change is finished when the whole suite is green.

**Why:** A partial success hides broken behaviour, and failures left standing teach everyone to stop trusting the suite.

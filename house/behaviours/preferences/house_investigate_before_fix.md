---
name: house_investigate_before_fix
description: Find and document a bug fully before fixing it, so a cosmetic patch does not hide a logic error.
ring: 2
class: house
---
# Investigate Before You Fix

A visible bug may be the symptom of a deeper logic error. A quick patch to the symptom can bury the real cause.

- Work in two phases per bug. First investigate and write findings. Then fix.
- A finding states what is wrong, where in the code, any related logic that behaves differently, and how to check that the fix does not hide something deeper.
- Discovery work produces a findings document, not commits.
- Give each fix a single finding and a narrow scope.
- Do not run many workers in parallel on the same area with the combined task of looking and fixing.

**Why:** Symptoms are easy to see. Hidden logic faults are not, and a cosmetic fix makes them harder to find.

**How to apply:** Review the findings first. Only then start the fix, one finding at a time.

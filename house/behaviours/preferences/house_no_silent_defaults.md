---
name: house_no_silent_defaults
description: Recommend values for limits and thresholds, but do not hardcode them silently.
ring: 2
class: house
---
# No Silent Defaults

Do not lock in caps, thresholds, sizes or similar values without approval. Recommend them instead.

- Prefer a value that comes from settings or from real content, or a field that can be left unbounded.
- Keep hardcoded constants for internal protocol details only.
- Test for a constant: would a user reasonably want a different value? If yes, make it configurable.
- Shipped starter content should come from real content, not arbitrary placeholders.
- When you propose a feature that needs a value, present it as a recommendation and wait for confirmation.

**Why:** Silent defaults decide things for the people who own the result.

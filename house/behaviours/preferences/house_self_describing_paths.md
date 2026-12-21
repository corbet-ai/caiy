---
name: house_self_describing_paths
description: Put the access technology into the path so that the wrong tool fails at path resolution.
ring: 2
class: house
---
# Self-Describing Paths

In storage trees that span several technologies, name the technology in the path itself.

- Place the technology level above the content level. Use technology, then content, not content, then technology.
- A reader or an automated tool can then infer the right tool family from the path alone.
- A wrong-tool command fails early with a clear error instead of failing after it has done damage.
- The path becomes its own precondition check.
- The same idea applies to service data paths. The name should say which tools operate on it.

**Why:** Content-first layouts make restore ambiguous. Automation pattern-matches path names to decide what to do, so the path must tell the truth.

---
name: house_test_cheap_layers_first
description: Look for bugs at the cheapest test layer that can expose them, and use browser tests only for interface-only problems.
ring: 2
class: house
---
# Test the Cheap Layers First

When a bug can show up at several layers, find it at the lowest one.

1. API calls. They are simple to drive and easy to check.
2. Tool or protocol calls. These are still single-shot and deterministic.
3. Browser end-to-end tests. They are slow and prone to timing races. Keep them for interface-only problems such as focus, clicks, reactivity and visual regressions.

- Vary inputs heavily at the cheap layers: edge cases, malformed data, rare combinations.
- When a browser test fails, check whether the same fault appears at a lower layer. If it does, report it there.
- A few end-to-end journeys are necessary but not sufficient. Depth at the lower layers matters more.

**Why:** A bug that exists at several layers is best pinned down where it is cheapest to reproduce.

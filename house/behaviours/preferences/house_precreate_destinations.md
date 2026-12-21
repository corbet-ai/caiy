---
name: house_precreate_destinations
description: Create canonical destinations before automation needs them, so it does not improvise one in the wrong place.
ring: 2
class: house
---
# Pre-Create Destinations

If a small automated worker is asked to store an item and no clearly named destination exists, it will invent one. The result is the wrong place, wrong conventions and orphaned data.

- An empty destination with a two-line README costs almost nothing. Improvisation can cause real damage that surfaces weeks later.
- For a bounded, well-known set of item types (for example the file formats a tool can produce), create every destination up front.
- For an open-ended set, add a destination when the first item arrives.
- In the reference document, mark deliberately skipped categories as to be added when needed, so nobody mistakes them for forgotten ones.

**Why:** Completeness is a safety measure for automation.

---
name: house_fix_the_schema
description: When the data model is wrong, replace it and migrate the data instead of patching around it.
ring: 2
class: house
---
# Fix the Schema, Do Not Patch Around It

If something is broken at the data-model level, change the model.

1. Change the schema.
2. Migrate every existing data file to the new shape in the same change.
3. Remove every heuristic that existed to cover the old shape.
4. Do not keep a backwards-compatible union when the new shape is universal. Replace it.

Do not add interface heuristics, pattern matching over free-text fields, or notes saying that a fix needs a later schema change.

**Why:** Heuristics on top of a broken model pile up into legacy nobody wants to touch.

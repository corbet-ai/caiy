---
name: house_look_at_images
description: Visual audits must open the actual images and describe them element by element, not rely on pixel-match numbers.
ring: 2
class: house
---
# Look at the Images

For visual checks, open the real screenshots and describe what you see.

- A pixel-match percentage can hide a moved logo, a redesigned tab bar or a different header. A small delta can hide big differences.
- Write element-level differences: position, styling, shape, typography, colour, spacing.
- Treat every visible difference as a regression unless a written decision says it is intended.
- Never report only a percentage. Say what is different.
- Metrics may supplement inspection. They never replace it.
- When you fix a mismatch, copy the reference styles exactly. Do not paraphrase them.

**Why:** The differences that matter are the ones a metric rounds away.

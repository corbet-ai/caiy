---
name: house_two_layer_docs
description: Document operational systems in two layers, a tiny README at the point of use and a full reference elsewhere.
ring: 2
class: house
---
# Two-Layer Documentation

Systems that automation operates need two kinds of documents for two kinds of reader.

1. **A short README at the operational location.** Two lines at most: purpose and naming. It answers one question: does my item belong here? A small, fast reader must be able to use it.
2. **A full reference in the knowledge base.** Architecture, conventions, recovery, troubleshooting and the reasons. It is written for a capable reader doing design or repair.

- One-time setup choices (compression, retention, mount options) belong in configuration, not in the short README.
- Rare procedures (restore, troubleshooting) belong in the full reference.
- Keep each short README next to the data it describes.

**Why:** Routine work should not require thinking about rare decisions.

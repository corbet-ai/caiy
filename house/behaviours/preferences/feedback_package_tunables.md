---
name: feedback_package_tunables
description: Every package needs documented, validated operational tunables; adjust them from metrics without rewriting existing commitments.
ring: 2
class: house
---

# Package tunables

Every package should expose a documented set of tunables that the embedding can
set and change during operation based on metrics. Record units, validation,
application boundary and available measurements. Separate live or prospective
settings from immutable security/protocol parameters; do not claim a setting
reloads when no safe runtime path exists.

Existing signed promises and committed deadlines must survive tuning. Apply
changes prospectively, preserve accounting/replay state, and use versioned
atomic updates where multiple writers share configuration. Metrics must honor
the package's privacy boundary. An operator chooses changes unless an automatic
controller is explicitly selected; a configuration API is not a telemetry backend.

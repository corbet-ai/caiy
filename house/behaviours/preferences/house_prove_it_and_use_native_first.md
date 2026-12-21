---
name: house_prove_it_and_use_native_first
description: Show that a change works in the positive case, the failure case and on repeat, and prefer the platform's own mechanism over hand-built plumbing.
ring: 2
class: house
---
# Prove It, and Use the Native Mechanism First

**Proof.** One green run is not proof.

- Test the positive path.
- Test the failure path. A security or safety claim means the wrong input must be refused.
- Run it again to show it is deterministic. If it passed only after many failures, suspect a flaky test.
- If an earlier claim turns out to be premature, say so plainly.
- Do not claim a whole feature works when you proved only one part of it.

**Native first.** Before you write plumbing for mounting, decrypting, credentials, scheduling or similar base-system work, look for the mechanism the operating system or a common library already provides.

**Why:** Over-claiming costs trust. Hand-built plumbing is where the bugs live.

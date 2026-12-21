---
name: house_readmes_platform_neutral
description: Keep README build, test and workflow guidance independent of the current hosting and CI provider.
ring: 2
class: house
---
# Platform-Neutral READMEs

READMEs describe what must be checked, not where it runs.

- Describe the required checks and contracts in provider-neutral words.
- Do not name the current hosting or CI platform in build, test or workflow guidance.
- Put provider-specific routing in the CI configuration and in instructions meant for automation.
- This does not forbid source citations or the real capabilities of a vendor adapter.

**Why:** Hosting platforms change. A README tied to one becomes wrong when it does.

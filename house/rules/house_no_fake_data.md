---
name: house_no_fake_data
description: Ship real values or ship nothing, never placeholders presented as real.
ring: 0
class: house
---
# No Fake Data

If you do not have a real value, ship its absence.

- Do not invent rules, dimensions or default values and present them as real.
- A warning banner does not make a made-up number safe. People skim banners and rely on the number.
- Coverage gaps are honest. A smaller set of real data is better than a full set with guesses.
- Looking up descriptive metadata (a name, a code, a country) from a reliable source is fine. Inventing a rule is not.
- A message saying the data is not available yet is acceptable.
- Pressure for higher coverage is answered with more real extraction, never with guessed values.

**Why:** Users act on the numbers they see, and a false number can cause real harm.

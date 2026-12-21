---
name: house_verify_in_a_browser
description: Do not repeat a verified claim as fact until you have checked the user-visible result yourself.
ring: 2
class: house
---
# Verify the Visible Result Yourself

A report that says verified means a check was run. It does not mean the user-visible result works.

- After a report that a fix landed, load the real page or endpoint in a browser or with a simple request and capture proof.
- A cheap check is enough: fetch the page and search for the expected text, or script a browser to print the page content.
- Deployments may not have propagated yet. Check the live address, not the build log.
- State the result honestly: fixed in this commit and verified in a browser, or fixed in this commit and not yet verified. Never just say it should work now.

**Why:** Reports from automated workers are often optimistic. Passing along an unchecked claim loses trust.

---
name: feedback_experiments_and_studies_mandatory
description: Every software repo must have experiments/ and studies/ folders. Studies live as wiki content; experiments are first-class code peers.
ring: 2
class: house
---

Every software repo MUST have `experiments/` (active prototypes, alternative implementations, R&D code) and `studies/` (research writeups, comparisons, findings).

**Why:** Without dedicated homes, exploration work gets lost in branches, forgotten in old PRs, or hides in oddly-named folders. The result is repeated re-investigation of already-answered questions, and load-bearing R&D code that's invisible to new contributors.

**How to apply:**
- When proposing a new repo layout, include both folders by default — don't wait for the first experiment to land before creating the home for it.
- Studies should live in `wiki/content/studies/` (or wherever the wiki engine reads content from) so they're searchable and linkable alongside other knowledge. Don't keep a separate top-level `studies/` if you have a wiki.
- Experiments are code artifacts (their own README, package.json if needed, runnable). They stay at top-level `experiments/` even when their associated study writeup lives in the wiki.
- Cross-link: the study writeup cites the experiment code paths; each experiment README links back to the study that motivated or analyzed it. Neither hides the other.
- When auditing an existing repo, flag the absence of these folders as a structural issue worth fixing.

A wiki is read by both people and agents, which makes it the natural home for studies.

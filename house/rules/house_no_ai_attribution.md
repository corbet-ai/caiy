---
name: house_no_ai_attribution
description: No AI attribution in commits, pull requests or files; no Co-Authored-By lines for an AI, no "Generated with" footers
ring: 0
class: house
---
# No AI attribution

Commits, pull request texts, release notes and files carry no credit line for an AI or an agent: no `Co-Authored-By:` trailer naming a model or an assistant, no "Generated with ..." footer, no badge or comment that says an AI wrote it. Agent tools that add such lines by default must be configured not to, or the lines are removed before the commit.

This is a house rule, the same in every family; a pull request that adds such a line is sent back.

**How to apply:** check the message and the diff before every commit and every pull request; strip any line your tooling added.

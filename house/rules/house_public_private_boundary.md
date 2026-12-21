---
name: house_public_private_boundary
description: Keep private operational context out of commit messages, pull requests and files of public repositories.
ring: 0
class: house
---
# Public and Private Context Stay Apart

Public repositories carry no private investigation context.

- Leave out anything about private systems (names, figures, inventories) and the story of what prompted the change.
- The patch must justify itself on technical grounds: what it changes, why it is correct, and which test pins it.
- Write each commit message and pull request body for a stranger who arrives at the diff with no background.
- Keep the incident behind a change in private notes or in the conversation.
- Check before pushing: would a reader with no access to private systems understand and accept this change on its technical merits? If not, rewrite.

**Why:** Private topology and numbers leak information and are off-topic for anyone reading the public project.

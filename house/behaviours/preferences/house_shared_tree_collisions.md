---
name: house_shared_tree_collisions
description: Unexpected resets or checkouts in a shared working tree usually mean another session is active, so commit small, push often and prefer separate worktrees.
ring: 2
class: house
---
# Shared Working Tree Collisions

When the history of a working tree shows operations you did not run, assume another session or tool works in the same tree.

- Find out what is actually running before naming a cause.
- Defend by habit: commit small, commit often, push right after each commit.
- If collisions repeat, give each session its own worktree. Propose this to the maintainers of the repository before introducing it.
- Never reset, checkout or stash over another session's uncommitted work.

**Why:** A wrong diagnosis leads to the wrong fix, and the real collision keeps happening.

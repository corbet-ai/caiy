---
name: house_never_remove_a_running_workers_branch
description: Delete a worker's branch or worktree only after the worker reports it is finished, not when the branch looks merged.
ring: 0
class: house
---
# Do Not Remove a Running Worker's Branch

A worker commits at checkpoints. Between commits its worktree holds real, unsaved work.

- Branch state is not a completion signal. A branch with no unmerged commits can belong to a worker that is still active.
- Gate cleanup on the worker's own completion result, such as its task notification or a final line in its run log.
- Reading or cherry-picking a running worker's commits is fine. Removing its worktree or deleting its branch is not.

**Why:** Deleting the worktree under a running worker destroys uncommitted changes.

**How to apply:** Wait for the completion result. Then merge, then clean up.

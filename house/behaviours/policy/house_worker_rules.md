---
name: house_worker_rules
description: The general rules for every agent or worker that changes a repository - exact processes, no bare stash, secrets one value at a time, identity, declared state, test data by marker, explicit OKs
ring: 2
class: house
---
# Rules for every agent that works on a repository

| Area | Rule |
|---|---|
| Processes | Never `pkill`, `killall` or a kill by pattern; stop only the exact process you started, by its PID. |
| Waiting | Wait on the process you started or on the job's own completion, never on a pattern search that can match your own waiting shell. |
| Git stash | Never a bare `git stash` or `git stash pop`: the stash stack is shared by every worktree and session. Set work aside with a work-in-progress commit. |
| Shared checkouts | Work in your own worktree off the main branch; never check out, reset or clean in a checkout another session uses. |
| Secrets | Read one secret value at a time, straight into the program that needs it; never print it, never put it on a command line, in a log, a diff or a commit. |
| Commits | Your own identity, no AI attribution lines (see the house rules on commits). |
| Exit codes | Never judge a command by a pipe into `tail` or `grep`: the pipe's status is the last command's. Use `set -o pipefail` or check the real exit code. |
| Declared | Everything declared in the repository, nothing that exists only live; when creating, data first and the declaration last, the reverse when removing. |
| Test data | Create test objects with an exact marker you chose, find them only by that marker or by the id the create call returned, and check the match before any delete. Never select test data by content words in a live system. |
| OKs | A step that needs a maintainer's OK waits for an explicit OK; silence is never consent, and "I do it unless you object" is not an OK. |
| Scope | Stay inside the task; names, numbers, visibility and placement of secrets are the maintainers' decisions. |

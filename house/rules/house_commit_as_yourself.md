---
name: house_commit_as_yourself
description: Commit under your own name and the address your forge account uses; a commit your agent makes is yours and carries your identity
ring: 0
class: house
---
# Commit as yourself

Every commit carries the author and committer identity of the person responsible for it: your own name and the address your forge account knows (a no-reply address of the forge is fine). An agent working for you commits under your identity, never under a model's name, a bot account or an invented one. Never commit under another person's identity, and never under the identity of the family's maintainers.

**Why:** the history says who answers for a change; a review, a question or a revert goes to that person.

**How to apply:** set `user.name` and `user.email` in the repository or your global Git configuration before the first commit, and make your agents use it.

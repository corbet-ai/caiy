---
name: house_verify_staged_content
description: Before committing, check exactly what is staged, stage explicit paths, and account for every changed file.
ring: 2
class: house
---
# Verify What Is Staged

Check the staged content, not the working tree, before you commit.

- Stage explicit paths. Never stage everything.
- Compare the staged diff with the baseline. Read the status list and account for every path. If you cannot say which of your edits produced a file, it is not yours.
- A two-line edit that shows up as many changed lines means someone else's uncommitted work is in the file.
- Automated helpers can keep writing after they report completion. Check again just before you commit.
- After a prose-only change, prove it: strip comments and compare what remains.
- If you staged foreign work, repair it in a throwaway clone. Never revert files in a shared working tree.
- After the commit, confirm that the foreign files are still unstaged.

**Why:** A clean working tree does not show what the commit carries.

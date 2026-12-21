---
name: house_engineering_in_a_pull_request
description: For contributors - engineering inside a pull request is yours to decide; a change of shape (names, repository or crate splits, public interfaces, tool behaviour) is proposed first
ring: 2
class: house
---
# Engineering is yours; shape is proposed first

Inside a pull request, the engineering is yours: how the code works, which algorithm, how it is tested and structured inside its module. Do it well and do not ask for leave.

A change of shape is proposed before it is built: a new name or a naming scheme, splitting or merging repositories or crates, a change to a public interface or a file format, a changed behaviour of a tool others rely on. Open the proposal as an issue or a short pull request against `plans/` in the family's yard, and build after the maintainers agreed.

**Why:** shape is what others build on and what is hard to take back; engineering inside an agreed shape is cheap to review and to change.

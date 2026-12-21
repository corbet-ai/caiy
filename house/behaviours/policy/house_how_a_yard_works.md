---
name: house_how_a_yard_works
description: How a family's yard works for contributors - pull requests only, the generated house part, the order of authority, how a convention moves up into the house
ring: 2
class: house
---
# How a yard works

A yard is a family's repository of rules, behaviours, skills, reasons and plans: the conventions and the why behind the family's code.

| Part | What it is | Who changes it |
|---|---|---|
| `house/` and `AGENTS.md` | The house conventions, the same in every yard, generated | nobody in the yard; a pull request that touches them is refused |
| `rules/`, `behaviours/`, `skills/` | The family's own conventions | the family's people, by pull request |
| `reasons/` | Decisions with their reasons, dated | by pull request |
| `plans/` | What is planned, open questions | by pull request |

**Order of authority, highest first:** house rules; house behaviours and skills; the family's own rules, behaviours and skills. When two disagree, the higher one wins.

**Contributing:** push a branch to the yard and open a pull request. It is checked by code (no change to the generated part, files in the right folders, every rule, behaviour and skill with `name` and `description`, no secrets, no private detail) and reviewed; the maintainers decide each one.

**Moving up:** a family's convention that should hold for every family is proposed in the family's own folders first. If the maintainers accept it for the house, it moves up and comes back in `house/` of every yard.

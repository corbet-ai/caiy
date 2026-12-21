---
name: house_no_implicit_identity
description: Servers and tools must require explicit identifiers and never infer them from session, environment or defaults.
ring: 2
class: house
---
# No Implicit Identity

Every endpoint, tool and operation takes the identifiers it acts on: workspace, file, account and so on.

- No environment-variable defaults, no session state, no current-workspace setting, no identity read from cookies.
- Reject calls that omit a required identifier.
- Smart inference may live in the client layer, which can cache a list, ask the user once or use chat context. The server stays thin and explicit.
- In general, add no implicit default that can silently target the wrong thing.

**Why:** Convenient inference is how people act on the wrong environment or the wrong record. The caller should always say exactly what it means.

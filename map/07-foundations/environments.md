---
status: n/a
guidance: 2
---

## Decision

One environment: the user's machine. No staging or production servers.
A change is tried before it reaches users on `next`: CI runs there and `main`
follows only when it is green, and a release is cut from `main` after that
(CONTRIBUTING.md, Pushing).

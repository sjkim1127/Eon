# Security Policy

## Supported versions

Security fixes are released for the latest minor version on crates.io
(currently 3.0.x). Older versions are not patched.

## Reporting a vulnerability

Please report vulnerabilities privately through
[GitHub Security Advisories](https://github.com/sjkim1127/Eon/security/advisories/new),
not in a public issue. Include the affected crate and version, how to
reproduce the problem, and its impact.

You should receive a response within a week. Once a fix is released, the
advisory is published with credit to the reporter unless you ask otherwise.

## Scope

Eon is an offline calculation library and CLI. The most relevant reports are
crashes or unbounded resource use on crafted input (CLI arguments, MCP
requests over stdio), and vulnerable dependencies. Dependency advisories are
also checked weekly by `cargo deny` in CI.

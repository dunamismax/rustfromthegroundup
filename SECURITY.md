# Security

This policy covers `rustfromthegroundup.com` (the course website), the GitHub
Pages book mirror, and this repository's build, verification and deployment
scripts.

The lessons and exercises are small teaching programs that run locally on your
own machine. A lesson that panics unexpectedly, hangs on input, or contains a
bug in an `unsafe` block is a bug in the course: please report it in a normal
[issue](https://github.com/dunamismax/rustfromthegroundup/issues/new/choose).

## Reporting a vulnerability

Please report security vulnerabilities privately, not in a public issue:

1. Use GitHub's private vulnerability reporting: the **Report a vulnerability**
   button on this repository's
   [Security tab](https://github.com/dunamismax/rustfromthegroundup/security).
2. If that button is not available, open a minimal issue stating only that you
   have a private security report, with no details. The maintainer will reply
   with a private channel.

Include what you found, steps to reproduce it, and the potential impact. This
is a one-person project, so please allow a few days for a response.

## Supported versions

Only the live website and the `main` branch are supported. Fixes are applied to
`main` and deployed directly.

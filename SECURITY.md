# Security policy

## Supported versions

Only the latest release receives fixes. The app updates itself from **Settings → Updates**.

## Reporting a vulnerability

Please do not open a public issue for security problems. Use GitHub's
[private vulnerability reporting](https://github.com/MitsuriKan255/tokenkiln/security/advisories/new) instead.
You will get an answer as soon as possible, and a fix will be released before the details are made public.

## How updates are protected

Every release is signed with a private key that never leaves the maintainer's machine. The app checks the
signature against the public key built into it before it installs an update, and refuses anything that does not match.

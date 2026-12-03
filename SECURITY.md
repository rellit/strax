# Security Policy

## Supported versions

Strax is before 1.0. Security fixes go into the latest release only.

## Reporting a vulnerability

Please do not open a public issue. Use GitHub's private vulnerability
reporting instead: on the repository page, open **Security → Report a
vulnerability**. Describe the problem, the affected version and platform,
and how to reproduce it. A file that triggers the problem helps most.

You will get an answer within a week. Once a fix is released, the report
is published with credit to you unless you prefer otherwise.

## Scope

Strax opens arbitrary files, so problems when reading files are in scope:
crashes, hangs or excessive memory use caused by a file's content, wrong
handling of encodings that changes bytes on save, and grammar files in the
grammars folder escaping their WebAssembly sandbox.

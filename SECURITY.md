# Security

PhUninstaller removes files and sometimes runs with administrator rights, so a bug in it can cost someone their data.

## Reporting a problem

Do not open a public issue. Use **Report a vulnerability** on the Security tab of this repository. The owner turns on private vulnerability reporting before the first public release.

Say what you did, what happened, and which version and operating system you used.

## What counts

- A protected path or registry key that the safety rules accept.
- Files of one app offered when another app is uninstalled.
- Any way to make the elevated helper do something the user did not approve.
- A file that is deleted permanently when it should have been recoverable.
- An app update that could come from somewhere else than this project's releases.
- Data leaving the computer beyond the lookups listed in [docs/05-SAFETY-MODEL.md](docs/05-SAFETY-MODEL.md#network-and-privacy).

## Supported versions

Only the newest release gets fixes. PhUninstaller says when there is a newer one.

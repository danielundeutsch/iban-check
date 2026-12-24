# Security Policy

## Supported Versions

Security fixes are applied to the latest `0.1.x` release and the `master` branch.

## Reporting a Vulnerability

Use [GitHub private vulnerability reporting](https://github.com/danielundeutsch/iban-check/security/advisories/new) to report a suspected vulnerability. Include the affected version, a description of the impact, and steps to reproduce it.

Do not open a public issue for a suspected vulnerability. Do not include real IBANs or other personal data in a report. Use fictional test data.

## Security Maintenance

- Dependabot monitors Rust dependencies and GitHub Actions.
- GitHub vulnerability alerts and automated security fixes are enabled.
- CI checks formatting, lints, tests, and documentation on the minimum supported Rust version and the stable toolchain.
- CodeQL scans Rust code on pushes, pull requests, and a weekly schedule.
- GitHub Actions are pinned to full commit hashes.

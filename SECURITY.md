# Security Policy

## Reporting a vulnerability

Please report vulnerabilities through [GitHub private vulnerability reporting](https://github.com/anatolykoptev/oxmcp/security/advisories/new), rather than public issues or pull requests.

Include the affected version or commit, the operating system and mount backend, relevant options, a reproducible example, and the demonstrated impact. Clearly state the access an attacker needs and any required operator actions. Scanner output alone is not sufficient.

## Supported versions

Security fixes target the latest minor release and `main`. Older releases may require an upgrade.

## Scope and trust assumptions

OxMCP is designed for use by a person or an agent on their own machine, with MCP servers that they trust. [docs/security.md](docs/security.md) describes what the mount protects and what it does not.

- Local processes of the mounting user are trusted. Isolation from hostile processes of the same account or from an already compromised host is outside the threat model.
- Mounted MCP servers are trusted. The text a server returns reaches the shell and the agent unchanged, and a `stdio://` server runs with the mounting user's privileges.
- In scope: a way for another user, or a process outside the mount's trust boundary, to read the mount or use its credentials; a bearer token that leaks into an environment, a log, an error message or a request to an unintended host; a tool filter or call policy that lets a blocked call through; and a path or name that escapes the mount's namespace.
- Expected resource consumption by a slow or large server is not, by itself, a security vulnerability. Other denial-of-service reports are assessed case by case.

These assumptions do not exclude vulnerabilities that let an attacker gain access or privileges they do not already have.

## Disclosure and credit

Reports are reviewed on a best-effort basis. Please coordinate disclosure through the private report to allow time for a fix or mitigation.

Reporters of confirmed vulnerabilities are credited in the relevant fix or advisory unless they prefer to remain anonymous. OxMCP does not offer a paid bug bounty.

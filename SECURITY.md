# Security Policy

## Reporting a problem

Report it privately through [GitHub security advisories](https://github.com/c-oyen/artx/security/advisories/new). Please do not open a public issue.

Include the smallest code that shows the problem and what an attacker could do with it.

## Supported versions

Only the latest release gets security fixes.

## What artx protects

These are security bugs:

- Text or an attribute value that reaches the page without being escaped.
- `Href` accepting a link that runs script, or a site path that leaves the site.
- A duplicate id, written through `Web::id`, that `Web::page` does not report.
- A component that needs the site to weaken a strict Content Security Policy, such as `default-src 'none'; style-src 'self'; form-action 'self'`.

These are the site's responsibility:

- HTML passed to `Raw::new`, which is written as it is.
- Placing `Html` inside an attribute in a template. It is safe only as element content.
- Login, permissions and protection against forged form requests. `examples/admin.rs` shows an `Origin` check, but has no login.

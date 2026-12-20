# Contributing to artx

## Local Setup

Enable the repository's commit-message hook once after cloning:

```sh
git config core.hooksPath .githooks
```

This validates every commit message locally using the exact same script run in CI.

## Commit Standards

`artx` follows [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/). Commit messages drive `CHANGELOG.md` generation and Semantic Versioning bumps via `release-plz`.

### Format

```text
<type>[optional (scope)][!]: <short imperative description>

[optional body explaining why]

[optional footer(s), e.g. BREAKING CHANGE: ...]
```

### Rules

- **Subject line:** imperative mood, no trailing period, **72 characters max**.
- **Allowed types:**
  - `feat` — new component, public API, or user-visible capability (bumps minor, or patch in `0.x` unless breaking)
  - `fix` — bug fix (bumps patch)
  - `perf` — performance or asset-size improvement
  - `refactor` — internal restructuring with no user-visible change
  - `docs` — documentation, design docs, or comments only
  - `test` — adding or updating tests only
  - `style` — formatting / rustfmt changes only
  - `build` — Cargo dependencies or build configuration
  - `ci` — GitHub Actions or automation workflows
  - `chore` — maintenance, tooling, or release housekeeping
  - `revert` — reverts a previous commit
- **Common scopes:** `core`, `web`, `value`, `theme`, `button`, `dialog`, `shell`, `askama`, `example`, `ci`, `release`.
- **Breaking changes:** append `!` after the type/scope (e.g., `feat(web)!: ...`) and/or include a `BREAKING CHANGE:` footer.

### Examples

```text
feat(dialog): support Dismiss::ButtonOnly via closedby="none"
fix(shell): ignore query string when matching NavItem paths
docs: add variable-only theming example
chore(release): prepare v0.2.0
```

## Pre-PR Verification

Run the same checks CI runs before opening a pull request:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --no-default-features -- -D warnings
cargo clippy --all-targets --all-features -- -D warnings
cargo test --no-default-features
cargo test --all-features
cargo test --doc --all-features
cargo check --target wasm32-unknown-unknown --no-default-features
cargo check --target wasm32-unknown-unknown --all-features
```

Keep commits atomic so each commit builds and passes tests cleanly.

## Releases

Releases follow [Semantic Versioning 2.0.0](https://semver.org/) and [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/), automated by [release-plz](https://release-plz.dev/).

### How a release happens

1. Merge Conventional Commits into `main`.
2. GitHub Actions (`release-plz.yml`) automatically opens or updates a **Release PR** that:
   - Computes the next SemVer version from commits since the last tag (and checks API compatibility with `cargo-semver-checks`).
   - Updates `version` in `Cargo.toml`.
   - Updates `CHANGELOG.md` using `cliff.toml`.
3. Review and merge the Release PR.
4. On merge to `main`, `release-plz` tags `v<version>` and creates the GitHub Release.

### Publishing to crates.io (when ready)

Per the design doc, `git_only = true` and `publish = false` are set in `release-plz.toml` while `artx` is validated in real projects as a path/git dependency. When ready to publish to crates.io:

1. Verify the `repository` URL in `Cargo.toml`.
2. Add a `CARGO_REGISTRY_TOKEN` secret to the GitHub repository.
3. Set `git_only = false` and `publish = true` in `release-plz.toml`.

### Note on Release PR CI

By default, PRs opened with `GITHUB_TOKEN` do not trigger other GitHub Actions workflows. Close and reopen the Release PR once to trigger `ci.yml`, or configure a fine-grained PAT / GitHub App token (`RELEASE_PLZ_TOKEN`) in `.github/workflows/release-plz.yml`.

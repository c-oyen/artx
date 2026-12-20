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

## Pull Requests

`main` accepts changes only through pull requests that pass CI.

1. Branch from `main`, for example `feat/card` or `fix/shell-menu`.
2. Add a test that fails without your change. Change behaviour and its documentation together.
3. Run the same checks as CI:

   ```sh
   rustup target add wasm32-unknown-unknown
   scripts/check.sh
   ```

4. Open a pull request whose title is a valid commit subject. It becomes the commit message when the request is squashed.

Squash small pull requests. Rebase when each commit is useful on its own, and keep each one building and passing its tests.

The design rules that components must follow are in [AGENTS.md](AGENTS.md). They apply to people as well as to AI agents.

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

Following the [design doc](docs/designs/admin-shell-render-core.md), `git_only = true` and `publish = false` are set in `release-plz.toml` while `artx` is validated in real projects as a path/git dependency. When ready to publish to crates.io:

1. Verify the `repository` URL in `Cargo.toml`.
2. Add a `CARGO_REGISTRY_TOKEN` secret to the GitHub repository.
3. Set `git_only = false` and `publish = true` in `release-plz.toml`.

### Release PR CI Token

`.github/workflows/release-plz.yml` uses `secrets.RELEASE_PLZ_TOKEN` (falling back to `GITHUB_TOKEN`) so Release PRs automatically trigger `ci.yml`. Remember to rotate `RELEASE_PLZ_TOKEN` before it expires.

# artx: rules for working on this project

These rules apply to everyone who changes artx: people, Claude Code, Antigravity (Gemini) and other agents. This file is the only copy. `CLAUDE.md` imports it, and Antigravity reads it directly. Change rules here, never in a tool-specific file.

## What artx is

A Rust library of UI components that render to HTML and CSS without JavaScript. One site supplies its menu and theme variables and gets a consistent panel. In order of priority: security, correctness, accessibility, small pages, convenience.

| Path | Contents |
|---|---|
| `src/lib.rs` | `Render<P>`, `THEME`, `STYLES` and the public exports |
| `src/web.rs` | `Web`, the only way to write HTML; `Page`, `Html`, `Raw`, `Style` |
| `src/value.rs` | `Href` and `Id`, validated when they are built |
| `src/<component>.rs`, `.css` | One component and its stylesheet |
| `src/theme.css` | Every `--artx-*` variable and the page defaults |
| `examples/admin.rs` | A complete Axum and Askama site |
| `tests/` | Tests through the public API |
| `docs/designs/` | Design decisions and their reasons. Read before changing the architecture |

## Commands

```sh
git config core.hooksPath .githooks   # once per clone
scripts/check.sh                      # everything CI checks; run before every push
cargo test --all-features <name>      # one test while working
cargo run --example admin --features askama -- sidebar warm
```

## Rules that must not be broken

1. **No JavaScript**, inline styles or inline event handlers, and no Node in the build. Everything must work under `default-src 'none'; style-src 'self'; form-action 'self'`.
2. **All output goes through `Web`.** Use `markup` for literal tags, `text` for content, `attr`, `url` and `id` for attributes. Never build HTML with `format!`.
3. **Links are `Href` and ids are `Id`.** Never accept them as plain strings in a component's fields.
4. **`Raw` is for trusted HTML only.** The library itself does not use it.
5. **`Html` is element content.** Never place it inside an attribute.
6. **No required dependencies.** An optional one needs the owner's approval and a Cargo feature. The example may use more.
7. **No `unsafe`.** The compiler enforces this.
8. **Platforms are types, not Cargo features.** `Web` is the only one. Do not add another before something real needs it.

## Adding a component

1. Look for the HTML element or CSS feature that already does the job. Read the HTML standard or MDN, not a blog or your memory, and note the browser versions it needs.
2. Write the tests first, in `tests/`, and watch them fail.
3. Create `src/<name>.rs` and `src/<name>.css`. Make the struct's fields public and its children generic (`B`, with `A = ()` for optional slots), so that it stays portable.
4. Call `out.style(STYLE)` in `render`, add the stylesheet to `STYLES` in `src/lib.rs`, and export the types.
5. Take all visible text as fields, so that a site can use its own language.
6. Use it in `examples/admin.rs` if it fits there.

Add a field or a component only when a real page needs it.

## Rust

- Edition 2024, and the minimum Rust version in `Cargo.toml`. Raising it is a notable change.
- Formatted with `rustfmt`. Clippy warnings are errors. Fix a lint instead of allowing it.
- Document every public item, saying what a user of the library needs to know. Comment code only to explain a reason it cannot show.
- Invalid input returns a `Result` with a specific error type. Panic only for a mistake in the calling code, and document it under `# Panics`.
- Prefer the standard library, then what is already in this repo.

## CSS and HTML

- Class names start with `artx-`, followed by the component: `artx-dialog-actions`.
- Component CSS contains no literal colours or fonts, only `--artx-*` variables. A test enforces this.
- Reset inherited text styles on anything shown on top of the page. A dialog in a table cell once inherited the cell's alignment.
- Never set `display` on `.artx-dialog`. It would show closed dialogs.
- Animations go inside `@media (prefers-reduced-motion: no-preference)`.
- Use logical properties, such as `inset-inline-end` and `text-align: start`, so that right-to-left languages work.
- The shell switches to its narrow layout below 48rem. The menu is a `<details>`, because a popover broke the page when the window was widened.

## Accessibility

- Use the native element before ARIA. Every control has a visible or accessible name.
- Everything works with the keyboard alone, with a visible focus outline.
- Text has a contrast of at least 4.5:1 in every theme.
- Pages do not scroll sideways at 320px.

## Tests

- Every behaviour change has a test that failed before the change. A bug fix starts with a test that shows the bug.
- Test through the public API and check the behaviour, not the implementation.
- Security rules are tested with hostile input.
- Rust tests cannot see layout. Check visual changes in Chrome, Firefox and Safari, and look at the result.
- Say what was not checked. Never report a check that was not run.

## Git and pull requests

- `main` is protected. Work on a branch and open a pull request.
- Commits follow [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), with a subject of at most 72 characters. `.githooks/commit-msg` checks them, and the types and scopes are in [CONTRIBUTING.md](CONTRIBUTING.md). `feat` and `fix` appear in the changelog, so write them for users.
- Mark breaking changes with `!` and a `BREAKING CHANGE:` footer.
- One commit does one thing, builds, and passes its tests.
- Pin GitHub Actions to a full commit SHA with the version in a comment.
- This repository is public. Never commit credentials, personal paths, private notes or agent session files.

## Releases

release-plz opens the release pull request, and merging it creates the tag and the GitHub release. Never edit a released `CHANGELOG.md` section, change the version, or create a tag by hand.

## Ask the owner first

- Merging a pull request, or publishing a release or crate.
- Adding a dependency, or breaking the public API.
- Force-pushing, rewriting history, or deleting branches you did not create.
- Changing repository settings, secrets or workflow permissions.

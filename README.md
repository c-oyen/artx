# artx

[![CI](https://github.com/c-oyen/artx/actions/workflows/ci.yml/badge.svg)](https://github.com/c-oyen/artx/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/artx.svg)](https://crates.io/crates/artx)
[![Docs.rs](https://docs.rs/artx/badge.svg)](https://docs.rs/artx)
[![Licence: MIT OR Apache-2.0](https://img.shields.io/badge/licence-MIT%20OR%20Apache--2.0-blue)](#license)

UI components for Rust that render to semantic HTML and CSS, without JavaScript.

- **No JavaScript.** Dialogs, menus and page transitions use the browser's own features, so they work under `script-src 'none'`.
- **Safe by default.** Text and attributes are escaped, links are validated, and a repeated id is an error.
- **Only the CSS a page uses.** Each page reports the stylesheets its components need, with file names that can be cached forever.
- **One set of variables per site.** Override `--artx-*` to give each site its own look.
- **No required dependencies.** Askama support is an optional feature.

artx is at an early stage. It has a button, a dialog and an admin shell, and its API can still change.

## Use

Add `artx` to your `Cargo.toml`:

```toml
[dependencies]
artx = "0.1"
```

With Askama support:

```toml
[dependencies]
artx = { version = "0.1", features = ["askama"] }
```

Build components, then render them once per page:

```rust
use artx::{Dialog, Dismiss, Id, THEME, Web};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dialog = Dialog {
        id: Id::new("delete-user-42")?,
        title: "Delete Ana?".into(),
        body: "This cannot be undone.",
        close_label: "Cancel".into(),
        actions: (),
        dismiss: Dismiss::Request,
    };
    let page = Web::page(&(dialog.trigger("Delete"), &dialog))?;

    // Link THEME first, then the styles this page used.
    for style in std::iter::once(&THEME).chain(&page.styles) {
        println!(r#"<link rel="stylesheet" href="/assets/{}">"#, style.file());
    }
    println!("{}", page.body);
    Ok(())
}
```

Serve each entry of `artx::STYLES` at its `file()` name.

## Example

A complete admin panel with Axum and Askama, where you can add and delete users:

```sh
cargo run --example admin --features askama -- [sidebar|navbar] [default|warm] [port]
```

## Requirements

- Rust 1.88 or later.
- To open dialogs: Chrome 135, Firefox 144 or Safari 26.2. In older browsers the button does nothing.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for how to make a change, [AGENTS.md](AGENTS.md) for the design rules, and [SECURITY.md](SECURITY.md) to report a security problem. The design is explained in [docs/designs](docs/designs/admin-shell-render-core.md).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

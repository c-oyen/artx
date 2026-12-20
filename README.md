# artx

Zero-JavaScript, security-first UI components for Rust that render semantic HTML and track only the CSS each page uses.

## Features

- **Zero JavaScript** — modals (`<dialog>` with `command`/`commandfor` and `closedby`), responsive navigation (`<details>` + `::details-content`), and cross-page `@view-transition` work under `script-src 'none'`.
- **Safe by default** — text and attributes are escaped, URL attributes require validated `Href`, duplicate element IDs fail page rendering, and raw HTML requires `Raw::new`.
- **Per-page CSS bundling** — components record content-hashed `Style`s during render so pages link only the stylesheets they use.
- **Variable-only theming** — override `--artx-*` tokens to restyle a site without touching component CSS.
- **Zero required dependencies** — optional `askama` feature implements `askama::filters::HtmlSafe` for rendered HTML.

## Running the example

```sh
cargo run --example admin --features askama -- [sidebar|navbar] [default|warm] [port]
```

## Contributing & Releases

See [CONTRIBUTING.md](CONTRIBUTING.md) for commit conventions, local hook setup, and the automated release workflow.

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.

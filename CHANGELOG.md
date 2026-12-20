# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Core `Render<P>` trait and `Web` HTML renderer with automatic escaping, attribute safety guards, `Href`/`Id` validation, duplicate-ID detection, and per-page content-hashed `Style` tracking.
- Base theme (`THEME` / `theme.css`) with `--artx-*` design tokens and reduced-motion-guarded `@view-transition`.
- Zero-JavaScript `Button`, `Dialog` (`command`/`commandfor` + `closedby`), and `AdminShell` (`Layout::Sidebar` and `Layout::Navbar`) components.
- Optional `askama` feature implementing `askama::filters::HtmlSafe` for `artx::Html`.
- Axum + Askama zero-JavaScript admin panel example (`examples/admin.rs`).

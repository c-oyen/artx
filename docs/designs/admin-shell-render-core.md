# Design: artx render core and admin shell

- **Status:** implemented
- **Date:** 2026-12-20

## Problem Statement

Admin panels get rebuilt from scratch for every site, and the results drift apart: "i always exhausted to build a dashboard or admin or panel from scratch, and sometimes there is inconsistency". artx should be a Rust UI library where a site supplies its menu and theme variables and gets a consistent panel, with HTML and CSS doing the work instead of JavaScript.

This design covers the first usable version: the render trait every component shares, and an admin shell built on it.

## What Makes This Cool

An interactive admin panel, with a working modal, served under `script-src 'none'`. Browsers have supported opening a modal `<dialog>` from a button without JavaScript since December 2025. A second site looks different after changing only CSS variables, and each page links only the stylesheets its components used.

## Constraints

- Rust edition 2024. The library and the example app are built.
- No JavaScript in this version. No Node in the build.
- The core has no required dependencies. Askama support is an optional feature. Axum and Tokio are used only by the example.
- Minimum browsers for opening dialogs: Chrome 135, Firefox 144, Safari 26.2 (caniuse, `button` `command` attribute). In older browsers the trigger button does nothing.

## Premises

1. HTML is one target. Components write into a `Web` value that escapes text and records the stylesheets used. A string, Askama and WASM are ways to use the result. Live DOM updates would be a separate, later target.
2. The platform is a type, not a Cargo feature, because Cargo merges features across a build and they cannot mean "pick one platform".
3. There are two layers. A portable component holds meaning; a web-only element type holds official HTML attributes. Rust structs have no inheritance.
4. Only `Web` is built. Nothing is designed for terminal or GUI until one is real.
5. Text is always escaped. Raw HTML needs an explicit type.

## Cross-Model Perspective

An independent Claude subagent reviewed the premises (same model family; Codex was not installed).

- **Coolest version:** the render pass doubles as the bundler, because components record their CSS as they render.
- **Key insight:** the shell is the prize and `Render` is plumbing.
- **Existing tools:** Maud covers markup and escaping. maud-ui is a useful component checklist, but it returns `maud::Markup` and loads one CSS and one JS bundle.
- **Challenged premise:** a plain string as the base would lose stylesheet information and weaken escaping. Premise 1 above includes that correction.

## Approaches Considered

- **A: Core and Dialog only.** Smallest proof, but nothing a site can use.
- **B: Admin shell slice.** Chosen.
- **C: Generate every HTML element from the spec.** Rejected for now: a generator comes before any usable component. Revisit if writing attributes by hand becomes tedious.

## Recommended Approach

Wireframe: `docs/designs/admin-shell-wireframe.png`

The wireframe fixes structure, not styling:

- **Users page:** a title on the left and an "Add user" button on the right, above a table with name, role, last seen and a Delete button per row. An empty list shows "No users yet" and a centred "Add user" button; the app then passes no page actions, so there is only one. On narrow screens page actions wrap below the title.
- **Sidebar layout:** site name and menu in a left column, page content on the right.
- **Navbar layout:** site name and menu in one row above the page content.
- **Narrow screens:** both layouts become a top row with the site name and a Menu button.
- **Delete dialog:** title, one sentence of explanation, then Cancel and "Delete user".

### Render core

```rust
pub trait Render<P: ?Sized> {
    fn render(&self, out: &mut P);
}

pub struct Web { /* private: html, styles, ids */ }
```

The type parameter is the output itself, so `Render<Web>` means "can be drawn as HTML". Compile tests on rustc 1.100.1 settled this shape:

- `Box<dyn Render<Web>>` works, so mixed children are possible.
- Another crate can add its own platform for artx components.
- A separate platform trait with an associated output type makes calls ambiguous (E0284), so it is not used.
- A component stays portable only if its children are generic (a body type `B`, not a box). Children boxed as `dyn Render<Web>` tie it to the web. The full types are `Dialog<B, A>` and `AdminShell<B, A>`, one parameter per slot, with `A` defaulting to `()`.

`Render<Web>` is implemented for `str` and `String` (escaped). `&T`, `Box<T>`, `Option<T>`, `Vec<T>`, `()` and small tuples forward to their contents for any platform.

`Web` is the only way to produce output:

| Method | Accepts | Rule |
|---|---|---|
| `markup` | `&'static str` | Literal tags written by a component author |
| `text` | `&str` | Escapes `& < > " '` |
| `attr` | `&'static str` name, `&str` value | Escapes the value. Panics on `on*`, `style`, `srcdoc`, `id`, `xlink:href` and the URL attributes in the HTML standard's attribute index, ignoring case. `itemprop` is allowed, because its values are usually plain names |
| `url` | `&'static str` name, `&Href` | The only way to write `href`, `action`, `formaction` or `src`. Panics on any other name |
| `id` | `&Id` | Records the id, so `Web::page` can reject duplicates |
| `style` | `Style` | Records a stylesheet once; two styles are the same only if `file()` matches |
| `raw` | `&Raw` | The single, searchable way to insert unescaped HTML |

A component opens and closes its own tags:

```rust
impl Render<Web> for SaveButton {
    fn render(&self, out: &mut Web) {
        out.style(BUTTON_STYLE);
        out.markup("<button");
        out.attr("type", "submit");
        out.markup(">");
        out.text(&self.label);
        out.markup("</button>");
    }
}
```

`attr`, `url` and `id` each write one attribute, so they are valid only between an opening `<tag` and its `>`. `text` is valid only as element content.

`Href::new` accepts paths starting with a single `/`, and `http` or `https` URLs. It rejects everything else, including `javascript:`, `//host`, backslashes and control characters. Escaping alone does not stop a `javascript:` link. `Id::new` rejects empty values and whitespace. Both return a `Result`.

### From components to a page

`Web::page(&component)` returns `Result<Page, DuplicateId>` in every build. A repeated id is an error because a Delete button could otherwise open another record's confirmation. Only ids written through `Web::id` are checked. Ids inside `Raw`, `markup` or the layout template are not, so component authors must use `Web::id`. `Page` holds `body: Html` and `styles: Vec<Style>`. `Html` implements `Display`; with the `askama` feature it also implements Askama's `HtmlSafe`, so `{{ body }}` is not escaped twice.

Components are rendered first, then the layout template receives both values, because `<head>` needs the stylesheet list. The app passes the document `<title>` to the layout template itself. `Html` is for element content only: inside an attribute its quotes would break out. artx cannot prevent this inside an Askama template, so it is a documented rule for template authors.

Composition runs one way: components go into templates, not the reverse. Everything inside `AdminShell` implements `Render<Web>`, and the example's users table is an app-defined type that does so. A site with an existing Askama fragment can pass its output as `Raw`, which skips escaping by artx. `Raw::new(html)` builds a `Raw`, which implements `Render<Web>` and can be used directly as a shell body. Stylesheets are not carried out of a `Raw` fragment, so fragments must not contain artx components.

The same code compiles for `wasm32-unknown-unknown`. No browser bindings are included.

### Stylesheets and themes

- Each component has one CSS file, embedded with `include_str!`. `Style::new(name, css)` is a public `const fn`, so apps can define styles for their own components.
- `Style::file()` returns `name.<hash>.css`, where the hash is computed from the contents. `Style::css()` returns the contents. Any CSS edit changes the file name, so files can be cached permanently.
- `artx::STYLES` lists every artx style, including `artx::THEME`. The app adds one route, such as `/assets/{file}`, that finds the matching `file()` in `artx::STYLES` and its own styles, and returns 404 otherwise.
- The layout links `THEME` first, then each entry in `page.styles`, then the site's override stylesheet, using the same route prefix. The override is also a `Style`, so it gets the same caching.
- Linked files need no inline-style exception in the security policy. A site with an icon or images also needs `img-src 'self'`.
- `theme.css` defines every `--artx-*` variable: accent, text on accent, surface, text, muted text, border, danger, text on danger, dialog backdrop, radius, spacing, font and rail width. Component CSS may not contain literal colours or fonts.
- A site changes its look only by overriding these variables.
- `theme.css` also enables cross-page view transitions with one CSS rule, only under `prefers-reduced-motion: no-preference`. Browsers without support navigate normally.

### Components

**Dialog.** Portable fields: `id`, `title`, `body`, `close_label`, `actions` and `dismiss`. The title is required and labels the dialog through `aria-labelledby`.

`Dialog` always draws its own close button, using the required `close_label` such as "Cancel", so no `Dismiss` setting can trap the user. It comes first in the footer, followed by `actions`. `actions` is any component, or `()` for none.

| `Dismiss` | `closedby` | Closes on |
|---|---|---|
| `Anywhere` | `any` | Outside click, Esc, or a button |
| `Request` (default) | `closerequest` | Esc or a button |
| `ButtonOnly` | `none` | A button |

`closedby` is newer than the rest: Chrome 134, Firefox 141 and Safari 27.3, according to caniuse (`dialog` `closedby`). Where it is missing, every dialog behaves like `Request`, so `ButtonOnly` must not be relied on to protect data.

`dialog.trigger("Delete")` builds the opening button from the dialog's own id, so the two cannot be mismatched. The page must still include the dialog.

The web layer has an internal `DialogElement` type that `Dialog` draws through. Its fields are the id, the labelling id and `closedby`. It leaves out `open`, which shows a non-modal dialog and which MDN advises against setting by hand, and `tabindex`, which the HTML spec forbids on `<dialog>`.

**Button.** Label, kind (`Primary`, `Secondary`, `Danger`) and action: `Submit`, `Link(Href)`, `OpenDialog(Id)` or `CloseDialog(Id)`. `Link` draws an `<a>` styled as a button. The other three draw a `<button>` and always write `type`, so a button never submits a form by accident. The dialog actions write `command="show-modal"` and `command="close"` with the matching `commandfor`.

**AdminShell.** Site name, menu label, skip link label, `Vec<NavItem>`, current path, page title, page actions, body, and `Layout::Sidebar` or `Layout::Navbar`. The two labels are fields so that a site can use its own language. The shell draws the title as the page's `<h1>` with the page actions beside it, so the body does not repeat the title. Page actions are any component, or `()` for none. Both layouts use the same menu data and HTML landmarks: skip link, `<nav>` and `<main>`.

**NavItem.** Label and `Href`. At most one item is highlighted per page. Both the current path and the item's link are compared by path only: the query, fragment and any trailing slash are ignored, so `/users/?active=1` counts as `/users`. External URLs never match.

- An exact path match gets `aria-current="page"`.
- Otherwise the longest parent path gets `aria-current="true"`. `/users` matches `/users/42` but not `/users-old`.
- `/` matches only itself.
- If two items have the same path, the first in the menu is highlighted.

The site name and menu sit together in one block before `<main>`, with the same HTML for both layouts. The menu is a native `<details>`. On narrow screens its `<summary>` is the Menu button. On wide screens CSS hides the summary and keeps the links visible through `::details-content`. The menu closes with its button or by following a link, not with Esc or an outside click. A popover was tested and rejected: opening it on a narrow window and then widening the window broke the page layout in every browser tested.

### Example app

`examples/admin.rs` uses Axum and Askama to serve the Users page in the wireframe, in both layouts and two themes. Layout and theme are chosen by startup arguments, so they apply to every page. Each row has its own dialog, with an id built from the user's unique key (`delete-user-42`), because one shared dialog cannot know which row opened it without JavaScript. The in-memory list is capped at 25 users. Adding to a full list returns a 409 response with the form, the typed name and an error. The menu also lists Articles and Settings, which lead to a "Page not found" page inside the shell. The dialog's `actions` is an app-defined form that posts to `/users/42/delete`. "Add user" is a `Link` to `/users/new`, a second page in the same shell with an app-defined form. The form has one required name field and posts to `/users`, which adds the user to an in-memory list with the Viewer role and "Never" under last seen and redirects to `/users`. The server trims the name, and a blank one returns a 422 response with the form and an error. The forms and the table are app types implementing `Render<Web>`, which also proves that apps can add their own components. CSRF protection, authentication and authorization belong to the app, not artx; the example protects all its POST routes by comparing the `Origin` header with its own origin.

### Not in this version

Public-site components with compile-time SEO and accessibility requirements, a JavaScript fallback, prefetching, other components, terminal or GUI rendering, and generated HTML elements. Public strictness can be added later as separate types with required fields, without changing `Render`.

## Open Questions

- Should public sites get a small script fallback for browsers without `command`, or a plain confirmation page? This does not block the admin version.

## Success Criteria

1. The example works with `default-src 'none'; style-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'`: add a user, open the delete dialog, cancel, close with Esc, and delete.
2. Switching layout changes one value. Switching theme changes only `--artx-*` variables.
3. A page without a dialog does not link the dialog stylesheet.
4. Tests show that hostile text in labels, titles and attributes is escaped, and that `javascript:` links are rejected.
5. Tests cover every navigation matching rule above, and that a duplicate id makes `Web::page` return an error.
6. The library compiles for `wasm32-unknown-unknown`, and with and without the `askama` feature.
7. The menu and dialog work by keyboard alone in current Chrome, Firefox and Safari.

## Distribution Plan

Use it as a path or git dependency from one real site first. Publish to crates.io after a second site uses it without changes to `Render`. The crate name's availability has not been checked. When the repo has a remote, CI runs formatting, Clippy, tests and the WASM check.

## Next Steps

1. Done on 2026-12-20: the dialog and the `<details>` menu passed automated checks under the policy above in Chrome 159, Firefox 159 and Playwright's WebKit 27.2. Still to check by hand: installed Safari, and moving through the page with the Tab key.
2. Done on 2026-12-20: `Render`, `Web`, `Href`, `Id`, `Raw`, `Style` and `Page`, with the escaping tests.
3. Done on 2026-12-20: `theme.css`, `Button` and `Dialog`, checked in Chrome 159, Firefox 159 and Playwright's WebKit 27.2 with three themes. In WebKit on macOS, moving between buttons needs Option+Tab, which is the browser's default.
4. Done on 2026-12-20: `NavItem` and `AdminShell` with the matching tests. Both layouts were checked in Chrome 159, Firefox 159 and Playwright's WebKit 27.2, with a 40-item menu, long names and widths from 320px.
5. Done on 2026-12-20: the `askama` feature and `examples/admin.rs`. All seven success criteria were checked in Chrome 159, Firefox 159 and Playwright's WebKit 27.2, including adding and deleting users with the keyboard alone. Still to check by hand: installed Safari and a screen reader.

//! UI components that render to HTML without JavaScript.
//!
//! ```
//! use artx::{Render, Style, Web};
//!
//! const BUTTON: Style = Style::new("button", "button { padding: 8px }");
//!
//! struct SaveButton {
//!     label: String,
//! }
//!
//! impl Render<Web> for SaveButton {
//!     fn render(&self, out: &mut Web) {
//!         out.style(BUTTON);
//!         out.markup("<button");
//!         out.attr("type", "submit");
//!         out.markup(">");
//!         out.text(&self.label);
//!         out.markup("</button>");
//!     }
//! }
//!
//! let page = Web::page(&SaveButton { label: "Save & close".into() })?;
//! assert_eq!(
//!     page.body.to_string(),
//!     r#"<button type="submit">Save &amp; close</button>"#
//! );
//! assert_eq!(page.styles, [BUTTON]);
//! # Ok::<(), artx::DuplicateId>(())
//! ```
//!
//! With the `askama` feature, `{{ body }}` in an Askama template writes a page's `body` without
//! escaping it again. `examples/admin.rs` is a complete admin panel built this way.

#![warn(missing_docs)]

/// Compiles and runs the README's example.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

mod button;
mod dialog;
mod shell;
mod value;
mod web;

pub use button::{Button, ButtonAction, ButtonKind};
pub use dialog::{Dialog, Dismiss};
pub use shell::{AdminShell, Layout, NavItem};
pub use value::{Href, Id, InvalidHref, InvalidId};
pub use web::{DuplicateId, Html, Page, Raw, Style, Web};

/// The theme's variables and page defaults. Link it first on every page, and override its
/// `--artx-*` variables in a stylesheet linked last.
pub const THEME: Style = Style::new("theme", include_str!("theme.css"));

/// Every stylesheet artx can ask a page to link. Serve each one's `css()` at its `file()` name.
pub const STYLES: &[Style] = &[THEME, button::STYLE, dialog::STYLE, shell::STYLE];

/// Draws a component onto the platform `P`. [`Web`] is the only platform artx provides.
pub trait Render<P: ?Sized> {
    /// Writes the component into `out`.
    fn render(&self, out: &mut P);
}

impl<P: ?Sized, T: Render<P> + ?Sized> Render<P> for &T {
    fn render(&self, out: &mut P) {
        (**self).render(out);
    }
}

impl<P: ?Sized, T: Render<P> + ?Sized> Render<P> for Box<T> {
    fn render(&self, out: &mut P) {
        (**self).render(out);
    }
}

impl<P: ?Sized, T: Render<P>> Render<P> for Option<T> {
    fn render(&self, out: &mut P) {
        if let Some(component) = self {
            component.render(out);
        }
    }
}

impl<P: ?Sized, T: Render<P>> Render<P> for Vec<T> {
    fn render(&self, out: &mut P) {
        for component in self {
            component.render(out);
        }
    }
}

impl<P: ?Sized> Render<P> for () {
    fn render(&self, _: &mut P) {}
}

macro_rules! render_tuple {
    ($($name:ident $index:tt),+) => {
        impl<P: ?Sized, $($name: Render<P>),+> Render<P> for ($($name,)+) {
            fn render(&self, out: &mut P) {
                $(self.$index.render(out);)+
            }
        }
    };
}

render_tuple!(A 0, B 1);
render_tuple!(A 0, B 1, C 2);
render_tuple!(A 0, B 1, C 2, D 3);

use crate::{Href, Id, Render, Style, Web};

pub(crate) const STYLE: Style = Style::new("shell", include_str!("shell.css"));

/// The frame around every admin page: site name, menu, page title and content.
///
/// Keep the menu in one place and change only the last five fields per page. On narrow screens
/// both layouts collapse the menu behind a button.
#[derive(Debug, Clone)]
pub struct AdminShell<B, A = ()> {
    /// Shown beside or above the menu.
    pub site_name: String,
    /// The label of the button that opens the menu on narrow screens, such as "Menu".
    pub menu_label: String,
    /// The label of the keyboard shortcut to the content, such as "Skip to content".
    pub skip_label: String,
    /// The menu, in display order.
    pub nav: Vec<NavItem>,
    /// Where the menu sits on wide screens.
    pub layout: Layout,
    /// The path of the current request. It decides which menu item is highlighted.
    pub current_path: String,
    /// Shown as the page's heading, so the body should not repeat it.
    pub title: String,
    /// Shown beside the title. Use `()` for none.
    pub actions: A,
    /// The page's content.
    pub body: B,
}

/// A link in the menu of an [`AdminShell`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavItem {
    /// The visible text.
    pub label: String,
    /// Where the link goes. The item is highlighted on this path and on every path below it.
    pub href: Href,
}

/// Where an [`AdminShell`] puts the menu on wide screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// In a column beside the page.
    Sidebar,
    /// In a row above the page.
    Navbar,
}

impl<B: Render<Web>, A: Render<Web>> Render<Web> for AdminShell<B, A> {
    fn render(&self, out: &mut Web) {
        let main_id = Id::new("artx-main").expect("is a valid id");
        let current = highlighted(&self.nav, &self.current_path);
        out.style(STYLE);
        out.markup(match self.layout {
            Layout::Sidebar => "<div class=\"artx-shell artx-shell-sidebar\">",
            Layout::Navbar => "<div class=\"artx-shell artx-shell-navbar\">",
        });
        out.markup("<a class=\"artx-shell-skip\" href=\"#artx-main\">");
        out.text(&self.skip_label);
        out.markup("</a><header class=\"artx-shell-rail\"><span class=\"artx-shell-site\">");
        out.text(&self.site_name);
        out.markup("</span><details class=\"artx-shell-menu\"><summary>");
        out.text(&self.menu_label);
        out.markup("</summary><nav");
        out.attr("aria-label", &self.menu_label);
        out.markup("><ul>");
        for (index, item) in self.nav.iter().enumerate() {
            out.markup("<li><a");
            out.url("href", &item.href);
            if let Some((_, kind)) = current.filter(|(best, _)| *best == index) {
                out.attr("aria-current", kind);
            }
            out.markup(">");
            out.text(&item.label);
            out.markup("</a></li>");
        }
        out.markup("</ul></nav></details></header><main class=\"artx-shell-main\"");
        out.id(&main_id);
        out.markup("><div class=\"artx-shell-heading\"><h1>");
        out.text(&self.title);
        out.markup("</h1><div class=\"artx-shell-actions\">");
        self.actions.render(out);
        out.markup("</div></div>");
        self.body.render(out);
        out.markup("</main></div>");
    }
}

/// The index of the item to highlight and its `aria-current` value: the first exact match, or
/// else the closest section around the current page.
fn highlighted(nav: &[NavItem], current: &str) -> Option<(usize, &'static str)> {
    let current = path(current)?;
    let mut closest: Option<(usize, &str)> = None;
    for (index, item) in nav.iter().enumerate() {
        let Some(section) = path(item.href.as_str()) else {
            continue;
        };
        if section == current {
            return Some((index, "page"));
        }
        // The home page is "" here. It is not a section around every other page.
        let contains = !section.is_empty()
            && current
                .strip_prefix(section)
                .is_some_and(|rest| rest.starts_with('/'));
        if contains && closest.is_none_or(|(_, best)| section.len() > best.len()) {
            closest = Some((index, section));
        }
    }
    closest.map(|(index, _)| (index, "true"))
}

/// The path without query, fragment or trailing slash, or `None` for a link to another site.
fn path(link: &str) -> Option<&str> {
    let end = link.find(['?', '#']).unwrap_or(link.len());
    link.starts_with('/')
        .then(|| link[..end].trim_end_matches('/'))
}

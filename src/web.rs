use std::{collections::BTreeSet, error::Error, fmt};

use crate::{Href, Id, Render};

/// Attributes `attr` refuses because their values need more than escaping.
/// URL names come from the HTML standard's attribute index; `xlink:href` is the SVG equivalent.
const NOT_PLAIN_TEXT: &[&str] = &[
    "action",
    "cite",
    "data",
    "formaction",
    "href",
    "id",
    "imagesrcset",
    "itemid",
    "itemtype",
    "ping",
    "poster",
    "src",
    "srcdoc",
    "srcset",
    "style",
    "xlink:href",
];

/// The web platform. Components write HTML into it, and it records the stylesheets they use.
///
/// `attr`, `url` and `id` each write one attribute, so call them between an opening `<tag` and
/// its `>`. Use `text` only for element content.
pub struct Web {
    html: String,
    styles: Vec<Style>,
    ids: BTreeSet<Id>,
    duplicate: Option<Id>,
}

impl Web {
    /// Renders a component and everything inside it.
    ///
    /// Fails if an id is used twice, because a button could then open another record's dialog.
    /// Ids inside [`Raw`], `markup` or a surrounding template are not checked.
    pub fn page(component: &(impl Render<Web> + ?Sized)) -> Result<Page, DuplicateId> {
        let mut out = Web {
            html: String::new(),
            styles: Vec::new(),
            ids: BTreeSet::new(),
            duplicate: None,
        };
        component.render(&mut out);
        match out.duplicate {
            Some(id) => Err(DuplicateId(id)),
            None => Ok(Page {
                body: Html(out.html),
                styles: out.styles,
            }),
        }
    }

    /// Writes literal tags. Runtime values are rejected by the compiler:
    ///
    /// ```compile_fail,E0597
    /// # struct Unsafe;
    /// # impl artx::Render<artx::Web> for Unsafe {
    /// #     fn render(&self, out: &mut artx::Web) {
    /// let name = String::from("<script>");
    /// out.markup(&name);
    /// #     }
    /// # }
    /// ```
    pub fn markup(&mut self, html: &'static str) {
        self.html.push_str(html);
    }

    /// Writes escaped text.
    pub fn text(&mut self, text: &str) {
        for c in text.chars() {
            match c {
                '&' => self.html.push_str("&amp;"),
                '<' => self.html.push_str("&lt;"),
                '>' => self.html.push_str("&gt;"),
                '"' => self.html.push_str("&quot;"),
                '\'' => self.html.push_str("&#39;"),
                c => self.html.push(c),
            }
        }
    }

    /// Writes ` name="value"` with the value escaped.
    ///
    /// # Panics
    ///
    /// If the name runs script, holds CSS, HTML or a URL, or is `id`.
    pub fn attr(&mut self, name: &'static str, value: &str) {
        let lower = name.to_ascii_lowercase();
        assert!(
            !lower.starts_with("on") && !NOT_PLAIN_TEXT.contains(&lower.as_str()),
            "`attr` cannot write `{name}`; use `url` for links and `id` for ids"
        );
        self.write_attr(name, value);
    }

    /// Writes a link attribute.
    ///
    /// # Panics
    ///
    /// If the name is not `href`, `action`, `formaction` or `src`.
    pub fn url(&mut self, name: &'static str, link: &Href) {
        assert!(
            ["href", "action", "formaction", "src"].contains(&name),
            "`url` cannot write `{name}`"
        );
        self.write_attr(name, link.as_str());
    }

    /// Writes the `id` attribute and records it, so [`Web::page`] can reject duplicates.
    pub fn id(&mut self, id: &Id) {
        if !self.ids.insert(id.clone()) {
            self.duplicate.get_or_insert_with(|| id.clone());
        }
        self.write_attr("id", id.as_str());
    }

    /// Records a stylesheet the page needs.
    pub fn style(&mut self, style: Style) {
        if !self.styles.contains(&style) {
            self.styles.push(style);
        }
    }

    /// Writes HTML without escaping it.
    pub fn raw(&mut self, html: &Raw) {
        self.html.push_str(&html.0);
    }

    fn write_attr(&mut self, name: &'static str, value: &str) {
        self.markup(" ");
        self.markup(name);
        self.markup("=\"");
        self.text(value);
        self.markup("\"");
    }
}

impl Render<Web> for str {
    fn render(&self, out: &mut Web) {
        out.text(self);
    }
}

impl Render<Web> for String {
    fn render(&self, out: &mut Web) {
        out.text(self);
    }
}

/// Trusted HTML that is written without escaping. Never build it from user input.
///
/// Stylesheets used inside it are not recorded, so it must not contain artx components.
#[derive(Debug, Clone)]
pub struct Raw(String);

impl Raw {
    /// Marks HTML as trusted.
    pub fn new(html: impl Into<String>) -> Self {
        Self(html.into())
    }
}

impl Render<Web> for Raw {
    fn render(&self, out: &mut Web) {
        out.raw(self);
    }
}

/// A rendered component and the stylesheets its page must link.
#[derive(Debug)]
pub struct Page {
    /// The HTML to place inside `<body>`.
    pub body: Html,
    /// The stylesheets to link after [`THEME`], in order.
    ///
    /// [`THEME`]: crate::THEME
    pub styles: Vec<Style>,
}

/// Rendered HTML. Place it only as element content: inside an attribute its quotes break out.
#[derive(Debug)]
pub struct Html(String);

impl fmt::Display for Html {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(feature = "askama")]
impl askama::filters::HtmlSafe for Html {}

/// An id was used more than once on a page.
#[derive(Debug)]
pub struct DuplicateId(Id);

impl fmt::Display for DuplicateId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "id {:?} is used more than once on the page",
            self.0.as_str()
        )
    }
}

impl Error for DuplicateId {}

/// A stylesheet for one component, theme or site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    name: &'static str,
    css: &'static str,
    hash: u64,
}

impl Style {
    /// The name becomes part of a URL, so use lowercase letters, digits and `-`.
    pub const fn new(name: &'static str, css: &'static str) -> Self {
        Self {
            name,
            css,
            hash: fnv1a(css.as_bytes()),
        }
    }

    /// The file name to serve and link. It changes whenever the CSS does, so cache it forever.
    pub fn file(&self) -> String {
        format!("{}.{:016x}.css", self.name, self.hash)
    }

    /// The stylesheet's contents.
    pub const fn css(&self) -> &'static str {
        self.css
    }
}

/// FNV-1a, because the standard library has no hash that is both `const` and stable.
const fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325;
    let mut i = 0;
    while i < bytes.len() {
        hash = (hash ^ bytes[i] as u64).wrapping_mul(0x0100_0000_01b3);
        i += 1;
    }
    hash
}

use std::{error::Error, fmt};

/// A link that is safe to write into a page: a site path such as `/users`, or an `http(s)` URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Href(String);

impl Href {
    /// Accepts a path starting with a single `/`, or an `http` or `https` URL with a host.
    ///
    /// Everything else fails, including `javascript:`, `//host`, backslashes and control characters.
    pub fn new(link: impl Into<String>) -> Result<Self, InvalidHref> {
        let link = link.into();
        // Browsers read `\` as `/` and drop tabs and newlines, so `/\host` would leave the site.
        let hidden = link.contains(|c: char| c == '\\' || c.is_control());
        if !hidden && (is_site_path(&link) || is_web_url(&link)) {
            Ok(Self(link))
        } else {
            Err(InvalidHref(link))
        }
    }

    /// The link as it was given.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn is_site_path(link: &str) -> bool {
    link.starts_with('/') && !link.starts_with("//")
}

fn is_web_url(link: &str) -> bool {
    link.split_once("://").is_some_and(|(scheme, rest)| {
        (scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
            && !rest.is_empty()
            && !rest.starts_with(['/', '?', '#'])
    })
}

/// An element id. Build it from a unique key, such as `delete-user-42`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Id(String);

impl Id {
    /// Fails if the id is empty or contains whitespace.
    pub fn new(id: impl Into<String>) -> Result<Self, InvalidId> {
        let id = id.into();
        if id.is_empty() || id.contains(char::is_whitespace) {
            Err(InvalidId(id))
        } else {
            Ok(Self(id))
        }
    }

    /// The id as it was given.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A link that [`Href::new`] refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidHref(String);

impl fmt::Display for InvalidHref {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} is not a site path or an http(s) URL", self.0)
    }
}

impl Error for InvalidHref {}

/// An id that [`Id::new`] refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidId(String);

impl fmt::Display for InvalidId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} is empty or contains whitespace", self.0)
    }
}

impl Error for InvalidId {}

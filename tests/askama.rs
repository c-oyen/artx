#![cfg(feature = "askama")]

use artx::{Html, Raw, Web};
use askama::Template;

#[derive(Template)]
#[template(source = "<title>{{ title }}</title>{{ body }}", ext = "html")]
struct Layout {
    title: &'static str,
    body: Html,
}

#[test]
fn a_template_escapes_text_but_not_a_rendered_body() {
    let page = Web::page(&(Raw::new("<b>ok</b>"), "<i>")).unwrap();
    let layout = Layout {
        title: "<u>",
        body: page.body,
    };
    assert_eq!(
        layout.render().unwrap(),
        "<title>&#60;u&#62;</title><b>ok</b>&lt;i&gt;"
    );
}

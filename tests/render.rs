use std::panic::{AssertUnwindSafe, catch_unwind};

use artx::{Href, Id, Page, Raw, Render, Style, Web};

/// A component written as a closure, so each test shows only the calls it checks.
struct Draw<F>(F);

impl<F: Fn(&mut Web)> Render<Web> for Draw<F> {
    fn render(&self, out: &mut Web) {
        (self.0)(out)
    }
}

fn page(component: &(impl Render<Web> + ?Sized)) -> Page {
    Web::page(component).expect("ids are unique")
}

fn html(component: &(impl Render<Web> + ?Sized)) -> String {
    page(component).body.to_string()
}

fn panic_message(draw: impl Fn(&mut Web)) -> String {
    let panic = catch_unwind(AssertUnwindSafe(|| html(&Draw(draw)))).expect_err("should panic");
    panic
        .downcast_ref::<String>()
        .cloned()
        .unwrap_or_else(|| panic.downcast_ref::<&str>().unwrap().to_string())
}

// Escaping

#[test]
fn strings_render_as_escaped_text() {
    assert_eq!(
        html("<script>'a' & \"b\"</script>"),
        "&lt;script&gt;&#39;a&#39; &amp; &quot;b&quot;&lt;/script&gt;"
    );
    assert_eq!(html(&String::from("é <")), "é &lt;");
}

#[test]
fn attribute_values_cannot_break_out_of_their_quotes() {
    let drawn = html(&Draw(|out: &mut Web| {
        out.markup("<p");
        out.attr("title", "\" onclick=\"alert(1)");
        out.markup("></p>");
    }));
    assert_eq!(drawn, "<p title=\"&quot; onclick=&quot;alert(1)\"></p>");
}

#[test]
fn raw_is_the_only_unescaped_route() {
    assert_eq!(html(&Raw::new("<b>bold</b>")), "<b>bold</b>");
}

#[test]
fn attr_refuses_names_that_need_another_method() {
    for name in [
        "onclick",
        "ONCLICK",
        "style",
        "srcdoc",
        "id",
        "href",
        "HREF",
        "action",
        "formaction",
        "src",
        "srcset",
        "imagesrcset",
        "poster",
        "data",
        "cite",
        "ping",
        "itemid",
        "itemtype",
        "xlink:href",
    ] {
        let message = panic_message(|out| out.attr(name, "x"));
        assert!(message.contains("`attr` cannot write"), "{name}: {message}");
    }
}

// Links

#[test]
fn href_accepts_site_paths_and_web_urls() {
    for link in [
        "/",
        "/users/42?tab=a&b=c#top",
        "https://example.com/a",
        "HTTP://example.com",
    ] {
        assert_eq!(Href::new(link).unwrap().as_str(), link);
    }
}

#[test]
fn href_rejects_everything_else() {
    for link in [
        "",
        "users",
        "#top",
        "javascript:alert(1)",
        " javascript:alert(1)",
        "JaVaScRiPt:alert(1)",
        "data:text/html,x",
        "//evil.example",
        "/\\evil.example",
        "/\t/evil.example",
        "/a\nb",
        "https:evil.example",
        "https://",
        "https:///evil.example",
        "https://a\\b",
    ] {
        assert!(Href::new(link).is_err(), "accepted {link:?}");
    }
}

#[test]
fn url_writes_an_escaped_link() {
    let link = Href::new("/search?a=1&b=\"2\"").unwrap();
    let drawn = html(&Draw(|out: &mut Web| {
        out.markup("<a");
        out.url("href", &link);
        out.markup("></a>");
    }));
    assert_eq!(drawn, "<a href=\"/search?a=1&amp;b=&quot;2&quot;\"></a>");
}

#[test]
fn url_refuses_names_that_do_not_hold_one_link() {
    let link = Href::new("/").unwrap();
    let message = panic_message(|out| out.url("srcset", &link));
    assert!(message.contains("`url` cannot write"), "{message}");
}

// Ids

#[test]
fn id_rejects_empty_and_whitespace() {
    for id in ["", " ", "a b", "a\tb", "a\u{a0}b"] {
        assert!(Id::new(id).is_err(), "accepted {id:?}");
    }
    assert_eq!(
        Id::new("delete-user-42").unwrap().as_str(),
        "delete-user-42"
    );
}

#[test]
fn a_repeated_id_fails_the_page_and_is_named() {
    let id = Id::new("delete-user-42").unwrap();
    let dialog = Draw(|out: &mut Web| {
        out.markup("<dialog");
        out.id(&id);
        out.markup("></dialog>");
    });
    assert_eq!(html(&dialog), "<dialog id=\"delete-user-42\"></dialog>");

    let error = Web::page(&(&dialog, &dialog)).expect_err("duplicate id");
    assert!(error.to_string().contains("delete-user-42"), "{error}");
}

// Stylesheets

const BUTTON: Style = Style::new("button", "button{color:red}");

#[test]
fn a_page_lists_each_used_style_once_in_first_use_order() {
    const CARD: Style = Style::new("card", "div{}");
    let used = Draw(|out: &mut Web| {
        out.style(CARD);
        out.style(BUTTON);
        out.style(CARD);
    });
    assert_eq!(page(&used).styles, [CARD, BUTTON]);
    assert_eq!(page("plain text").styles, []);
}

#[test]
fn styles_with_one_name_but_different_css_are_both_kept() {
    const OTHER: Style = Style::new("button", "button{color:blue}");
    let used = Draw(|out: &mut Web| {
        out.style(BUTTON);
        out.style(OTHER);
    });
    assert_eq!(page(&used).styles, [BUTTON, OTHER]);
}

#[test]
fn a_style_file_name_changes_only_with_its_css() {
    let file = BUTTON.file();
    assert!(
        file.starts_with("button.") && file.ends_with(".css"),
        "{file}"
    );
    assert_eq!(file, Style::new("button", BUTTON.css()).file());
    assert_ne!(file, Style::new("button", "button{color:blue}").file());
    // Fixed value: cached files must keep their names across compiler upgrades.
    assert_eq!(Style::new("empty", "").file(), "empty.cbf29ce484222325.css");
}

// Composition

#[test]
fn containers_forward_to_their_contents_in_order() {
    assert_eq!(html(&("a", String::from("b"))), "ab");
    assert_eq!(html(&("a", "b", "c")), "abc");
    assert_eq!(html(&("a", "b", "c", "d")), "abcd");
    assert_eq!(html(&vec!["a", "b"]), "ab");
    assert_eq!(html(&(Some("a"), None::<&str>)), "a");
    assert_eq!(html(&()), "");
}

#[test]
fn mixed_children_can_be_boxed() {
    let children: Vec<Box<dyn Render<Web>>> = vec![Box::new("a < b"), Box::new(Raw::new("<hr>"))];
    assert_eq!(html(&children), "a &lt; b<hr>");
}

#[test]
fn one_component_can_render_to_another_platform() {
    struct Terminal(String);
    struct Label(&'static str);
    impl Render<Terminal> for Label {
        fn render(&self, out: &mut Terminal) {
            out.0 += &format!("[{}]", self.0);
        }
    }
    impl Render<Web> for Label {
        fn render(&self, out: &mut Web) {
            out.text(self.0);
        }
    }

    let labels = (Label("a"), vec![Label("b")]);
    let mut terminal = Terminal(String::new());
    labels.render(&mut terminal);
    assert_eq!(terminal.0, "[a][b]");
    assert_eq!(html(&labels), "ab");
}

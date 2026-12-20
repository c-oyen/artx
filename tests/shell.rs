use artx::{
    AdminShell, Button, ButtonAction, ButtonKind, Href, Layout, NavItem, Raw, Render, STYLES, Web,
};

fn html(component: &impl Render<Web>) -> String {
    let page = Web::page(component).expect("ids are unique");
    page.body.to_string()
}

fn shell(links: &[&str], current_path: &str) -> AdminShell<&'static str> {
    AdminShell {
        site_name: "Site".into(),
        menu_label: "Menu".into(),
        skip_label: "Skip".into(),
        nav: links
            .iter()
            .map(|link| NavItem {
                label: "Item".into(),
                href: Href::new(*link).unwrap(),
            })
            .collect(),
        current_path: current_path.into(),
        title: "Users".into(),
        actions: (),
        body: "Body",
        layout: Layout::Sidebar,
    }
}

/// The highlighted link and its `aria-current` value, or "none".
fn highlighted(links: &[&str], current_path: &str) -> String {
    let drawn = html(&shell(links, current_path));
    let mut parts = drawn.split(" aria-current=\"");
    let before = parts.next().unwrap();
    let Some(after) = parts.next() else {
        return "none".into();
    };
    let kind = after.split('"').next().unwrap();
    assert!(parts.next().is_none(), "two items highlighted: {drawn}");
    let link = before.rsplit("href=\"").next().unwrap();
    format!("{} {kind}", link.trim_end_matches('"'))
}

#[test]
fn navigation_highlights_at_most_the_one_best_item() {
    let cases: &[(&[&str], &str, &str)] = &[
        // Exact path
        (&["/", "/users"], "/users", "/users page"),
        (&["/", "/users"], "/", "/ page"),
        // Inside a section
        (&["/", "/users"], "/users/42", "/users true"),
        (&["/users"], "/users-old", "none"),
        (&["/"], "/users", "none"),
        // Query, fragment and trailing slash are ignored on both sides
        (&["/users"], "/users/?active=1", "/users page"),
        (&["/users/?tab=a#top"], "/users", "/users/?tab=a#top page"),
        (&["/users"], "/users?next=/settings", "/users page"),
        (&["/"], "/?tab=a", "/ page"),
        // The closest section wins, in any order
        (&["/a", "/a/b"], "/a/b/c", "/a/b true"),
        (&["/a/b", "/a"], "/a/b/c", "/a/b true"),
        (&["/a", "/a/b"], "/a/b", "/a/b page"),
        // The first of two equal paths wins
        (&["/a?x=1", "/a?x=2"], "/a", "/a?x=1 page"),
        (&["/a?x=1", "/a?x=2"], "/a/b", "/a?x=1 true"),
        // Other sites never match
        (&["https://example.com/users"], "/users", "none"),
        (&["https://example.com"], "/", "none"),
        (&[], "/users", "none"),
    ];
    for (links, current, expected) in cases {
        assert_eq!(
            highlighted(links, current),
            *expected,
            "{links:?} at {current}"
        );
    }
}

#[test]
fn the_shell_has_landmarks_one_heading_and_a_skip_link() {
    let drawn = html(&AdminShell {
        site_name: "Site".into(),
        menu_label: "Menu".into(),
        skip_label: "Skip".into(),
        nav: vec![NavItem {
            label: "People".into(),
            href: Href::new("/users").unwrap(),
        }],
        current_path: "/users".into(),
        title: "Users".into(),
        actions: "Add",
        body: Raw::new("<p>Body</p>"),
        layout: Layout::Navbar,
    });
    assert_eq!(
        drawn,
        concat!(
            r##"<div class="artx-shell artx-shell-navbar"><a class="artx-shell-skip" href="#artx-main">Skip</a>"##,
            r#"<header class="artx-shell-rail"><span class="artx-shell-site">Site</span>"#,
            r#"<details class="artx-shell-menu"><summary>Menu</summary><nav aria-label="Menu"><ul>"#,
            r#"<li><a href="/users" aria-current="page">People</a></li></ul></nav></details></header>"#,
            r#"<main class="artx-shell-main" id="artx-main"><div class="artx-shell-heading"><h1>Users</h1>"#,
            r#"<div class="artx-shell-actions">Add</div></div><p>Body</p></main></div>"#
        )
    );
}

#[test]
fn switching_layout_changes_only_the_class() {
    let sidebar = html(&shell(&["/users"], "/users"));
    let navbar = html(&AdminShell {
        layout: Layout::Navbar,
        ..shell(&["/users"], "/users")
    });
    assert_ne!(sidebar, navbar);
    assert_eq!(
        sidebar.replace("artx-shell-sidebar", "artx-shell-navbar"),
        navbar
    );
}

#[test]
fn hostile_text_stays_text_everywhere() {
    let hostile = "\"><script>";
    let drawn = html(&AdminShell {
        site_name: hostile.into(),
        menu_label: hostile.into(),
        skip_label: hostile.into(),
        nav: vec![NavItem {
            label: hostile.into(),
            href: Href::new("/").unwrap(),
        }],
        title: hostile.into(),
        ..shell(&[], "/")
    });
    assert!(!drawn.contains("<script>"), "{drawn}");
    // Site, skip link, menu button, nav name, menu item and title.
    assert_eq!(
        drawn.matches("&quot;&gt;&lt;script&gt;").count(),
        6,
        "{drawn}"
    );
}

#[test]
fn a_shell_page_links_the_shell_and_what_is_inside_it() {
    let page = Web::page(&AdminShell {
        site_name: "Site".into(),
        menu_label: "Menu".into(),
        skip_label: "Skip".into(),
        nav: vec![],
        current_path: "/".into(),
        title: "Users".into(),
        actions: Button {
            label: "Add".into(),
            kind: ButtonKind::Primary,
            action: ButtonAction::Submit,
        },
        body: (),
        layout: Layout::Sidebar,
    })
    .unwrap();
    let files: Vec<_> = page.styles.iter().map(|style| style.file()).collect();
    assert_eq!(files.len(), 2, "{files:?}");
    assert!(
        files[0].starts_with("shell.") && files[1].starts_with("button."),
        "{files:?}"
    );
    assert!(page.styles.iter().all(|style| STYLES.contains(style)));
}

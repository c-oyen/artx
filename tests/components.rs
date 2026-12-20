use artx::{
    Button, ButtonAction, ButtonKind, Dialog, Dismiss, Href, Id, Page, Render, STYLES, THEME, Web,
};

fn page(component: &impl Render<Web>) -> Page {
    Web::page(component).expect("ids are unique")
}

fn html(component: &impl Render<Web>) -> String {
    page(component).body.to_string()
}

fn button(action: ButtonAction) -> Button {
    Button {
        label: "Go".into(),
        kind: ButtonKind::Primary,
        action,
    }
}

fn dialog(dismiss: Dismiss) -> Dialog<&'static str> {
    Dialog {
        id: Id::new("delete-42").unwrap(),
        title: "Delete Ana?".into(),
        body: "This cannot be undone.",
        close_label: "Cancel".into(),
        actions: (),
        dismiss,
    }
}

// Button

#[test]
fn a_submit_button_says_so() {
    assert_eq!(
        html(&button(ButtonAction::Submit)),
        r#"<button class="artx-button artx-button-primary" type="submit">Go</button>"#
    );
}

#[test]
fn a_link_button_is_an_anchor() {
    let link = Href::new("/users/new").unwrap();
    assert_eq!(
        html(&button(ButtonAction::Link(link))),
        r#"<a class="artx-button artx-button-primary" href="/users/new">Go</a>"#
    );
}

#[test]
fn dialog_buttons_name_their_target_and_never_submit_a_form() {
    let id = Id::new("d").unwrap();
    assert_eq!(
        html(&button(ButtonAction::OpenDialog(id.clone()))),
        r#"<button class="artx-button artx-button-primary" type="button" command="show-modal" commandfor="d">Go</button>"#
    );
    assert_eq!(
        html(&button(ButtonAction::CloseDialog(id))),
        r#"<button class="artx-button artx-button-primary" type="button" command="close" commandfor="d">Go</button>"#
    );
}

#[test]
fn each_button_kind_looks_different() {
    let class = |kind| {
        html(&Button {
            kind,
            ..button(ButtonAction::Submit)
        })
    };
    assert!(class(ButtonKind::Secondary).contains("artx-button-secondary"));
    assert!(class(ButtonKind::Danger).contains("artx-button-danger"));
}

// Dialog

#[test]
fn a_dialog_is_named_by_its_title_and_can_always_be_closed() {
    assert_eq!(
        html(&dialog(Dismiss::ButtonOnly)),
        concat!(
            r#"<dialog class="artx-dialog" id="delete-42" aria-labelledby="delete-42-title" closedby="none">"#,
            r#"<h2 id="delete-42-title">Delete Ana?</h2>"#,
            r#"<div class="artx-dialog-body">This cannot be undone.</div>"#,
            r#"<div class="artx-dialog-actions">"#,
            r#"<button class="artx-button artx-button-secondary" type="button" command="close" commandfor="delete-42">Cancel</button>"#,
            r#"</div></dialog>"#
        )
    );
}

#[test]
fn dismiss_chooses_what_closes_the_dialog() {
    assert!(html(&dialog(Dismiss::Anywhere)).contains(r#"closedby="any""#));
    assert!(html(&dialog(Dismiss::default())).contains(r#"closedby="closerequest""#));
}

#[test]
fn actions_follow_the_close_button() {
    let drawn = html(&Dialog {
        id: Id::new("d").unwrap(),
        title: "T".into(),
        body: (),
        close_label: "Cancel".into(),
        actions: button(ButtonAction::Submit),
        dismiss: Dismiss::default(),
    });
    let (close, submit) = (drawn.find("Cancel").unwrap(), drawn.find("submit").unwrap());
    assert!(close < submit, "{drawn}");
}

#[test]
fn the_trigger_opens_its_own_dialog() {
    let trigger = html(&dialog(Dismiss::default()).trigger("Delete"));
    assert!(
        trigger.contains(r#"command="show-modal" commandfor="delete-42""#),
        "{trigger}"
    );
    assert!(trigger.contains(">Delete<"), "{trigger}");
}

#[test]
fn two_dialogs_with_one_id_fail_the_page() {
    let repeated = (dialog(Dismiss::default()), dialog(Dismiss::default()));
    assert!(Web::page(&repeated).is_err());
}

#[test]
fn hostile_labels_and_titles_stay_text() {
    let hostile = "<img src=x onerror=alert(1)>";
    let drawn = html(&Dialog {
        title: hostile.into(),
        close_label: hostile.into(),
        ..dialog(Dismiss::default())
    });
    assert!(!drawn.contains("<img"), "{drawn}");
    assert_eq!(drawn.matches("&lt;img").count(), 2);
}

// Styles

#[test]
fn a_page_links_only_what_it_uses_and_artx_can_serve_it() {
    let only_button = page(&button(ButtonAction::Submit)).styles;
    let with_dialog = page(&dialog(Dismiss::default())).styles;
    assert_eq!(only_button.len(), 1);
    assert_eq!(with_dialog.len(), 2);
    assert!(with_dialog.iter().all(|style| STYLES.contains(style)));
    assert!(STYLES.contains(&THEME));
}

#[test]
fn component_css_takes_every_colour_and_font_from_the_theme() {
    for style in STYLES.iter().filter(|style| **style != THEME) {
        let css = style.css();
        assert!(
            css.contains("var(--artx-"),
            "{} ignores the theme",
            style.file()
        );
        for name in css.split("var(").skip(1) {
            let name = name.split([')', ',']).next().unwrap();
            assert!(
                THEME.css().contains(&format!("{name}:")),
                "{name} is not in the theme"
            );
        }
        // Colour names such as `red` are not detected.
        for literal in ["#", "rgb", "hsl", "oklch", "font-family"] {
            assert!(
                !css.contains(literal),
                "{} contains {literal}",
                style.file()
            );
        }
    }
}

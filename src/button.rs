use crate::{Href, Id, Render, Style, Web};

pub(crate) const STYLE: Style = Style::new("button", include_str!("button.css"));

/// Something the user can press: submit a form, follow a link, or open or close a [`Dialog`].
///
/// [`Dialog`]: crate::Dialog
#[derive(Debug, Clone)]
pub struct Button {
    /// The visible text, which is also the accessible name.
    pub label: String,
    /// How much the button stands out.
    pub kind: ButtonKind,
    /// What pressing the button does.
    pub action: ButtonAction,
}

/// How much a [`Button`] stands out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// The main action on a page. Use one.
    Primary,
    /// Any other action.
    Secondary,
    /// An action that destroys something.
    Danger,
}

/// What pressing a [`Button`] does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ButtonAction {
    /// Submits the form around the button.
    Submit,
    /// Follows a link.
    Link(Href),
    /// Opens the dialog with this id. Prefer [`Dialog::trigger`], which cannot name a wrong id.
    ///
    /// [`Dialog::trigger`]: crate::Dialog::trigger
    OpenDialog(Id),
    /// Closes the dialog with this id.
    CloseDialog(Id),
}

impl Render<Web> for Button {
    fn render(&self, out: &mut Web) {
        let class = match self.kind {
            ButtonKind::Primary => "artx-button artx-button-primary",
            ButtonKind::Secondary => "artx-button artx-button-secondary",
            ButtonKind::Danger => "artx-button artx-button-danger",
        };
        out.style(STYLE);
        if let ButtonAction::Link(link) = &self.action {
            out.markup("<a");
            out.attr("class", class);
            out.url("href", link);
            out.markup(">");
            out.text(&self.label);
            out.markup("</a>");
            return;
        }
        out.markup("<button");
        out.attr("class", class);
        match &self.action {
            ButtonAction::OpenDialog(id) => dialog_command(out, "show-modal", id),
            ButtonAction::CloseDialog(id) => dialog_command(out, "close", id),
            _ => out.attr("type", "submit"),
        }
        out.markup(">");
        out.text(&self.label);
        out.markup("</button>");
    }
}

fn dialog_command(out: &mut Web, command: &str, id: &Id) {
    out.attr("type", "button");
    out.attr("command", command);
    out.attr("commandfor", id.as_str());
}

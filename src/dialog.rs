use crate::{Button, ButtonAction, ButtonKind, Id, Render, Style, Web};

pub(crate) const STYLE: Style = Style::new("dialog", include_str!("dialog.css"));

/// A modal window that opens and closes without JavaScript.
///
/// Open it with the button from [`Dialog::trigger`], and render both on the same page. It needs
/// Chrome 135, Firefox 144 or Safari 26.2; in older browsers the trigger does nothing.
#[derive(Debug, Clone)]
pub struct Dialog<B, A = ()> {
    /// Must be unique on the page. Build it from the record's key, such as `delete-user-42`.
    pub id: Id,
    /// The heading, which is also the accessible name.
    pub title: String,
    /// Shown between the title and the buttons.
    pub body: B,
    /// The label of the close button, which is always shown.
    pub close_label: String,
    /// Shown after the close button. Use `()` for none.
    pub actions: A,
    /// What closes the dialog besides its own buttons.
    pub dismiss: Dismiss,
}

/// What closes a [`Dialog`] besides its own buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Dismiss {
    /// Esc or a click outside.
    Anywhere,
    /// Esc.
    #[default]
    Request,
    /// Nothing. Safari before 27.3 still closes on Esc, so do not rely on this to protect data.
    ButtonOnly,
}

impl<B, A> Dialog<B, A> {
    /// A button that opens this dialog.
    pub fn trigger(&self, label: impl Into<String>) -> Button {
        Button {
            label: label.into(),
            kind: ButtonKind::Secondary,
            action: ButtonAction::OpenDialog(self.id.clone()),
        }
    }
}

impl<B: Render<Web>, A: Render<Web>> Render<Web> for Dialog<B, A> {
    fn render(&self, out: &mut Web) {
        let title_id = Id::new(format!("{}-title", self.id.as_str())).expect("extends a valid id");
        out.style(STYLE);
        DialogElement {
            id: &self.id,
            labelled_by: &title_id,
            closed_by: match self.dismiss {
                Dismiss::Anywhere => "any",
                Dismiss::Request => "closerequest",
                Dismiss::ButtonOnly => "none",
            },
        }
        .open(out);
        out.markup("<h2");
        out.id(&title_id);
        out.markup(">");
        out.text(&self.title);
        out.markup("</h2><div class=\"artx-dialog-body\">");
        self.body.render(out);
        out.markup("</div><div class=\"artx-dialog-actions\">");
        Button {
            label: self.close_label.clone(),
            kind: ButtonKind::Secondary,
            action: ButtonAction::CloseDialog(self.id.clone()),
        }
        .render(out);
        self.actions.render(out);
        out.markup("</div></dialog>");
    }
}

/// The `<dialog>` element's attributes, from the HTML standard.
///
/// `open` is left out because it shows a dialog that is not modal, and `tabindex` because the
/// standard forbids it here.
struct DialogElement<'a> {
    id: &'a Id,
    labelled_by: &'a Id,
    closed_by: &'static str,
}

impl DialogElement<'_> {
    fn open(&self, out: &mut Web) {
        out.markup("<dialog class=\"artx-dialog\"");
        out.id(self.id);
        out.attr("aria-labelledby", self.labelled_by.as_str());
        out.attr("closedby", self.closed_by);
        out.markup(">");
    }
}

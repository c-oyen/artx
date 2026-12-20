//! An admin panel with a working delete dialog and no JavaScript.
//!
//! ```text
//! cargo run --example admin --features askama -- [sidebar|navbar] [default|warm] [port]
//! ```
//!
//! It has no login. A real site must check who is asking before it shows or changes anything.

use std::{
    collections::HashMap,
    net::Ipv4Addr,
    sync::{Arc, Mutex},
};

use artx::{
    AdminShell, Button, ButtonAction, ButtonKind, Dialog, Dismiss, Href, Id, Layout, NavItem,
    Render, STYLES, Style, THEME, Web,
};
use askama::Template;
use axum::{
    Form, Router,
    extract::{Path, Request, State},
    http::{Method, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};

const USERS: Style = Style::new(
    "users",
    "
.users { overflow-x: auto; }
.users table { width: 100%; border-collapse: collapse; }
.users :is(th, td) {
  padding: calc(var(--artx-space) * 0.6) calc(var(--artx-space) * 0.5);
  border-bottom: 1px solid var(--artx-border);
  text-align: start;
}
.users th { color: var(--artx-muted); font-weight: 400; }
.users td:first-child { min-width: 5rem; overflow-wrap: anywhere; }
.users td:last-child { text-align: end; }
.users-empty {
  padding: calc(var(--artx-space) * 2);
  border: 1px dashed var(--artx-border);
  border-radius: var(--artx-radius);
  text-align: center;
}
.users-empty p { margin: 0 0 var(--artx-space); }
.users-form { max-width: 24rem; }
.users-form input {
  box-sizing: border-box;
  display: block;
  width: 100%;
  margin: calc(var(--artx-space) * 0.25) 0 var(--artx-space);
  padding: calc(var(--artx-space) * 0.5);
  border: 1px solid var(--artx-border);
  border-radius: var(--artx-radius);
  background: var(--artx-surface);
  color: var(--artx-text);
  font: inherit;
}
.users-form input:focus-visible { outline: 2px solid var(--artx-accent); outline-offset: 2px; }
.users-error { margin: 0 0 var(--artx-space); color: var(--artx-danger); }
",
);

/// A whole second look, made only of variables.
const WARM: Style = Style::new(
    "warm",
    "
:root {
  --artx-accent: #0f766e;
  --artx-surface: #fbf7f0;
  --artx-text: #2b2118;
  --artx-radius: 0;
  --artx-font: Georgia, serif;
}
",
);

const POLICY: &str = "default-src 'none'; style-src 'self'; form-action 'self'; base-uri 'none'; \
                      frame-ancestors 'none'";
const MAX_USERS: usize = 25;

struct App {
    layout: Layout,
    theme: Option<Style>,
    /// The only address whose forms are accepted, such as `http://127.0.0.1:3000`.
    origin: String,
    users: Mutex<Users>,
}

struct Users {
    next_id: u64,
    list: Vec<User>,
}

struct User {
    id: u64,
    name: String,
    role: &'static str,
    last_seen: &'static str,
}

#[derive(Template)]
#[template(
    source = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{{ title }} - Site name</title>
{% for style in styles %}<link rel="stylesheet" href="/assets/{{ style.file() }}">
{% endfor %}</head>
<body>{{ body }}</body>
</html>
"#,
    ext = "html"
)]
struct Document<'a> {
    title: &'a str,
    styles: Vec<Style>,
    body: artx::Html,
}

impl App {
    fn page(
        &self,
        path: &str,
        title: &str,
        actions: impl Render<Web>,
        body: impl Render<Web>,
    ) -> Response {
        let nav = [
            ("Users", "/users"),
            ("Articles", "/articles"),
            ("Settings", "/settings"),
        ];
        let page = Web::page(&AdminShell {
            site_name: "Site name".into(),
            menu_label: "Menu".into(),
            skip_label: "Skip to content".into(),
            nav: nav
                .map(|(label, path)| NavItem {
                    label: label.into(),
                    href: link(path),
                })
                .into(),
            layout: self.layout,
            current_path: path.into(),
            title: title.into(),
            actions,
            body,
        })
        .expect("every id on the page is unique");
        let mut styles = vec![THEME];
        styles.extend(page.styles);
        styles.extend(self.theme);
        let document = Document {
            title,
            styles,
            body: page.body,
        };
        Html(document.render().expect("the template cannot fail")).into_response()
    }

    fn form(&self, name: &str, error: Option<&'static str>) -> Response {
        self.page("/users/new", "Add user", (), AddUserForm { name, error })
    }
}

fn link(path: impl Into<String>) -> Href {
    Href::new(path).expect("is a path on this site")
}

fn add_user_button() -> Button {
    Button {
        label: "Add user".into(),
        kind: ButtonKind::Primary,
        action: ButtonAction::Link(link("/users/new")),
    }
}

struct UserList<'a>(&'a [User]);

impl Render<Web> for UserList<'_> {
    fn render(&self, out: &mut Web) {
        out.style(USERS);
        if self.0.is_empty() {
            out.markup("<div class=\"users-empty\"><p>No users yet</p>");
            add_user_button().render(out);
            out.markup("</div>");
            return;
        }
        out.markup(
            "<div class=\"users\"><table><thead><tr><th>Name</th><th>Role</th>\
             <th>Last seen</th><td></td></tr></thead><tbody>",
        );
        for user in self.0 {
            let dialog = Dialog {
                id: Id::new(format!("delete-user-{}", user.id)).expect("has no spaces"),
                title: format!("Delete {}?", user.name),
                body: "This removes the account and cannot be undone.",
                close_label: "Cancel".into(),
                actions: DeleteForm(user.id),
                dismiss: Dismiss::Request,
            };
            out.markup("<tr><td>");
            out.text(&user.name);
            out.markup("</td><td>");
            out.text(user.role);
            out.markup("</td><td>");
            out.text(user.last_seen);
            out.markup("</td><td>");
            dialog.trigger("Delete").render(out);
            dialog.render(out);
            out.markup("</td></tr>");
        }
        out.markup("</tbody></table></div>");
    }
}

struct DeleteForm(u64);

impl Render<Web> for DeleteForm {
    fn render(&self, out: &mut Web) {
        out.markup("<form method=\"post\"");
        out.url("action", &link(format!("/users/{}/delete", self.0)));
        out.markup(">");
        Button {
            label: "Delete user".into(),
            kind: ButtonKind::Danger,
            action: ButtonAction::Submit,
        }
        .render(out);
        out.markup("</form>");
    }
}

struct AddUserForm<'a> {
    name: &'a str,
    error: Option<&'static str>,
}

impl Render<Web> for AddUserForm<'_> {
    fn render(&self, out: &mut Web) {
        out.style(USERS);
        out.markup(
            "<form class=\"users-form\" method=\"post\" action=\"/users\">\
             <label for=\"name\">Name</label><input name=\"name\" required autocomplete=\"off\"",
        );
        out.id(&Id::new("name").expect("is a valid id"));
        out.attr("value", self.name);
        if let Some(error) = self.error {
            out.markup(" aria-invalid=\"true\" aria-describedby=\"name-error\" autofocus>");
            out.markup("<p class=\"users-error\"");
            out.id(&Id::new("name-error").expect("is a valid id"));
            out.markup(">");
            out.text(error);
            out.markup("</p>");
        } else {
            out.markup(">");
        }
        Button {
            label: "Add user".into(),
            kind: ButtonKind::Primary,
            action: ButtonAction::Submit,
        }
        .render(out);
        out.markup("</form>");
    }
}

async fn list_users(State(app): State<Arc<App>>) -> Response {
    let users = app.users.lock().unwrap();
    let add = (!users.list.is_empty()).then(add_user_button);
    app.page("/users", "Users", add, UserList(&users.list))
}

async fn new_user(State(app): State<Arc<App>>) -> Response {
    app.form("", None)
}

async fn create_user(
    State(app): State<Arc<App>>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let name = form.get("name").map_or("", |name| name.trim());
    if name.is_empty() {
        let form = app.form("", Some("Enter a name."));
        return (StatusCode::UNPROCESSABLE_ENTITY, form).into_response();
    }
    let mut users = app.users.lock().unwrap();
    if users.list.len() >= MAX_USERS {
        let form = app.form(name, Some("The list is full. Delete a user first."));
        return (StatusCode::CONFLICT, form).into_response();
    }
    let id = users.next_id;
    users.next_id += 1;
    users.list.push(User {
        id,
        name: name.into(),
        role: "Viewer",
        last_seen: "Never",
    });
    Redirect::to("/users").into_response()
}

async fn delete_user(State(app): State<Arc<App>>, Path(id): Path<u64>) -> Redirect {
    app.users.lock().unwrap().list.retain(|user| user.id != id);
    Redirect::to("/users")
}

async fn asset(State(app): State<Arc<App>>, Path(file): Path<String>) -> Response {
    let own = [USERS];
    let mut styles = STYLES.iter().chain(&own).chain(&app.theme);
    let Some(style) = styles.find(|style| style.file() == file) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let headers = [
        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
        (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
    ];
    (headers, style.css()).into_response()
}

async fn not_found(State(app): State<Arc<App>>, request: Request) -> Response {
    let path = request.uri().path();
    let body = "This example only has a Users page.";
    (
        StatusCode::NOT_FOUND,
        app.page(path, "Page not found", (), body),
    )
        .into_response()
}

/// Refuses forms sent from other sites, and adds the security headers to every response.
async fn protect(State(app): State<Arc<App>>, request: Request, next: Next) -> Response {
    let reads = [Method::GET, Method::HEAD].contains(request.method());
    let origin = request.headers().get(header::ORIGIN);
    let mut response = if reads || origin.is_some_and(|origin| origin == app.origin.as_str()) {
        next.run(request).await
    } else {
        let message = format!("Forms only work when the site is opened at {}", app.origin);
        (StatusCode::FORBIDDEN, message).into_response()
    };
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        header::HeaderValue::from_static(POLICY),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        header::HeaderValue::from_static("nosniff"),
    );
    response
}

fn router(app: App) -> Router {
    let app = Arc::new(app);
    Router::new()
        .route("/", get(|| async { Redirect::to("/users") }))
        .route("/users", get(list_users).post(create_user))
        .route("/users/new", get(new_user))
        .route("/users/{id}/delete", post(delete_user))
        .route("/assets/{file}", get(asset))
        .fallback(not_found)
        .layer(middleware::from_fn_with_state(app.clone(), protect))
        .with_state(app)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    let (mut layout, mut theme, mut port) = (Layout::Sidebar, None, 3000);
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "sidebar" => layout = Layout::Sidebar,
            "navbar" => layout = Layout::Navbar,
            "default" => theme = None,
            "warm" => theme = Some(WARM),
            other => match other.parse() {
                Ok(number) => port = number,
                Err(_) => {
                    eprintln!("Usage: admin [sidebar|navbar] [default|warm] [port]");
                    std::process::exit(2);
                }
            },
        }
    }
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
    let origin = format!("http://{}", listener.local_addr()?);
    println!("Open {origin}");
    let sample = [
        (42, "Ana Wijaya", "Editor", "Today"),
        (
            43,
            "Maximiliana Konstantinopoulos-Featherstonehaugh",
            "Admin",
            "Yesterday",
        ),
        (44, "Budi Santoso", "Viewer", "12 Dec"),
    ];
    let list = sample.map(|(id, name, role, last_seen)| User {
        id,
        name: name.into(),
        role,
        last_seen,
    });
    let users = Users {
        next_id: 45,
        list: list.into(),
    };
    axum::serve(
        listener,
        router(App {
            layout,
            theme,
            origin,
            users: Mutex::new(users),
        }),
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::{HeaderMap, Request, StatusCode},
    };
    use tower::ServiceExt;

    const ORIGIN: &str = "http://127.0.0.1:3000";

    fn site(names: &[&str]) -> Router {
        let list: Vec<User> = (42..)
            .zip(names)
            .map(|(id, name)| User {
                id,
                name: name.to_string(),
                role: "Editor",
                last_seen: "Today",
            })
            .collect();
        router(App {
            layout: Layout::Sidebar,
            theme: Some(WARM),
            origin: ORIGIN.into(),
            users: Mutex::new(Users { next_id: 100, list }),
        })
    }

    async fn send(site: &Router, request: Request<Body>) -> (StatusCode, HeaderMap, String) {
        let response = site.clone().oneshot(request).await.unwrap();
        let (parts, body) = response.into_parts();
        let body = to_bytes(body, usize::MAX).await.unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        (parts.status, parts.headers, body)
    }

    async fn get(site: &Router, path: &str) -> (StatusCode, HeaderMap, String) {
        send(site, Request::get(path).body(Body::empty()).unwrap()).await
    }

    async fn post(
        site: &Router,
        path: &str,
        origin: Option<&str>,
        form: &str,
    ) -> (StatusCode, HeaderMap, String) {
        let mut request =
            Request::post(path).header("content-type", "application/x-www-form-urlencoded");
        if let Some(origin) = origin {
            request = request.header("origin", origin);
        }
        send(site, request.body(Body::from(form.to_owned())).unwrap()).await
    }

    /// The stylesheets a page links, without their hashes.
    fn styles(html: &str) -> Vec<&str> {
        html.split("href=\"/assets/")
            .skip(1)
            .map(|rest| rest.split('.').next().unwrap())
            .collect()
    }

    #[tokio::test]
    async fn adding_a_user_trims_and_escapes_the_name() {
        let site = site(&[]);
        let (status, headers, _) = post(
            &site,
            "/users",
            Some(ORIGIN),
            "name=++%3Cb%3EBudi%3C%2Fb%3E+",
        )
        .await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(headers["location"], "/users");
        let (status, _, html) = get(&site, "/users").await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            html.contains("<td>&lt;b&gt;Budi&lt;/b&gt;</td><td>Viewer</td><td>Never</td>"),
            "{html}"
        );
        assert!(!html.contains("<b>"), "{html}");
        assert!(html.contains("id=\"delete-user-100\""), "{html}");
    }

    #[tokio::test]
    async fn a_blank_or_missing_name_returns_the_form_with_an_error() {
        let site = site(&[]);
        for form in ["name=+++", "name=", ""] {
            let (status, _, html) = post(&site, "/users", Some(ORIGIN), form).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{form:?}");
            assert!(html.contains("Enter a name."), "{html}");
            assert!(html.contains("action=\"/users\""), "{html}");
        }
        assert!(get(&site, "/users").await.2.contains("No users yet"));
    }

    #[tokio::test]
    async fn a_full_list_refuses_a_user_and_keeps_the_typed_name() {
        let site = site(&["Ana"; MAX_USERS - 1]);
        let (status, ..) = post(&site, "/users", Some(ORIGIN), "name=Last").await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        let (status, _, html) = post(&site, "/users", Some(ORIGIN), "name=Extra+%22one%22").await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert!(html.contains("value=\"Extra &quot;one&quot;\""), "{html}");
        assert!(html.contains("The list is full"), "{html}");
        assert!(!get(&site, "/users").await.2.contains("Extra"));
    }

    #[tokio::test]
    async fn deleting_removes_only_that_user_and_can_be_repeated() {
        let site = site(&["Ana", "Budi"]);
        for _ in 0..2 {
            let (status, headers, _) = post(&site, "/users/42/delete", Some(ORIGIN), "").await;
            assert_eq!(status, StatusCode::SEE_OTHER);
            assert_eq!(headers["location"], "/users");
        }
        let html = get(&site, "/users").await.2;
        assert!(!html.contains("Ana") && html.contains("Budi"), "{html}");
    }

    #[tokio::test]
    async fn an_empty_list_offers_one_add_button() {
        let html = get(&site(&[]), "/users").await.2;
        assert!(html.contains("No users yet"), "{html}");
        assert_eq!(html.matches("href=\"/users/new\"").count(), 1, "{html}");
    }

    #[tokio::test]
    async fn posts_from_another_origin_change_nothing() {
        let site = site(&["Ana"]);
        for origin in [
            None,
            Some("null"),
            Some("http://evil.example"),
            Some("http://127.0.0.1:3000.evil.example"),
            Some("https://127.0.0.1:3000"),
        ] {
            for path in ["/users", "/users/42/delete"] {
                let (status, ..) = post(&site, path, origin, "name=Eve").await;
                assert_eq!(status, StatusCode::FORBIDDEN, "{origin:?} {path}");
            }
        }
        let html = get(&site, "/users").await.2;
        assert!(html.contains("Ana") && !html.contains("Eve"), "{html}");
    }

    #[tokio::test]
    async fn pages_link_only_the_styles_they_use_with_the_theme_last() {
        let site = site(&["Ana"]);
        let list = get(&site, "/users").await.2;
        assert_eq!(
            styles(&list),
            ["theme", "shell", "button", "users", "dialog", "warm"]
        );
        let form = get(&site, "/users/new").await.2;
        assert_eq!(styles(&form), ["theme", "shell", "users", "button", "warm"]);

        for link in list.split("href=\"").skip(1) {
            let link = link.split('"').next().unwrap();
            if link.starts_with("/assets/") {
                let (status, headers, css) = get(&site, link).await;
                assert_eq!(status, StatusCode::OK, "{link}");
                assert_eq!(headers["content-type"], "text/css; charset=utf-8");
                assert!(!css.is_empty(), "{link}");
            }
        }
        let (status, ..) = get(&site, "/assets/theme.0.css").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn every_response_carries_the_strict_policy() {
        let site = site(&["Ana"]);
        for path in ["/users", "/users/new", "/nowhere", "/assets/nowhere"] {
            assert_eq!(
                get(&site, path).await.1["content-security-policy"],
                "default-src 'none'; style-src 'self'; form-action 'self'; base-uri 'none'; \
                 frame-ancestors 'none'",
                "{path}"
            );
        }
    }
}

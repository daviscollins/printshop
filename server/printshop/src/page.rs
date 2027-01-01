//! The page itself and the files that belong to it.

use crate::access::{Member, Visitor};
use crate::app::App;
use crate::web::{HTML, Refuse, Reply, Request};
use std::fs;
use std::path::Path;

/// For files whose name changes whenever what's in them does.
pub const FOREVER: &str = "private, max-age=31536000, immutable";

/// Whether an address gets the page. web/src/lib/address.ts makes them.
pub fn is_page(path: &str) -> bool {
    match path.strip_prefix('/') {
        Some("" | "usage" | "equipment" | "projects") => true,
        // A project, or a group, with the groups it's in
        Some(path) => path.strip_prefix("projects/").is_some_and(|names| names.split('/').all(|name| !name.is_empty())),
        None => false,
    }
}

pub fn page(app: &App, request: &mut Request) -> Result<Reply, Refuse> {
    let member = match app.visitor(request) {
        Visitor::Stranger => return sign_in_page(app),
        Visitor::Member(member) => member,
    };
    let Ok(page) = fs::read_to_string(app.config.built_page.join("index.html")) else {
        return Err(Refuse::new(503, "The page hasn't been built. Run npm run build in the web folder."));
    };
    Ok(Reply::new(
        match member {
            Member::Owner(_) => page,
            Member::Guest => page.replacen(r#"<html lang="en">"#, r#"<html lang="en" data-guest>"#, 1),
        },
        HTML,
    ))
}

fn sign_in_page(app: &App) -> Result<Reply, Refuse> {
    let page = read(&app.config.static_files.join("login.html"))?;
    let page = String::from_utf8_lossy(&page);
    let demo = escape(&app.config.demo_url);
    let link = format!(r#"<p class="demo">Looking for the demo? <a href="{demo}">Try it here</a></p>"#);
    Ok(Reply::new(page.replacen("<!-- demo -->", if demo.is_empty() { "" } else { &link }, 1), HTML))
}

/// Phones fetch these without the sign-in cookie.
pub fn icon(app: &App, request: &mut Request) -> Result<Reply, Refuse> {
    let name = match request.path().trim_start_matches('/') {
        "apple-touch-icon.png" => "icon-180.png",
        name => name,
    };
    let kind = match name.rsplit('.').next() {
        Some("svg") => "image/svg+xml",
        Some("webmanifest") => "application/manifest+json; charset=utf-8",
        _ => "image/png",
    };
    Ok(Reply::new(read(&app.config.static_files.join(name))?, kind))
}

/// How a device at home gets to trust https://printshop.local.
pub fn https_help(app: &App, request: &mut Request) -> Result<Reply, Refuse> {
    if !app.config.local_https {
        return Err(nothing_here(app, request));
    }
    Ok(Reply::new(read(&app.config.static_files.join("https.html"))?, HTML))
}

pub fn certificate(app: &App, request: &mut Request) -> Result<Reply, Refuse> {
    if !app.config.local_https {
        return Err(nothing_here(app, request));
    }
    match fs::read(app.config.local_certificate()) {
        Ok(certificate) => Ok(Reply::new(certificate, "application/x-x509-ca-cert")),
        Err(_) => Err(Refuse::new(503, "There's no certificate yet. Run setup.sh again.")),
    }
}

/// What the page is built of.
pub fn asset(app: &App, request: &mut Request, _: &Member) -> Result<Reply, Refuse> {
    let name = request.path().strip_prefix("/assets/").unwrap_or_default();
    let kind = match name.rsplit_once('.') {
        Some((_, "js")) => "text/javascript; charset=utf-8",
        Some((_, "css")) => "text/css; charset=utf-8",
        _ => return Err(Refuse::not_found()),
    };
    let is_plain =
        |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"_-".contains(&byte));
    if !name.split('.').all(is_plain) {
        return Err(Refuse::not_found());
    }
    let file = fs::read(app.config.built_page.join("assets").join(name)).map_err(|_| Refuse::not_found())?;
    Ok(Reply::new(file, kind).with("Cache-Control", FOREVER))
}

/// Strangers aren't told what there is and what there isn't.
pub fn nothing_here(app: &App, request: &Request) -> Refuse {
    match app.visitor(request) {
        Visitor::Stranger => Refuse::new(401, "Sign in first"),
        Visitor::Member(_) => Refuse::not_found(),
    }
}

/// A file that comes with printshop, so it's a broken installation if it's missing.
fn read(path: &Path) -> Result<Vec<u8>, Refuse> {
    fs::read(path).map_err(|error| {
        crate::clock::log(format!("{}: {error}", path.display()));
        Refuse::new(500, "Something went wrong")
    })
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#x27;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_of_the_page() {
        for path in ["/", "/usage", "/equipment", "/projects", "/projects/floppy-eggs", "/projects/Gifts/For-Leo/Hilda"]
        {
            assert!(is_page(path), "{path}");
        }
        for path in ["", "/equipment/x", "/projects/", "/projects/a/", "/projects/a//b", "/usage/", "usage"] {
            assert!(!is_page(path), "{path}");
        }
    }

    #[test]
    fn a_link_cant_end_its_quotes() {
        assert_eq!(escape(r#"https://demo.example.test/?a&""#), "https://demo.example.test/?a&amp;&quot;");
    }
}

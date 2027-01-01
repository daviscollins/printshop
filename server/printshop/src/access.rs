//! Who is asking. This is the only place that decides it.
//!
//! The owner can do everything. Guests can look, at less. Everyone else gets the sign-in page. Requests from the home
//! network are the owner's, and ones from the public address need a session.

use crate::config::{Config, MOVED_HOST};
use crate::web::{Refuse, Request};
use rules::sign_ins::Session;

/// Proof that it's the owner who asks. Nothing outside this file can make one, so what needs it can't be reached by
/// anyone else.
#[derive(Debug)]
pub struct Owner(());

/// Somebody who may look.
#[derive(Debug)]
pub enum Member {
    Owner(Owner),
    Guest,
}

#[derive(Debug)]
pub enum Visitor {
    Member(Member),
    Stranger,
}

/// Whether it's from the internet. Caddy marks those requests, and overwrites any mark a visitor sends.
pub fn is_public(request: &Request, config: &Config) -> bool {
    let marked = request.header("X-Printshop-Public").is_some();
    config.public_host.as_ref().is_some_and(|public| marked || request.host() == *public)
}

/// `session` finds out whose session a cookie is. It's only asked for the public address.
pub fn visitor(request: &Request, config: &Config, session: impl FnOnce(&str) -> Option<Session>) -> Visitor {
    let session = if is_public(request, config) {
        session(request.header("Cookie").unwrap_or_default())
    } else {
        Some(Session::Owner)
    };
    match session {
        Some(Session::Owner) => Visitor::Member(Member::Owner(Owner(()))),
        Some(Session::Guest) => Visitor::Member(Member::Guest),
        None => Visitor::Stranger,
    }
}

/// Stops other websites from reaching printshop through the owner's browser, under a name of theirs.
pub fn check_host(request: &Request, config: &Config) -> Result<(), Refuse> {
    if config.hosts.contains(&request.host()) { Ok(()) } else { Err(Refuse::new(403, "Unknown host name")) }
}

/// Before anything is changed: other websites can't send the X-Printshop header, so they can't make changes through
/// the owner's browser. At the public address the browser also says where the request came from.
pub fn check_change(request: &Request, config: &Config) -> Result<(), Refuse> {
    let refused = || Refuse::new(403, "Request refused");
    if !config.hosts.contains(&request.host()) || request.header("X-Printshop") != Some("1") {
        return Err(refused());
    }
    if let Some(public) = moved_to(request, config) {
        return Err(has_moved(public));
    }
    let origin = config.public_host.as_ref().map(|public| format!("https://{public}"));
    if is_public(request, config) && request.header("Origin") != origin.as_deref() {
        return Err(refused());
    }
    Ok(())
}

/// The public address, if it was asked for under the old one at home.
pub fn moved_to<'a>(request: &Request, config: &'a Config) -> Option<&'a str> {
    let public = config.public_host.as_deref()?;
    (!is_public(request, config) && request.host() == MOVED_HOST).then_some(public)
}

pub fn has_moved(public: &str) -> Refuse {
    Refuse::new(401, format!("printshop is now at https://{public}"))
}

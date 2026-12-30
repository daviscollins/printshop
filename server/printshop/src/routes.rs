//! Everything the server answers, and who may ask for it. specs/016-rust-server/contracts/http-routes.md is the same
//! list for people.
//!
//! A route is the owner's, unless it's made with `guests` or `anyone`. What answers the owner has to be given an
//! `Owner`, and only access.rs can make one.

use crate::access::{self, Member, Owner, Visitor};
use crate::app::App;
use crate::page;
use crate::web::Method::{Get, Post};
use crate::web::{Method, Refuse, Reply, Request};
use Path::{Exact, Page, Under};
use rules::shop::Event;
use serde_json::json;

const LARGEST_BODY: u64 = 100_000;
const LOOK_ONLY: &str = "Guests can look, not change things";

pub struct Route {
    pub method: Method,
    pub path: Path,
    answer: Answer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Path {
    Exact(&'static str),
    /// Everything that starts like this.
    Under(&'static str),
    /// The addresses that get the page.
    Page,
}

pub type ToOwner = fn(&App, &mut Request, &Owner) -> Result<Reply, Refuse>;
pub type ToMember = fn(&App, &mut Request, &Member) -> Result<Reply, Refuse>;
pub type ToAnyone = fn(&App, &mut Request) -> Result<Reply, Refuse>;

enum Answer {
    Owner(ToOwner),
    Guests(ToMember),
    Anyone(ToAnyone),
}

/// Who may ask for a route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Owner,
    Guests,
    Anyone,
}

impl Route {
    pub fn who(&self) -> Who {
        match self.answer {
            Answer::Owner(_) => Who::Owner,
            Answer::Guests(_) => Who::Guests,
            Answer::Anyone(_) => Who::Anyone,
        }
    }

    fn matches(&self, method: Method, path: &str) -> bool {
        self.method.is_looking() == method.is_looking()
            && match self.path {
                Exact(exact) => path == exact,
                Under(start) => path.starts_with(start),
                Page => page::is_page(path),
            }
    }
}

/// A route for the owner only, which is what it is unless it says otherwise.
pub const fn route(method: Method, path: Path, answer: ToOwner) -> Route {
    Route { method, path, answer: Answer::Owner(answer) }
}

/// A route for guests too. What they get is up to what answers.
pub const fn guests(method: Method, path: Path, answer: ToMember) -> Route {
    Route { method, path, answer: Answer::Guests(answer) }
}

/// A route for strangers too.
pub const fn anyone(method: Method, path: Path, answer: ToAnyone) -> Route {
    Route { method, path, answer: Answer::Anyone(answer) }
}

pub static ROUTES: &[Route] = &[
    anyone(Get, Exact(PING), |_, _| Ok(Reply::json(&json!({"ok": true})))),
    anyone(Get, Page, page::page),
    anyone(Get, Exact("/icon.svg"), page::icon),
    anyone(Get, Exact("/icon-180.png"), page::icon),
    anyone(Get, Exact("/icon-192.png"), page::icon),
    anyone(Get, Exact("/icon-512.png"), page::icon),
    anyone(Get, Exact("/icon-mask.png"), page::icon),
    anyone(Get, Exact("/apple-touch-icon.png"), page::icon),
    anyone(Get, Exact("/app.webmanifest"), page::icon),
    anyone(Get, Exact("/https"), page::https_help),
    anyone(Get, Exact("/printshop-local.crt"), page::certificate),
    anyone(Get, Under("/get/"), |_, _| not_built()),
    guests(Get, Under("/assets/"), page::asset),
    guests(Get, Exact("/api/state"), |_, _, _| not_built()),
    guests(Get, Exact("/api/projects"), |_, _, _| not_built()),
    guests(Get, Exact("/api/usage"), |_, _, _| not_built()),
    guests(Get, Exact("/api/catalog"), |_, _, _| not_built()),
    guests(Get, Under("/file/"), |_, _, _| not_built()),
    guests(Get, Under("/save/"), |_, _, _| not_built()),
    guests(Get, Under("/thumb/"), |_, _, _| not_built()),
    guests(Get, Under("/photo/"), |_, _, _| not_built()),
    route(Get, Exact("/api/guests"), |_, _, _| not_built()),
    route(Get, Exact("/api/setup"), |_, _, _| not_built()),
    route(Get, Exact("/api/updates"), |_, _, _| not_built()),
    // Signing in. Only at the public address, which `change` checks
    anyone(Post, Exact("/api/auth/start"), |_, _| not_built()),
    anyone(Post, Exact("/api/auth/add-start"), |_, _| not_built()),
    anyone(Post, Exact("/api/auth/login"), |_, _| not_built()),
    anyone(Post, Exact("/api/auth/add"), |_, _| not_built()),
    anyone(Post, Exact("/api/auth/guest"), |_, _| not_built()),
    anyone(Post, Exact("/api/auth/out"), |_, _| not_built()),
    // Spools
    route(Post, Exact("/api/spool"), |_, _, _| not_built()),
    route(Post, Exact("/api/spool/finish"), |_, _, _| not_built()),
    route(Post, Exact("/api/spool/reopen"), |_, _, _| not_built()),
    route(Post, Exact("/api/use"), |_, _, _| not_built()),
    route(Post, Exact("/api/delete"), |_, _, _| not_built()),
    route(Post, Exact("/api/slot"), |_, _, _| not_built()),
    route(Post, Exact("/api/restore"), |_, _, _| not_built()),
    route(Post, Exact("/api/low"), |_, _, _| not_built()),
    // Equipment
    route(Post, Exact("/api/part"), |_, _, _| not_built()),
    route(Post, Exact("/api/part/use"), |_, _, _| not_built()),
    route(Post, Exact("/api/part/delete"), |_, _, _| not_built()),
    route(Post, Exact("/api/part/arrived"), |_, _, _| not_built()),
    route(Post, Exact("/api/part/kit"), |_, _, _| not_built()),
    route(Post, Exact("/api/care"), |_, _, _| not_built()),
    // Orders
    route(Post, Exact("/api/order/read"), |_, _, _| not_built()),
    route(Post, Exact("/api/order/add"), |_, _, _| not_built()),
    route(Post, Exact("/api/order/arrived"), |_, _, _| not_built()),
    // Setting up
    route(Post, Exact("/api/setup/printer"), |_, _, _| not_built()),
    route(Post, Exact("/api/setup/printer/name"), |_, _, _| not_built()),
    route(Post, Exact("/api/setup/printer/hours"), |_, _, _| not_built()),
    route(Post, Exact("/api/setup/printer/remove"), |_, _, _| not_built()),
    route(Post, Exact("/api/setup/bambu/code"), |_, _, _| not_built()),
    route(Post, Exact("/api/setup/bambu/login"), |_, _, _| not_built()),
    route(Post, Exact("/api/sync"), |_, _, _| not_built()),
    route(Post, Exact("/api/settings"), |app, request, _| {
        let body = request.json(LARGEST_BODY)?;
        app.change(Event::SettingsChosen { body })
    }),
    route(Post, Exact("/api/updates/check"), |_, _, _| not_built()),
    route(Post, Exact("/api/updates/seen"), |_, _, _| not_built()),
    route(Post, Exact("/api/updates/install"), |_, _, _| not_built()),
    route(Post, Exact("/api/guest/new"), |_, _, _| not_built()),
    route(Post, Exact("/api/guest/remove"), |_, _, _| not_built()),
    // Projects
    route(Post, Exact("/api/project/upload"), |_, _, _| not_built()),
    route(Post, Exact("/api/project/new"), |_, _, _| not_built()),
    route(Post, Exact("/api/project/edit"), |_, _, _| not_built()),
    route(Post, Exact("/api/project/file"), |_, _, _| not_built()),
    route(Post, Exact("/api/project/piece"), |_, _, _| not_built()),
    route(Post, Exact("/api/project/favorite"), |_, _, _| not_built()),
    route(Post, Exact("/api/project/drawer"), |_, _, _| not_built()),
    route(Post, Exact("/api/project/photo"), |_, _, _| not_built()),
    route(Post, Exact("/api/project/small"), |_, _, _| not_built()),
    route(Post, Exact("/api/project/preview"), |_, _, _| not_built()),
    route(Post, Exact("/api/project/move"), |_, _, _| not_built()),
    route(Post, Exact("/api/project/restore"), |_, _, _| not_built()),
    route(Post, Exact("/api/project/print"), |_, _, _| not_built()),
    route(Post, Exact("/api/project/link"), |_, _, _| not_built()),
];

/// Also answered under a name that printshop doesn't know, for Docker and setup.sh.
const PING: &str = "/api/ping";

fn not_built() -> Result<Reply, Refuse> {
    Err(Refuse::new(501, "This part isn't built yet."))
}

pub fn answer(app: &App, request: &mut Request) -> Result<Reply, Refuse> {
    answer_from(ROUTES, app, request)
}

/// As `answer`, from another list, for tests.
pub fn answer_from(routes: &[Route], app: &App, request: &mut Request) -> Result<Reply, Refuse> {
    let route = routes.iter().find(|route| route.matches(request.method, request.path()));
    if request.method.is_looking() {
        if request.path() != PING {
            access::check_host(request, &app.config)?;
            if let Some(public) = access::moved_to(request, &app.config) {
                if request.path().starts_with("/api/") {
                    return Err(access::has_moved(public));
                }
                return Ok(Reply::redirect(format!(
                    "https://{public}/{}",
                    request.target.trim_start_matches(['/', '\\'])
                )));
            }
        }
    } else {
        access::check_change(request, &app.config)?;
        if request.path().starts_with("/api/auth/") {
            if !access::is_public(request, &app.config) {
                return Err(Refuse::new(403, "Request refused"));
            }
            if route.is_none() {
                return Err(Refuse::not_found());
            }
        }
    }
    let Some(route) = route else { return Err(missing(app, request)) };
    match (&route.answer, &app.visitor(request)) {
        (Answer::Anyone(answer), _) => answer(app, request),
        (_, Visitor::Stranger) => Err(Refuse::new(401, "Sign in first")),
        (Answer::Guests(answer), Visitor::Member(member)) => answer(app, request, member),
        (Answer::Owner(answer), Visitor::Member(Member::Owner(owner))) => answer(app, request, owner),
        (Answer::Owner(_), Visitor::Member(Member::Guest)) => Err(Refuse::new(403, LOOK_ONLY)),
    }
}

/// A guest who tries to change something hears that they can't, whether or not there is such a thing.
fn missing(app: &App, request: &Request) -> Refuse {
    match app.visitor(request) {
        Visitor::Member(Member::Guest) if !request.method.is_looking() => Refuse::new(403, LOOK_ONLY),
        _ => page::nothing_here(app, request),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_route_is_the_owners_unless_it_says_otherwise() {
        assert_eq!(route(Get, Exact("/api/new"), |_, _, _| not_built()).who(), Who::Owner);
        assert!(ROUTES.iter().filter(|route| route.method == Post).all(|route| match route.path {
            Exact(path) if path.starts_with("/api/auth/") => route.who() == Who::Anyone,
            _ => route.who() == Who::Owner,
        }));
    }

    #[test]
    fn nothing_is_listed_twice() {
        for (at, route) in ROUTES.iter().enumerate() {
            let is_same = |other: &&Route| other.method == route.method && other.path == route.path;
            assert_eq!(ROUTES.iter().filter(is_same).count(), 1, "{at}: {:?}", route.path);
        }
    }
}

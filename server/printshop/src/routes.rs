//! Everything the server answers, and who may ask for it. specs/016-rust-server/contracts/http-routes.md is the same
//! list for people.
//!
//! A route is the owner's, unless it's made with `guests` or `anyone`. What answers the owner has to be given an
//! `Owner`, and only access.rs can make one.

use crate::access::{self, Member, Owner, Visitor};
use crate::app::App;
use crate::clock::{now, with_moment};
use crate::web::Method::{Get, Post};
use crate::web::{JSON, Method, Place, Refuse, Reply, Request, TOO_MANY};
use crate::{bambu, files_out, order_text, page, setup, sign_in, updates};
use Path::{Exact, Page, Under};
use rules::catalog;
use rules::json::Object;
use rules::loose::text;
use rules::parts::edit::PartChange;
use rules::shop::{Event, SpoolChange};
use rules::sign_ins::SignIn;
use rules::view::guest::GuestState;
use rules::view::projects::GuestFiles;
use rules::view::state::Site;
use serde_json::json;

pub const LARGEST_BODY: u64 = 100_000;
const LARGEST_ORDER: u64 = 25 << 20;
/// How many strangers are answered at once. It's half of all connections, or they could keep everyone else out by
/// sending slowly.
const MOST_STRANGERS: usize = 128;
pub const LOOK_ONLY: &str = "Guests can look, not change things";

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
/// What happens when the page sends this.
pub type ToEvent = fn(Object) -> Event;

enum Answer {
    Owner(ToOwner),
    Change(ToEvent),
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
            Answer::Owner(_) | Answer::Change(_) => Who::Owner,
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

/// A route by which the owner changes something, with nothing else to it.
pub const fn change(path: &'static str, event: ToEvent) -> Route {
    Route { method: Post, path: Exact(path), answer: Answer::Change(event) }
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
    anyone(Get, Under("/get/"), files_out::linked),
    guests(Get, Under("/assets/"), page::asset),
    guests(Get, Exact("/api/state"), state),
    guests(Get, Exact("/api/projects"), files_out::projects),
    guests(Get, Exact("/api/usage"), files_out::usage),
    guests(Get, Exact("/api/catalog"), |_, _, _| Ok(Reply::new(catalog::JSON, JSON))),
    guests(Get, Under("/file/"), files_out::file),
    guests(Get, Under("/save/"), files_out::save),
    guests(Get, Under("/thumb/"), files_out::thumb),
    guests(Get, Under("/photo/"), files_out::photo),
    route(Get, Exact("/api/guests"), |app, _, _| Ok(Reply::json(&app.shared.read(|shop| shop.sign_ins.view_guests())))),
    route(Get, Exact("/api/setup"), setup::view),
    route(Get, Exact("/api/updates"), updates::view),
    // Signing in. Only at the public address, which `change` checks
    anyone(Post, Exact("/api/auth/start"), sign_in::start),
    anyone(Post, Exact("/api/auth/add-start"), sign_in::start_adding),
    anyone(Post, Exact("/api/auth/login"), sign_in::by_key),
    anyone(Post, Exact("/api/auth/add"), sign_in::add_key),
    anyone(Post, Exact("/api/auth/guest"), sign_in::by_guest_link),
    anyone(Post, Exact("/api/auth/out"), sign_in::out),
    // Spools
    change("/api/spool", |body| Event::SpoolChanged { change: SpoolChange::Edit, body }),
    change("/api/spool/finish", |body| Event::SpoolChanged { change: SpoolChange::Finish, body }),
    change("/api/spool/reopen", |body| Event::SpoolChanged { change: SpoolChange::Reopen, body }),
    change("/api/use", |body| Event::SpoolChanged { change: SpoolChange::TakeOff, body }),
    change("/api/delete", |body| Event::SpoolChanged { change: SpoolChange::Delete, body }),
    change("/api/slot", |body| Event::SpoolChanged { change: SpoolChange::Assign, body }),
    change("/api/restore", |body| Event::SpoolChanged { change: SpoolChange::Restore, body }),
    change("/api/low", |body| Event::SpoolChanged { change: SpoolChange::SetLow, body }),
    // Equipment
    change("/api/part", |body| Event::PartChanged { change: PartChange::Edit, body }),
    change("/api/part/use", |body| Event::PartChanged { change: PartChange::Use, body }),
    change("/api/part/delete", |body| Event::PartChanged { change: PartChange::Delete, body }),
    change("/api/part/arrived", |body| Event::PartChanged { change: PartChange::Arrived, body }),
    change("/api/part/kit", |body| Event::PartChanged { change: PartChange::StarterKit, body }),
    change("/api/care", |body| Event::CareDone { body }),
    // Orders
    route(Post, Exact("/api/order/read"), read_order),
    change("/api/order/add", |body| Event::OrderAdded { body }),
    change("/api/order/arrived", |_| Event::OrdersArrived),
    // Setting up
    route(Post, Exact("/api/setup/printer"), setup::set_printer),
    change("/api/setup/printer/name", |body| Event::RenamePrinter { body }),
    change("/api/setup/printer/hours", |body| Event::HoursEntered { body }),
    change("/api/setup/printer/remove", |body| Event::RemovePrinter { body }),
    route(Post, Exact("/api/setup/bambu/code"), bambu::send_code),
    route(Post, Exact("/api/setup/bambu/login"), bambu::sign_in),
    change("/api/sync", |_| Event::AccountWanted),
    change("/api/settings", |body| Event::SettingsChosen { body }),
    route(Post, Exact("/api/updates/check"), updates::check),
    change("/api/updates/seen", |body| Event::ReleaseSeen { body }),
    route(Post, Exact("/api/updates/install"), updates::install),
    route(Post, Exact("/api/guest/new"), sign_in::new_guest),
    change("/api/guest/remove", |body| Event::SignIn(SignIn::GuestRemoved { id: text(body.get("id")) })),
    // Projects
    route(Post, Exact("/api/project/upload"), files_out::upload),
    route(Post, Exact("/api/project/new"), files_out::create),
    route(Post, Exact("/api/project/edit"), files_out::edit),
    route(Post, Exact("/api/project/file"), files_out::edit_file),
    route(Post, Exact("/api/project/piece"), files_out::piece),
    route(Post, Exact("/api/project/favorite"), files_out::favorite),
    route(Post, Exact("/api/project/drawer"), files_out::drawer),
    route(Post, Exact("/api/project/photo"), files_out::main_photo),
    route(Post, Exact("/api/project/small"), files_out::small),
    route(Post, Exact("/api/project/preview"), files_out::preview),
    route(Post, Exact("/api/project/move"), files_out::move_file),
    route(Post, Exact("/api/project/convert"), files_out::convert),
    route(Post, Exact("/api/project/restore"), files_out::restore),
    route(Post, Exact("/api/project/print"), files_out::print),
    route(Post, Exact("/api/project/link"), files_out::link),
];

fn state(app: &App, _: &mut Request, member: &Member) -> Result<Reply, Refuse> {
    let here = app.updates.here(now());
    let site = Site {
        host: app.config.public_host.as_deref().unwrap_or_default(),
        has_local_https: app.config.local_https,
        here: &here,
    };
    app.shared.read(|shop| {
        let state = with_moment(|moment| shop.state(site, moment));
        Ok(match member {
            Member::Owner(_) => Reply::json(&state),
            Member::Guest => {
                let allowed = GuestFiles::new(shop.view_projects(&[]).as_ref());
                Reply::json(&GuestState::new(state, |print| allowed.may_name(print)))
            }
        })
    })
}

fn read_order(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    let mut raw = Vec::new();
    request.file(&mut raw, LARGEST_ORDER)?;
    let order = order_text::read(raw).map_err(|problem| Refuse::new(400, problem))?;
    Ok(Reply::json(&app.shared.read(|shop| with_moment(|moment| shop.view_order(order, moment)))))
}

/// Also answered under a name that printshop doesn't know, for Docker and setup.sh.
const PING: &str = "/api/ping";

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
    let visitor = app.visitor(request);
    let stranger = matches!(visitor, Visitor::Stranger).then(|| Place::take(&app.strangers));
    if stranger.as_ref().is_some_and(|place| place.number > MOST_STRANGERS) {
        return Err(Refuse::new(503, TOO_MANY));
    }
    let Some(route) = route else { return Err(missing(app, request)) };
    match (&route.answer, &visitor) {
        (Answer::Anyone(answer), _) => answer(app, request),
        (_, Visitor::Stranger) => Err(Refuse::new(401, "Sign in first")),
        (Answer::Guests(answer), Visitor::Member(member)) => answer(app, request, member),
        (Answer::Owner(answer), Visitor::Member(Member::Owner(owner))) => answer(app, request, owner),
        (Answer::Change(event), Visitor::Member(Member::Owner(_))) => app.change(event(request.json(LARGEST_BODY)?)),
        (Answer::Owner(_) | Answer::Change(_), Visitor::Member(Member::Guest)) => Err(Refuse::new(403, LOOK_ONLY)),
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
        assert_eq!(route(Get, Exact("/api/new"), updates::view).who(), Who::Owner);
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

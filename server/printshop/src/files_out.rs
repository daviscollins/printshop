//! Sends the files that are in projects, their saved copies and their pictures, and what's known of them all.

use crate::access::{Member, Owner};
use crate::app::App;
use crate::clock::{new_id, now};
use crate::projects::ProjectDesk;
use crate::routes::{LARGEST_BODY, LOOK_ONLY};
use crate::web::{Refuse, Reply, Request, percent_decode, percent_encode};
use rules::json::Object;
use rules::projects::LARGEST_FILE;
use rules::projects::names::base;
use rules::view::projects::{GuestFiles, for_guests};
use serde_json::{Value, json};
use std::fs::File;
use std::path::PathBuf;

const LARGEST_PREVIEW: u64 = 650_000;
/// Private, since a cache between here and the browser would answer without asking who may see it.
const FOREVER: &str = "private, max-age=31536000, immutable";
const ALWAYS_ASK: &str = "no-cache";

/// Everything about the projects, or only that nothing changed since the page last asked.
pub fn projects(app: &App, request: &mut Request, member: &Member) -> Result<Reply, Refuse> {
    let is_guest = matches!(member, Member::Guest);
    app.shared.read(|shop| {
        let spools = shop.shown_spools();
        let places: Vec<&str> = spools.iter().map(|spool| spool.loaded.as_str()).collect();
        let places = format!("{:x}", md5::compute(json!(places).to_string()));
        let who = if is_guest { "g" } else { "" };
        let rev = format!("{who}{}-{}-{}", shop.projects.rev, shop.rev, &places[..8]);
        if request.target.ends_with(&format!("?rev={rev}")) {
            return Ok(Reply::json(&json!({"same": true})));
        }
        let mut view = shop.view_projects(&spools).map_or_else(|| json!({"on": false}), |view| json!(view));
        if is_guest {
            view = for_guests(&view);
        }
        view["rev"] = rev.into();
        Ok(Reply::json(&view))
    })
}

pub fn usage(app: &App, _: &mut Request, member: &Member) -> Result<Reply, Refuse> {
    app.shared.read(|shop| match member {
        Member::Owner(_) => Ok(Reply::json(&shop.usage())),
        Member::Guest => shop.guest_usage().map(|usage| Reply::json(&usage)).ok_or_else(|| Refuse::new(403, LOOK_ONLY)),
    })
}

/// What's after `/file/` and the like. Guests only get what's on their page, and nobody hears that there's more.
fn asked(
    app: &App,
    request: &Request,
    member: &Member,
    start: &str,
    is_allowed: impl FnOnce(&GuestFiles, &str) -> bool,
) -> Result<String, Refuse> {
    let path = percent_decode(request.path()).ok_or_else(Refuse::not_found)?;
    let rest = path.strip_prefix(start).ok_or_else(Refuse::not_found)?;
    let may_see = match member {
        Member::Owner(_) => true,
        Member::Guest => is_allowed(&app.shared.read(|shop| GuestFiles::new(shop.view_projects(&[]).as_ref())), rest),
    };
    if may_see { Ok(rest.to_owned()) } else { Err(Refuse::not_found()) }
}

fn by_key(allowed: &GuestFiles, rest: &str) -> bool {
    allowed.may_see(rest.split('/').next().unwrap_or_default())
}

/// A copy's name or a small picture's, and nothing that could be a path.
fn is_key(key: &str) -> bool {
    key.len() == 32 && key.bytes().all(|letter| letter.is_ascii_digit() || (b'a'..=b'f').contains(&letter))
}

/// A file in the 3D Prints folder.
pub fn file(app: &App, request: &mut Request, member: &Member) -> Result<Reply, Refuse> {
    let path = asked(app, request, member, "/file/", GuestFiles::may_open)?;
    Reply::file(&find(app, &path)?, &path, ALWAYS_ASK, request)
}

/// A saved copy of a model: `/save/<copy>/<name>`
pub fn save(app: &App, request: &mut Request, member: &Member) -> Result<Reply, Refuse> {
    let rest = asked(app, request, member, "/save/", by_key)?;
    match rest.split_once('/') {
        Some((key, name)) if is_key(key) && !name.is_empty() && !name.contains('/') => {
            Reply::file(&app.projects.store.copy_of(key), name, ALWAYS_ASK, request)
        }
        _ => Err(Refuse::not_found()),
    }
}

/// A model's picture: `/thumb/<copy>`
pub fn thumb(app: &App, request: &mut Request, member: &Member) -> Result<Reply, Refuse> {
    picture(app, request, member, "/thumb/", |key| (app.projects.store.picture_of(key), "picture.png"))
}

/// The small copy of a picture: `/photo/<key>`
pub fn photo(app: &App, request: &mut Request, member: &Member) -> Result<Reply, Refuse> {
    picture(app, request, member, "/photo/", |key| (app.projects.pictures.file(key), "picture.jpg"))
}

fn picture(
    app: &App,
    request: &Request,
    member: &Member,
    start: &str,
    place: impl Fn(&str) -> (PathBuf, &'static str),
) -> Result<Reply, Refuse> {
    let rest = asked(app, request, member, start, by_key)?;
    let key = rest.strip_suffix('/').unwrap_or(&rest);
    if !is_key(key) {
        return Err(Refuse::not_found());
    }
    let (path, name) = place(key);
    Reply::file(&path, name, FOREVER, request)
}

/// A file that a link was made for, without signing in: `/get/<code>/<name>`
pub fn linked(app: &App, request: &mut Request) -> Result<Reply, Refuse> {
    let code = request.path().split('/').nth(2).unwrap_or_default();
    let path = app.projects.linked(code, now()).ok_or_else(|| Refuse::new(404, "That link has expired"))?;
    Reply::file(&find(app, &path)?, &path, ALWAYS_ASK, request)
}

fn find(app: &App, path: &str) -> Result<PathBuf, Refuse> {
    app.projects.folder().and_then(|folder| folder.find(path)).map_err(|_| Refuse::not_found())
}

// ── changes ──

type Change<T> = fn(&ProjectDesk, &Object) -> Result<T, Refuse>;

fn answer(app: &App, request: &mut Request, change: Change<Value>) -> Result<Reply, Refuse> {
    Ok(Reply::json(&change(&app.projects, &request.json(LARGEST_BODY)?)?))
}

fn done(app: &App, request: &mut Request, most: u64, change: Change<()>) -> Result<Reply, Refuse> {
    change(&app.projects, &request.json(most)?)?;
    Ok(Reply::json(&json!({"ok": true})))
}

pub fn create(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    answer(app, request, ProjectDesk::create)
}

pub fn edit(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    answer(app, request, ProjectDesk::edit)
}

pub fn move_file(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    answer(app, request, ProjectDesk::move_file)
}

pub fn convert(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    answer(app, request, ProjectDesk::convert)
}

pub fn restore(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    answer(app, request, ProjectDesk::restore)
}

pub fn edit_file(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    done(app, request, LARGEST_BODY, ProjectDesk::edit_file)
}

pub fn piece(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    done(app, request, LARGEST_BODY, ProjectDesk::set_piece)
}

pub fn favorite(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    done(app, request, LARGEST_BODY, ProjectDesk::set_favorite)
}

pub fn drawer(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    done(app, request, LARGEST_BODY, ProjectDesk::set_drawer_model)
}

pub fn main_photo(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    done(app, request, LARGEST_BODY, ProjectDesk::set_photo)
}

pub fn small(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    done(app, request, LARGEST_BODY, ProjectDesk::save_small_picture)
}

pub fn preview(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    done(app, request, LARGEST_PREVIEW, ProjectDesk::save_preview)
}

pub fn print(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    done(app, request, LARGEST_BODY, ProjectDesk::assign_print)
}

/// Makes a link that opens one file without signing in, for Bambu Studio.
pub fn link(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    let path = rules::loose::text(request.json(LARGEST_BODY)?.get("path"));
    let code = app.projects.new_link(&path)?;
    Ok(Reply::json(&json!({"url": format!("/get/{code}/{}", percent_encode(base(&path)))})))
}

/// Receives a file for a project: `?project=<project>&name=<name>`
pub fn upload(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    let received = Upload(app.config.data.join(format!(".upload-{}", new_id(8))));
    request.file(&mut File::create_new(&received.0)?, LARGEST_FILE)?;
    let (project, name) = (request.asked_for("project"), request.asked_for("name"));
    Ok(Reply::json(&app.projects.add_file(&received.0, &project, &name)?))
}

/// A file on its way in, which goes again whatever happens.
struct Upload(PathBuf);

impl Drop for Upload {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

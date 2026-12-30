//! Who gets what: the owner, a guest and a stranger, at home and at the public address.

mod support;

use printshop::access::Member;
use printshop::app::App;
use printshop::config::Config;
use printshop::routes::{self, Path, ROUTES, Route, Who, anyone, guests, route};
use printshop::secrets::fingerprint;
use printshop::shared::Shared;
use printshop::web::{Limits, Method, Reply};
use serde_json::json;
use std::io::{Read, Write};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use support::{TestFolder, body, connect, header, send, start, status};

const PUBLIC: &str = "shop.example.test";
const ORIGIN: &str = "Origin: https://shop.example.test";
const OWNER: &str = "Cookie: __Host-printshop=owner";
const GUEST: &str = "Cookie: __Host-printshop=guest";

/// An owner and a guest are signed in already.
fn let_in(folder: &TestFolder) {
    let until = printshop::clock::now().0 + 3600.0;
    let sessions = json!({
        fingerprint("owner"): {"until": until, "key": "k"},
        fingerprint("guest"): {"until": until, "guest": "g"},
    });
    let guests = json!([{"id": "g", "name": "Sam", "hash": "", "made": 1, "seen": null}]);
    folder.write("data/auth.json", json!({"keys": [], "sessions": sessions, "guests": guests}).to_string());
}

fn server(folder: &TestFolder, routes: &'static [Route], settings: &[(&str, &str)]) -> SocketAddr {
    folder.write("app/dist/index.html", "<!doctype html>\n<html lang=\"en\">BUILT</html>");
    folder.write("app/dist/version.json", "{}");
    folder.write("app/dist/assets/index-abc.js", "ok");
    folder.write("app/dist/assets/notes.txt", "private");
    folder.write("app/static/login.html", "SIGN IN <!-- demo -->");
    folder.write("app/static/https.html", "HOW TO");
    folder.write("app/static/icon-180.png", "PNG");
    let_in(folder);
    let path = |name: &str| folder.path().join(name).to_str().unwrap().to_owned();
    let config = Config::read(|name| match name {
        "APP_DIR" => Some(path("app")),
        "DATA_DIR" => Some(path("data")),
        _ => settings.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_owned()),
    });
    let config = config.unwrap();
    let shared = Shared::open(&config.data, |_| {}).unwrap();
    let app = App::new(config, Arc::new(shared));
    start(Limits::default(), Arc::new(move |request| routes::answer_from(routes, &app, request)))
}

fn ask(to: SocketAddr, line: &str, host: &str, headers: &[&str]) -> String {
    let headers: String = headers.iter().map(|header| format!("{header}\r\n")).collect();
    send(to, format!("{line} HTTP/1.1\r\nHost: {host}\r\n{headers}\r\n"))
}

#[test]
fn every_route_says_who_may_ask() {
    let folder = TestFolder::new();
    let server = server(&folder, ROUTES, &[("PUBLIC_HOST", PUBLIC)]);
    for route in ROUTES {
        let_in(&folder); // one of them signs out
        let path = match route.path {
            Path::Exact(path) => path.to_owned(),
            Path::Under(start) => format!("{start}x"),
            Path::Page => "/".to_owned(),
        };
        if matches!(path.as_str(), "/https" | "/printshop-local.crt") {
            continue; // not with a public address
        }
        let line = format!("{} {path}", if route.method == Method::Post { "POST" } else { "GET" });
        let status = |cookie| status(&ask(server, &line, PUBLIC, &[ORIGIN, "X-Printshop: 1", cookie]));
        let (owner, guest, stranger) = (status(OWNER), status(GUEST), status("Cookie: x"));
        let may = |status| status != 401 && status != 403;
        let expected = match route.who() {
            Who::Owner => (true, 403, 401),
            Who::Guests => (true, guest, 401),
            Who::Anyone => (true, guest, stranger),
        };
        assert_eq!((may(owner), guest, stranger), expected, "{line}");
        assert!(may(guest) || route.who() == Who::Owner, "{line}");
        assert!(may(stranger) || route.who() != Who::Anyone, "{line}");
    }
}

#[test]
fn a_new_route_is_the_owners_and_guests_can_be_told_apart() {
    static MADE_UP: &[Route] = &[
        route(Method::Get, Path::Exact("/new"), |_, _, _| Ok(Reply::json(&json!("private")))),
        guests(Method::Get, Path::Exact("/less"), |_, _, member| {
            Ok(Reply::json(&json!(if matches!(member, Member::Owner(_)) { "all" } else { "less" })))
        }),
        anyone(Method::Get, Path::Exact("/open"), |_, _| Ok(Reply::json(&json!("open")))),
    ];
    let folder = TestFolder::new();
    let server = server(&folder, MADE_UP, &[("PUBLIC_HOST", PUBLIC)]);
    let get = |path: &str, cookie: &str| ask(server, &format!("GET {path}"), PUBLIC, &[cookie]);
    assert_eq!(body(&get("/new", OWNER)), "\"private\"");
    assert_eq!((status(&get("/new", GUEST)), status(&get("/new", "Cookie: x"))), (403, 401));
    assert_eq!((body(&get("/less", OWNER)), body(&get("/less", GUEST))), ("\"all\"", "\"less\""));
    assert_eq!(body(&get("/open", "Cookie: x")), "\"open\"");
    assert_eq!((status(&get("/gone", GUEST)), status(&get("/gone", "Cookie: x"))), (404, 401));
}

#[test]
fn other_websites_cannot_get_in() {
    let folder = TestFolder::new();
    let server = server(&folder, ROUTES, &[("PUBLIC_HOST", PUBLIC)]);
    let post = |host: &str, headers: &[&str]| status(&ask(server, "POST /api/settings", host, headers));
    assert_eq!(status(&ask(server, "GET /", "evil.example", &[])), 403);
    assert_eq!(status(&ask(server, "GET /api/ping", "evil.example", &[])), 200);
    assert_eq!(post("localhost", &["X-Printshop: 1"]), 200);
    assert_eq!(post("localhost", &[]), 403);
    assert_eq!(post("evil.example", &["X-Printshop: 1"]), 403);
    assert_eq!(post(PUBLIC, &["X-Printshop: 1", OWNER]), 403);
    assert_eq!(post(PUBLIC, &["X-Printshop: 1", OWNER, "Origin: https://evil.example"]), 403);
    assert_eq!(post(PUBLIC, &["X-Printshop: 1", OWNER, ORIGIN]), 200);
    // Caddy's mark counts, whatever name was asked for
    assert_eq!(post("localhost", &["X-Printshop: 1", "X-Printshop-Public: 1", ORIGIN]), 401);
    assert_eq!(post("localhost", &["X-Printshop: 1", "X-Printshop-Public;"]), 400);
}

/// They could otherwise take every connection there is, and the owner couldn't get in, not even at home.
#[test]
fn strangers_leave_room_for_everyone_else() {
    let folder = TestFolder::new();
    let server = server(&folder, ROUTES, &[("PUBLIC_HOST", PUBLIC)]);
    let slow = format!(
        "POST /api/auth/start HTTP/1.1\r\nHost: {PUBLIC}\r\nX-Printshop: 1\r\n{ORIGIN}\r\nContent-Length: 9\r\n\r\n"
    );
    let open = || {
        let mut stream = connect(server);
        stream.write_all(slow.as_bytes()).unwrap();
        stream
    };
    let get = |host: &str, cookie: &str| status(&ask(server, "GET /api/state", host, &[cookie]));
    let mut held: Vec<_> = (0..Limits::default().connections / 2).map(|_| open()).collect();
    let is_full = (0..100).any(|_| {
        std::thread::sleep(Duration::from_millis(20));
        get(PUBLIC, "Cookie: x") == 503
    });
    assert!(is_full);
    // Those who are refused don't keep a connection either, even if they stay
    for _ in 0..Limits::default().connections {
        let mut refused = open();
        let mut answer = String::new();
        refused.read_to_string(&mut answer).unwrap();
        assert_eq!(status(&answer), 503);
        held.push(refused);
    }
    assert_eq!((get("localhost", "Cookie: x"), get(PUBLIC, OWNER), get(PUBLIC, GUEST)), (200, 200, 200));
    assert_eq!(get(PUBLIC, "Cookie: x"), 503);
    drop(held);
    let is_over = (0..100).any(|_| {
        std::thread::sleep(Duration::from_millis(50));
        get(PUBLIC, "Cookie: x") == 401
    });
    assert!(is_over, "they make room again");
}

#[test]
fn the_old_address_leads_to_the_public_one() {
    let folder = TestFolder::new();
    let server = server(&folder, ROUTES, &[("PUBLIC_HOST", PUBLIC)]);
    let answer = ask(server, "GET /projects/x?y=1", "printshop.local", &[]);
    assert_eq!((status(&answer), header(&answer, "Location")), (302, Some("https://shop.example.test/projects/x?y=1")));
    let away = ask(server, "GET /\\evil.example", "printshop.local", &[]);
    assert_eq!(header(&away, "Location"), Some("https://shop.example.test/evil.example"));
    let answer = ask(server, "GET /api/state", "printshop.local", &[]);
    assert_eq!((status(&answer), body(&answer)), (401, r#"{"error":"printshop is now at https://shop.example.test"}"#));
    assert_eq!(status(&ask(server, "POST /api/low", "printshop.local", &["X-Printshop: 1"])), 401);
}

#[test]
fn the_page_and_what_belongs_to_it() {
    let folder = TestFolder::new();
    let server = server(&folder, ROUTES, &[("PUBLIC_HOST", PUBLIC), ("DEMO_URL", "https://demo.example.test/?a&\"")]);
    let page = ask(server, "GET /projects/eggs?x=1", "localhost", &[]);
    assert!(body(&page).contains("BUILT") && !page.contains("data-guest"));
    assert_eq!(header(&page, "Cache-Control"), Some("no-store"));
    assert!(ask(server, "GET /", PUBLIC, &[GUEST]).contains("<html lang=\"en\" data-guest>BUILT"));
    let sign_in = ask(server, "GET /", PUBLIC, &[]);
    assert!(
        sign_in.contains("SIGN IN <p class=\"demo\">") && sign_in.contains("https://demo.example.test/?a&amp;&quot;")
    );
    let asset = ask(server, "GET /assets/index-abc.js", "localhost", &[]);
    assert_eq!((body(&asset), header(&asset, "Content-Type")), ("ok", Some("text/javascript; charset=utf-8")));
    assert!(header(&asset, "Cache-Control").unwrap().contains("immutable"));
    let icon = ask(server, "GET /apple-touch-icon.png", PUBLIC, &[]);
    assert_eq!((body(&icon), header(&icon, "Content-Type")), ("PNG", Some("image/png")));
    for path in [
        "/assets/notes.txt",
        "/assets/missing.js",
        "/assets/",
        "/assets/../index.html",
        "/assets/..%2findex.html",
        "/assets//etc/hosts",
        "/assets/.js",
        "/version.json",
        "/assets/../version.json",
        "/unknown",
        "/equipment/x",
        "/https",
        "/printshop-local.crt",
        "/api/unknown",
    ] {
        assert_eq!(status(&ask(server, &format!("GET {path}"), "localhost", &[])), 404, "{path}");
    }
    let without_demo = self::server(&folder, ROUTES, &[("PUBLIC_HOST", PUBLIC)]);
    let sign_in = ask(without_demo, "GET /projects/floppy-eggs", PUBLIC, &[]);
    assert!(sign_in.contains("SIGN IN") && !sign_in.contains("demo") && !sign_in.contains("BUILT"));
    std::fs::remove_file(folder.path().join("app/dist/index.html")).unwrap();
    assert!(ask(server, "GET /", "localhost", &[]).contains("npm run build"));
}

#[test]
fn https_at_home() {
    let folder = TestFolder::new();
    let server = server(&folder, ROUTES, &[("LOCAL_HTTPS", "1")]);
    assert_eq!(body(&ask(server, "GET /https", "printshop.local", &[])), "HOW TO");
    assert_eq!(status(&ask(server, "GET /printshop-local.crt", "printshop.local", &[])), 503);
    folder.write("data/printshop-local.crt", "certificate");
    let certificate = ask(server, "GET /printshop-local.crt", "printshop.local", &[]);
    assert_eq!(
        (body(&certificate), header(&certificate, "Content-Type")),
        ("certificate", Some("application/x-x509-ca-cert"))
    );
}

#[test]
fn a_file_or_a_part_of_it() {
    static FILES: &[Route] = &[guests(Method::Get, Path::Under("/file/"), |app, request, _| {
        let name = request.path().trim_start_matches("/file/").to_owned();
        Reply::file(&app.config.data.join(&name), &name, "no-cache", request)
    })];
    let folder = TestFolder::new();
    let server = server(&folder, FILES, &[]);
    let hundred: Vec<u8> = (0..100).map(|number| b'0' + number % 10).collect();
    folder.write("data/a.mp4", &hundred);
    folder.write("data/b.html", "<script>");
    folder.write("data/empty.stl", "");
    let get = |line: &str, headers: &[&str]| ask(server, line, "localhost", headers);
    let part = get("GET /file/a.mp4", &["Range: bytes=10-14"]);
    assert_eq!((status(&part), body(&part)), (206, "01234"));
    assert_eq!((header(&part, "Content-Range"), header(&part, "Content-Length")), (Some("bytes 10-14/100"), Some("5")));
    let whole = get("GET /file/a.mp4", &["Range: bytes=10-14", "If-Range: x"]);
    assert_eq!((status(&whole), body(&whole).len(), header(&whole, "Content-Type")), (200, 100, Some("video/mp4")));
    let outside = get("GET /file/a.mp4", &["Range: bytes=100-"]);
    assert_eq!((status(&outside), header(&outside, "Content-Range")), (416, Some("bytes */100")));
    let head = get("HEAD /file/a.mp4", &[]);
    assert_eq!((status(&head), body(&head), header(&head, "Content-Length")), (200, "", Some("100")));
    let downloaded = get("GET /file/b.html", &[]);
    assert_eq!(header(&downloaded, "Content-Disposition"), Some("attachment; filename*=UTF-8''b.html"));
    assert_eq!(header(&downloaded, "Content-Type"), Some("application/octet-stream"));
    assert!(header(&downloaded, "Content-Security-Policy").unwrap().starts_with("default-src 'none'"));
    assert_eq!((status(&get("GET /file/empty.stl", &[])), status(&get("GET /file/none", &[]))), (200, 404));
}

#[test]
fn parts_of_files_as_todays_server_reads_them() {
    let all: serde_json::Value = serde_json::from_str(include_str!("../../rules/tests/recorded/helpers.json")).unwrap();
    for case in all["ranges"].as_array().unwrap() {
        let range = printshop::web::byte_range(case[0].as_str(), case[1].as_u64().unwrap());
        let range = range.map_or(json!("outside"), |part| json!(part));
        assert_eq!(range, case[2], "{case}");
    }
}

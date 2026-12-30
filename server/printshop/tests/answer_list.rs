//! The list of what the server answers, which people read, is the same as the one it goes by.

use printshop::routes::{Path, ROUTES, Who};
use printshop::web::Method;
use std::collections::BTreeSet;

const LIST: &str = include_str!("../../../specs/016-rust-server/contracts/http-routes.md");
/// How the list calls the addresses that get the page.
const PAGE: &str = "/ and the page's own";

/// What a route is, as in "GET /file/…, guests".
fn describe(method: &str, path: &str, who: &str) -> String {
    format!("{method} {path}, {who}")
}

fn as_listed() -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for (title, method) in [("Looking", "GET"), ("Changing", "POST")] {
        let section = LIST.split("\n## ").find(|section| section.starts_with(title)).expect("a section for each");
        for row in section.lines().filter(|line| line.starts_with("| ") && line.contains('`')) {
            let cells: Vec<&str> = row.split('|').map(str::trim).collect();
            let who = cells[2].split(',').next().unwrap();
            let mut folder = "";
            // Every second piece is between backticks
            for name in cells[1].split('`').skip(1).step_by(2) {
                // One without a slash is in the same folder as the one before it
                let path = if name.starts_with('/') { name.to_owned() } else { format!("{folder}/{name}") };
                if name.starts_with('/') {
                    folder = &name[..name.rfind('/').unwrap()];
                }
                let path = match path.split_once('<') {
                    Some((start, _)) => format!("{start}…"),
                    None if path == "/" => PAGE.to_owned(),
                    None => path,
                };
                assert!(found.insert(describe(method, &path, who)), "{path} is listed twice");
            }
        }
    }
    found
}

fn as_answered() -> BTreeSet<String> {
    let describe = |route: &printshop::routes::Route| {
        let method = if route.method == Method::Post { "POST" } else { "GET" };
        let path = match route.path {
            Path::Exact(path) => path.to_owned(),
            Path::Under(start) => format!("{start}…"),
            Path::Page => PAGE.to_owned(),
        };
        let who = match route.who() {
            Who::Owner => "owner",
            Who::Guests => "guests",
            Who::Anyone => "anyone",
        };
        describe(method, &path, who)
    };
    ROUTES.iter().map(describe).collect()
}

#[test]
fn the_list_is_what_the_server_goes_by() {
    let (listed, answered) = (as_listed(), as_answered());
    assert_eq!(listed.difference(&answered).collect::<Vec<_>>(), [""; 0], "only in http-routes.md");
    assert_eq!(answered.difference(&listed).collect::<Vec<_>>(), [""; 0], "only in routes.rs");
    assert!(listed.len() > 70, "{}", listed.len());
}

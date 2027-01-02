//! Requests that no browser sends. None is answered as if it were fine, and the server goes on.

mod support;

use printshop::web::{Limits, Refuse, Reply, Request};
use serde_json::{Value, json};
use std::io::Write;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use support::{body, connect, header, rest, send, start, status};

/// Says what it got, so a test sees whether it was understood.
fn echo(request: &mut Request) -> Result<Reply, Refuse> {
    if request.path() == "/panic" {
        panic!("on purpose");
    }
    if request.path() == "/file" {
        let mut file = Vec::new();
        request.file(&mut file, 5 << 20)?;
        return Ok(Reply::json(&json!({"length": file.len()})));
    }
    let received = Value::Object(request.json(1000)?);
    Ok(Reply::json(&json!({"target": request.target, "host": request.host(), "body": received})))
}

fn server() -> SocketAddr {
    let limits = Limits {
        arriving: Duration::from_millis(600),
        silence: Duration::from_millis(300),
        head: 8 * 1024,
        connections: 8,
        home_only: false,
    };
    start(limits, Arc::new(echo))
}

fn is_well(server: SocketAddr) {
    assert_eq!(status(&send(server, "GET / HTTP/1.1\r\nHost: a\r\n\r\n")), 200);
}

#[test]
fn a_request_thats_fine() {
    let server = server();
    let answer = send(server, "POST /x?y=%20 HTTP/1.1\r\nhOST: Shop.Example:80\r\nContent-Length: 8\r\n\r\n{\"a\": 1}");
    assert_eq!(status(&answer), 200);
    let expected = json!({"target": "/x?y=%20", "host": "shop.example", "body": {"a": 1}});
    assert_eq!(serde_json::from_str::<Value>(body(&answer)).unwrap(), expected);
    assert_eq!(header(&answer, "Connection"), Some("close"));
    assert_eq!(header(&answer, "Content-Length"), Some(body(&answer).len().to_string().as_str()));
    let head = send(server, "HEAD / HTTP/1.0\r\n\r\n");
    assert_eq!((status(&head), body(&head)), (200, ""));
    assert_ne!(header(&head, "Content-Length"), Some("0"));
}

#[test]
fn what_could_mean_two_things_is_refused() {
    let server = server();
    for (expected, headers) in [
        (400, "Content-Length: 2\r\nContent-Length: 2"),
        (400, "Content-Length: 2\r\nContent-Length: 30"),
        (400, "Content-Length: 2, 2"),
        (400, "Content-Length: +2"),
        (400, "Content-Length: -2"),
        (400, "Content-Length: 0x2"),
        (400, "Content-Length: two"),
        (400, "Content-Length:"),
        (400, "Content-Length: 99999999999999999999"),
        (411, "Transfer-Encoding: chunked"),
        (411, "Transfer-Encoding: chunked\r\nContent-Length: 2"),
        (411, "transfer-encoding: identity\r\nContent-Length: 2"),
        (400, "Host: b"),
        (400, "Content-Length : 2"),
        (400, "X: 1\r\n folded: 2"),
        (400, "X\0: 1"),
        (400, "no colon"),
    ] {
        let answer = send(server, format!("POST / HTTP/1.1\r\nHost: a\r\n{headers}\r\n\r\n{{}}"));
        assert_eq!(status(&answer), expected, "{headers:?}");
        assert!(!body(&answer).contains("target"), "{headers:?}");
    }
    is_well(server);
}

#[test]
fn what_isnt_a_request_is_refused() {
    let server = server();
    for raw in [
        "\x16\x03\x01\x02\0\x01",
        "GET /\r\n\r\n",
        "GET / HTTP/3.0\r\n\r\n",
        "GET  / HTTP/1.1\r\n\r\n",
        "GET /a b HTTP/1.1\r\n\r\n",
    ] {
        assert_eq!(status(&send(server, raw)), 400, "{raw:?}");
    }
    for method in ["PUT", "DELETE", "OPTIONS", "CONNECT", "get"] {
        assert_eq!(status(&send(server, format!("{method} / HTTP/1.1\r\nHost: a\r\n\r\n"))), 501, "{method}");
    }
    is_well(server);
}

#[test]
fn only_one_request_in_a_connection() {
    let answer = send(server(), "GET /one HTTP/1.1\r\nHost: a\r\n\r\nGET /two HTTP/1.1\r\nHost: a\r\n\r\n");
    assert_eq!(answer.matches("HTTP/1.1 ").count(), 1);
    assert!(answer.contains("/one") && !answer.contains("/two"));
    let answer = send(server(), "POST / HTTP/1.1\r\nHost: a\r\nContent-Length: 2\r\n\r\n{}GET /two HTTP/1.1\r\n\r\n");
    assert_eq!((status(&answer), answer.contains("/two")), (200, false));
}

#[test]
fn an_address_cant_lead_to_another_website() {
    let answer = send(server(), "GET //evil.example/x HTTP/1.1\r\nHost: a\r\n\r\n");
    assert!(body(&answer).contains("\"/evil.example/x\""));
}

#[test]
fn headers_without_end() {
    let server = server();
    let many = "X: 1\r\n".repeat(101);
    assert_eq!(status(&send(server, format!("GET / HTTP/1.1\r\n{many}\r\n"))), 431);
    let long = "x".repeat(9000);
    assert_eq!(status(&send(server, format!("GET / HTTP/1.1\r\nX: {long}\r\n\r\n"))), 431);
    assert_eq!(status(&send(server, format!("GET /{long}"))), 431);
    let endless = "x".repeat(4 << 20);
    assert_eq!(status(&send(server, format!("GET /{endless}"))), 431);
    is_well(server);
}

#[test]
fn a_body_thats_too_long_or_stops() {
    let server = server();
    let post = |path: &str, length: usize, body: &str| {
        send(server, format!("POST {path} HTTP/1.1\r\nHost: a\r\nContent-Length: {length}\r\n\r\n{body}"))
    };
    assert_eq!(status(&post("/", 1001, "")), 413);
    assert_eq!(
        status(&post("/", 1_000_000, &" ".repeat(1_000_000))),
        413,
        "the answer arrives though it wasn't all read"
    );
    for (length, sent) in [(10, "{}"), (2, "{"), (2, "[]"), (4, "null"), (4, "{} x"), (3, "\u{ff}\u{ff}")] {
        assert_eq!(status(&post("/", length, sent)), 400, "{sent}");
    }
    assert_eq!(status(&post("/", 0, "")), 200);
    assert!(post("/file", 0, "").contains("That file is empty"));
    assert!(post("/file", 10, "short").contains("The upload was cut off"));
    assert!(post("/file", 6 << 20, "").contains("That file is too big. The limit is 5 MB."));
    assert!(post("/file", 3 << 20, &"x".repeat(3 << 20)).contains("{\"length\":3145728}"));
    is_well(server);
}

#[test]
fn silence_and_dawdling() {
    let server = server();
    let silent = connect(server);
    assert_eq!(rest(&silent), "");
    let mut stops = connect(server);
    stops.write_all(b"POST / HTTP/1.1\r\nHost: a\r\nContent-Length: 5\r\n\r\n{").unwrap();
    assert_eq!(status(&rest(&stops)), 400);
    // A letter now and then is never silent for long, but it has to be done some time
    let mut slow = connect(server);
    let begun = Instant::now();
    let _ = slow.write_all(b"GET / HTTP/1.1\r\nX: ");
    while begun.elapsed() < Duration::from_secs(5) && slow.write_all(b"x").is_ok() {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(begun.elapsed() < Duration::from_secs(2));
    is_well(server);
}

#[test]
fn too_many_at_once() {
    let limits = Limits { silence: Duration::from_millis(1500), connections: 3, ..Limits::default() };
    let server = start(limits, Arc::new(echo));
    let waiting: Vec<_> = (0..3).map(|_| connect(server)).collect();
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(status(&rest(&connect(server))), 503);
    drop(waiting);
    std::thread::sleep(Duration::from_millis(100));
    is_well(server);
}

#[test]
fn a_mistake_in_an_answer_only_spoils_that_one() {
    let server = server();
    for _ in 0..20 {
        assert_eq!(status(&send(server, "GET /panic HTTP/1.1\r\nHost: a\r\n\r\n")), 500);
    }
    is_well(server);
}

#[test]
fn only_home_addresses_count_as_home() {
    let home =
        ["127.0.0.1", "10.0.0.2", "172.16.5.4", "172.31.255.1", "192.168.1.20", "::1", "fd00::1", "::ffff:192.168.1.2"];
    let away =
        ["8.8.8.8", "172.32.0.1", "100.64.0.1", "169.254.1.1", "0.0.0.0", "2001:4860::1", "fe80::1", "::ffff:8.8.8.8"];
    for address in home {
        assert!(printshop::web::is_home(address.parse().unwrap()), "{address}");
    }
    for address in away {
        assert!(!printshop::web::is_home(address.parse().unwrap()), "{address}");
    }
}

//! printshop: a filament and print library for a Bambu Lab printer.
//!
//!   printshop serve      serves the page
//!   printshop passkey    makes a link for adding a passkey (passkey.sh)
//!   printshop ping       says whether the server on this computer answers
//!   printshop projects   counts the projects it can see (setup.sh)
//!
//! It reads from the printer, over the home network, and from the Bambu account, and never writes to either.

use printshop::app::App;
use printshop::bambu;
use printshop::clock::log;
use printshop::config::Config;
use printshop::follow;
use printshop::projects;
use printshop::routes;
use printshop::shared::Shared;
use printshop::sign_in;
use printshop::web::{self, Limits};
use rules::shop::Next;
use std::fs::{File, TryLockError};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::os::unix::process::parent_id;
use std::path::Path;
use std::process::ExitCode;
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

fn main() -> ExitCode {
    let command = std::env::args().nth(1).unwrap_or_else(|| "serve".to_owned());
    let done = Config::from_environment().and_then(|config| match command.as_str() {
        "serve" => serve(config),
        "ping" => ping(&config),
        "passkey" => sign_in::run_command(&config, std::env::args().nth(2).as_deref() == Some("reset")),
        "projects" => projects::run_command(&config),
        _ => Err("Usage: printshop serve | passkey [reset] | ping | projects".to_owned()),
    });
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// In the Mac app nothing else keeps a second server from the same library, such as one whose agent was killed. So a
/// server takes a lock on it, which goes with the program, and ends when what started it has ended.
fn be_the_only_one(data: &Path) -> Result<File, String> {
    let lock = File::create(data.join(".lock")).map_err(|error| format!("the library: {error}"))?;
    for wait in [true, true, true, false] {
        match lock.try_lock() {
            Err(TryLockError::WouldBlock) if wait => thread::sleep(Duration::from_secs(1)),
            Err(TryLockError::WouldBlock) => return Err("Another printshop is using this library".to_owned()),
            Err(TryLockError::Error(error)) => return Err(format!("the library: {error}")),
            Ok(()) => break,
        }
    }
    let parent = parent_id();
    thread::spawn(move || {
        while parent_id() == parent {
            thread::sleep(Duration::from_secs(1));
        }
        log("what started printshop has ended, so it ends too");
        std::process::exit(0);
    });
    Ok(lock)
}

fn serve(config: Config) -> Result<(), String> {
    let _lock = if config.mac_app { Some(be_the_only_one(&config.data)?) } else { None };
    let ((tell, next), (look, looks), (ask, asked)) = (mpsc::channel(), mpsc::channel(), mpsc::channel());
    let pass_on = move |what| match what {
        Next::ReadFolder => drop(look.send(())),
        Next::AskBambu => drop(ask.send(())),
        what => drop(tell.send(what)),
    };
    let shared = Shared::open(&config.data, pass_on).map_err(|error| error.to_string())?;
    let shared = Arc::new(shared);
    follow::start(shared.clone(), config.printer_port, next);
    let port = config.port;
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).map_err(|error| format!("port {port}: {error}"))?;
    log(format!("printshop on :{port}"));
    let limits = Limits { home_only: config.home_only, ..Limits::default() };
    let app = App::new(config, shared);
    app.projects.clone().watch(looks);
    bambu::start(&app, asked);
    app.updates.clone().watch();
    web::serve(&listener, limits, Arc::new(move |request| routes::answer(&app, request)))
}

/// Docker asks this every minute.
fn ping(config: &Config) -> Result<(), String> {
    let patience = Duration::from_secs(4);
    let ask = || {
        let mut stream = TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, config.port)), patience)?;
        stream.set_read_timeout(Some(patience))?;
        stream.write_all(b"GET /api/ping HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
        let mut answer = Vec::new();
        stream.take(1024).read_to_end(&mut answer)?;
        Ok::<_, std::io::Error>(answer.starts_with(b"HTTP/1.1 200 "))
    };
    match ask() {
        Ok(true) => Ok(()),
        Ok(false) => Err("The server answered, but not with what it should".to_owned()),
        Err(error) => Err(format!("The server doesn't answer: {error}")),
    }
}

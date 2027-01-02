//! What the server does differently in the Mac app, tried with the program itself.

mod support;

use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};
use support::TestFolder;

fn serve(data: &Path, port: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_printshop"));
    command.arg("serve").env("DATA_DIR", data).env("PORT", port).env("MAC_APP", "1").env("UPDATES_DIR", data);
    command.env("RELEASES_API", "http://127.0.0.1:1").stdout(Stdio::null()).stderr(Stdio::null());
    command
}

fn ends_within(child: &mut Child, patience: Duration) -> bool {
    let end = Instant::now() + patience;
    while Instant::now() < end {
        if child.try_wait().unwrap().is_some() {
            return true;
        }
        sleep(Duration::from_millis(50));
    }
    false
}

#[test]
fn a_second_server_on_the_same_library_gives_up() {
    let folder = TestFolder::new();
    let mut first = serve(folder.path(), "0").spawn().unwrap();
    sleep(Duration::from_millis(700));
    let mut second = serve(folder.path(), "0").spawn().unwrap();
    assert!(ends_within(&mut second, Duration::from_secs(10)), "the second one runs");
    assert!(first.try_wait().unwrap().is_none(), "the first one stopped");
    first.kill().unwrap();
    first.wait().unwrap();
    let mut third = serve(folder.path(), "0").spawn().unwrap();
    assert!(!ends_within(&mut third, Duration::from_secs(5)), "the lock stayed");
    third.kill().unwrap();
    third.wait().unwrap();
}

#[test]
fn it_ends_with_what_started_it() {
    let folder = TestFolder::new();
    // A shell that starts it, says its number, and is gone a moment later
    let program = env!("CARGO_BIN_EXE_printshop");
    let mut shell = Command::new("/bin/sh");
    shell.args(["-c", "\"$0\" serve >/dev/null 2>&1 & echo $!; sleep 1", program]);
    shell.env("DATA_DIR", folder.path()).env("PORT", "0").env("MAC_APP", "1").env("UPDATES_DIR", folder.path());
    let said = shell.env("RELEASES_API", "http://127.0.0.1:1").output().unwrap().stdout;
    let number = String::from_utf8(said).unwrap().trim().to_owned();
    // A shell has its own `kill`, which not every system has as a program
    let is_there =
        || Command::new("/bin/sh").args(["-c", "kill -0 $0 2>/dev/null", &number]).status().unwrap().success();
    let end = Instant::now() + Duration::from_secs(5);
    while is_there() && Instant::now() < end {
        sleep(Duration::from_millis(100));
    }
    assert!(!is_there(), "it went on by itself");
}

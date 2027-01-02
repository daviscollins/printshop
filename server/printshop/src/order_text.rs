//! Gets the text out of an order that's a picture or a PDF, with Tesseract and pdftotext. Both only run in the
//! container. The rest needs no other program, and is read in `rules/orders.rs`.

use rules::orders::{self, Order, email, is_picture};
use std::io::{ErrorKind, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

const PATIENCE: Duration = Duration::from_secs(60);
/// No order has this much text, but a small PDF can be made to.
const LARGEST_TEXT: u64 = 20 << 20;
const TOO_LONG: &str = "That took too long to read. Try a smaller file.";
const ONLY_A_PICTURE: &str = "That PDF is a picture with no text in it. A screenshot of it will work.";

/// The programs that read: a picture as rows and as scattered text, and a PDF. The container has Tesseract and
/// pdftotext. The Mac app brings `printshop-read`, which asks macOS.
#[cfg(not(target_os = "macos"))]
const ROWS: [&str; 2] = ["tesseract", "stdin stdout --psm 6"];
#[cfg(not(target_os = "macos"))]
const SCATTERED: [&str; 2] = ["tesseract", "stdin stdout --psm 11"];
#[cfg(not(target_os = "macos"))]
const PDF: [&str; 4] = ["pdftotext", "-layout", "-", "-"];
#[cfg(target_os = "macos")]
const ROWS: [&str; 2] = ["printshop-read", "rows"];
#[cfg(target_os = "macos")]
const SCATTERED: [&str; 2] = ["printshop-read", "scattered"];
#[cfg(target_os = "macos")]
const PDF: [&str; 2] = ["printshop-read", "pdf"];

/// Held while an order is read, since that takes a lot of memory.
static READING: Mutex<()> = Mutex::new(());

/// What's in an order: a screenshot, email, PDF, web page or plain text.
pub fn read(raw: Vec<u8>) -> Result<Order, String> {
    let _reading = READING.lock().unwrap_or_else(PoisonError::into_inner);
    if is_picture(&raw) {
        // As a block of rows, and as scattered text. Each catches things the other misses
        let read = |[program, options]: [&str; 2]| {
            let options: Vec<&str> = options.split(' ').collect();
            run(program, &options, raw.clone(), "image", PATIENCE)
        };
        let (rows, scattered) = (read(ROWS)?, read(SCATTERED)?);
        return Ok(orders::read_picture([&rows, &scattered]));
    }
    if email::is_email(&raw) {
        return orders::read_email(&raw);
    }
    if raw.starts_with(b"%PDF-") {
        let text = run(PDF[0], &PDF[1..], raw, "PDF", PATIENCE)?;
        return if text.trim().is_empty() { Err(ONLY_A_PICTURE.to_owned()) } else { Ok(orders::parse(&text)) };
    }
    orders::read_text(&raw)
}

/// What a program writes about a file that it's given. `what` is for telling the owner.
fn run(program: &str, options: &[&str], file: Vec<u8>, what: &str, patience: Duration) -> Result<String, String> {
    let unreadable = || format!("Couldn't read that {what}.");
    let started =
        Command::new(program).args(options).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
    let mut running = started.map_err(|error| match error.kind() {
        ErrorKind::NotFound if cfg!(target_os = "macos") => {
            format!("Reading {what} needs the printshop app to be installed again.")
        }
        ErrorKind::NotFound => {
            format!("Reading {what} needs the updated container. Run ~/printshop/setup.sh on the server.")
        }
        _ => unreadable(),
    })?;
    let (input, output) = (running.stdin.take(), running.stdout.take());
    // One that's had enough stops reading, which is no problem
    thread::spawn(move || input.map(|mut input| input.write_all(&file)));
    let (tell, told) = mpsc::channel();
    thread::spawn(move || {
        let mut written = Vec::new();
        let is_read = output.is_some_and(|output| output.take(LARGEST_TEXT + 1).read_to_end(&mut written).is_ok());
        tell.send((is_read && written.len() as u64 <= LARGEST_TEXT).then_some(written))
    });
    let written = told.recv_timeout(patience);
    if !matches!(written, Ok(Some(_))) {
        let _ = running.kill();
    }
    let ended = running.wait();
    match written {
        Err(RecvTimeoutError::Timeout) => Err(TOO_LONG.to_owned()),
        Ok(Some(written)) if ended.is_ok_and(|status| status.success()) => {
            Ok(String::from_utf8_lossy(&written).into_owned())
        }
        _ => Err(unreadable()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_briefly(program: &str, options: &[&str], file: &[u8]) -> Result<String, String> {
        run(program, options, file.to_vec(), "PDF", Duration::from_millis(500))
    }

    #[test]
    fn another_program() {
        // More than fits between two programs at once
        let long = vec![b'a'; 1 << 20];
        assert_eq!(run_briefly("cat", &[], &long).unwrap().len(), long.len());
        assert_eq!(run_briefly("head", &["-c", "2"], &long).unwrap(), "aa");
        assert_eq!(run_briefly("cat", &[], b"\xffx").unwrap(), "\u{fffd}x");
        assert_eq!(run_briefly("false", &[], b"").unwrap_err(), "Couldn't read that PDF.");
        assert_eq!(run_briefly("sleep", &["20"], b"").unwrap_err(), TOO_LONG);
        // One that writes far more than any order has
        assert_eq!(run_briefly("head", &["-c", "50000000", "/dev/zero"], b"").unwrap_err(), "Couldn't read that PDF.");
        assert!(run_briefly("no-such-program", &[], b"").unwrap_err().starts_with("Reading PDF needs the "));
    }
}

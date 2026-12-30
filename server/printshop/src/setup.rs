//! Setting up printers. The rules decide what's saved. This tries the connection in between.

use crate::access::Owner;
use crate::app::App;
use crate::connection::{Connection, Problem, report_in};
use crate::mqtt::Heard;
use crate::routes::LARGEST_BODY;
use crate::web::{Refuse, Reply, Request};
use rules::json::Object;
use rules::setup::{Address, Tried};
use rules::shop::{Event, File};
use serde_json::json;
use std::io::ErrorKind;
use std::sync::PoisonError;
use std::time::{Duration, Instant};

const FIRST_REPORT_WITHIN: Duration = Duration::from_secs(10);

pub fn view(app: &App, _: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    let printers = app.shared.read(|shop| shop.printers.view());
    let is_signed_in = app.config.data.join(File::Account.name()).exists();
    Ok(Reply::json(&json!({"printers": printers, "signed_in": is_signed_in})))
}

pub fn set_printer(app: &App, request: &mut Request, _: &Owner) -> Result<Reply, Refuse> {
    let body = request.json(LARGEST_BODY)?;
    // It may be pressed twice, or on two devices
    let _one_at_a_time = app.setting_up.lock().unwrap_or_else(PoisonError::into_inner);
    let to_try = app.shared.read(|shop| shop.to_try(&body)).map_err(|problem| Refuse::new(400, problem))?;
    let tried = to_try.map(|address| {
        try_printer(&address, app.config.printer_port).map_or_else(
            |problem| Tried::Failed(why_not(&problem, &address.ip)),
            |(pin, status)| Tried::Reached { pin, status },
        )
    });
    app.change(Event::PrinterSetUp { body, tried })
}

/// Waits for a status. Returns the fingerprint of the printer's certificate, and everything it knows if that came.
fn try_printer(address: &Address, port: u16) -> Result<(String, Option<Object>), Problem> {
    let mut connection = Connection::open((&address.ip, port), &address.serial, &address.code, &address.pin)?;
    connection.ask_for_status()?;
    let end = Instant::now() + FIRST_REPORT_WITHIN;
    let mut has_reported = false;
    while Instant::now() < end {
        let heard = match connection.hear()? {
            None if has_reported => break,
            None => return Err(Problem::Network(ErrorKind::TimedOut.into())),
            Some(heard) => heard,
        };
        let Heard::Message(message) = heard else { continue };
        let Some(report) = report_in(&message) else { continue };
        has_reported = true;
        // Everything, not just what changed
        if report.contains_key("gcode_state") && report.contains_key("ams") {
            return Ok((connection.fingerprint.clone(), Some(report)));
        }
    }
    if has_reported { Ok((connection.fingerprint.clone(), None)) } else { Err(Problem::NothingSaid) }
}

/// What to check after a try that didn't work.
fn why_not(problem: &Problem, ip: &str) -> String {
    match problem {
        Problem::Network(error) if matches!(error.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock) => {
            "No status arrived. Check the IP address and serial number, and that the printer is on.".to_owned()
        }
        problem => problem.said(ip),
    }
}

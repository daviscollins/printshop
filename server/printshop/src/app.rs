//! What every answer can use: the configuration and what's shared.

use crate::access::{self, Visitor};
use crate::clock::log;
use crate::config::Config;
use crate::shared::{NotChanged, Shared};
use crate::sign_in::Session;
use crate::web::{Refuse, Reply, Request, said};
use rules::shop::Event;
use serde_json::json;
use std::io::ErrorKind;

pub struct App {
    pub config: Config,
    pub shared: Shared,
    /// Whose session it is, going by the cookies that were sent.
    pub session: fn(&str) -> Option<Session>,
}

impl App {
    pub fn visitor(&self, request: &Request) -> Visitor {
        access::visitor(request, &self.config, self.session)
    }

    /// Lets something happen, and answers with what came of it.
    pub fn change(&self, event: Event) -> Result<Reply, Refuse> {
        let reply = self.shared.change(event).map_err(|error| match error {
            NotChanged::Refused(message) => Refuse::new(400, message),
            NotChanged::NotSaved(error) => {
                log(format!("write: {error}"));
                Refuse::new(400, not_saved(&error))
            }
        })?;
        Ok(Reply::json(&reply.unwrap_or_else(|| json!({"ok": true}))))
    }
}

fn not_saved(error: &std::io::Error) -> String {
    if matches!(error.kind(), ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem) {
        return "macOS didn't allow that change to the folder".to_owned();
    }
    format!("Couldn't make that change ({})", said(error))
}

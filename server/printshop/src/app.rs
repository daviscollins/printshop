//! What every answer can use: the configuration and what's shared.

use crate::access::{self, Visitor};
use crate::clock::{log, now};
use crate::config::Config;
use crate::projects::ProjectDesk;
use crate::shared::{NotChanged, Shared};
use crate::sign_in::{self, SignInDesk};
use crate::updates::UpdateDesk;
use crate::web::{Refuse, Reply, Request, said};
use rules::shop::Event;
use rules::sign_ins::Session;
use rules::time::Time;
use serde_json::json;
use std::io::ErrorKind;
use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};

pub struct App {
    pub config: Config,
    pub shared: Arc<Shared>,
    pub sign_in: SignInDesk,
    pub projects: Arc<ProjectDesk>,
    pub updates: Arc<UpdateDesk>,
    /// How many strangers are being answered.
    pub strangers: Arc<AtomicUsize>,
    /// Held while a printer is being set up.
    pub setting_up: Mutex<()>,
    /// When Bambu was last asked to email a code.
    pub code_sent: Mutex<Option<Time>>,
}

impl App {
    pub fn new(config: Config, shared: Arc<Shared>) -> Self {
        let sign_in = SignInDesk::new(config.public_host.as_deref().unwrap_or_default());
        let projects = Arc::new(ProjectDesk::new(&config, shared.clone()));
        let updates = Arc::new(UpdateDesk::new(&config, shared.clone()));
        let strangers = Arc::default();
        let (setting_up, code_sent) = (Mutex::new(()), Mutex::new(None));
        Self { config, shared, sign_in, projects, updates, strangers, setting_up, code_sent }
    }

    /// Whose session it is, going by the fingerprint of its cookie.
    fn whose(&self, session: &str) -> Option<Session> {
        self.shared.read(|shop| shop.sign_ins.whose(session, now()))
    }

    pub fn visitor(&self, request: &Request) -> Visitor {
        access::visitor(request, &self.config, |cookies| self.whose(&sign_in::session_in(cookies)))
    }

    /// Lets something happen, and answers with what came of it.
    pub fn change(&self, event: Event) -> Result<Reply, Refuse> {
        let reply = self.shared.change(event)?;
        Ok(Reply::json(&reply.unwrap_or_else(|| json!({"ok": true}))))
    }
}

impl From<NotChanged> for Refuse {
    fn from(error: NotChanged) -> Self {
        match error {
            NotChanged::Refused(message) => Refuse::new(400, message),
            NotChanged::NotSaved(error) => error.into(),
        }
    }
}

/// For something that was asked for and couldn't be written.
impl From<std::io::Error> for Refuse {
    fn from(error: std::io::Error) -> Self {
        log(format!("write: {error}"));
        Refuse::new(400, not_saved(&error))
    }
}

fn not_saved(error: &std::io::Error) -> String {
    if matches!(error.kind(), ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem) {
        return "macOS didn't allow that change to the folder".to_owned();
    }
    format!("Couldn't make that change ({})", said(error))
}

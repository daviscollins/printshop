//! What printshop decides, such as which of two weights to believe.
//!
//! Nothing here reads files, asks the network, looks at a clock or starts a thread. `clippy.toml` forbids it, and
//! `check.sh` also builds this for the browser. What's needed from outside is given to it, the time included.

pub mod account;
pub mod care;
pub mod catalog;
pub mod html;
pub mod ideas;
pub mod ids;
pub mod json;
pub mod loose;
pub mod models;
pub mod orders;
pub mod parts;
pub mod pattern;
pub mod printer;
pub mod printers;
pub mod prints;
pub mod projects;
pub mod record;
pub mod settings;
pub mod setup;
pub mod shop;
pub mod sign_ins;
pub mod spools;
pub mod time;
pub mod tools;
pub mod updates;
pub mod usage;
pub mod values;
pub mod view;

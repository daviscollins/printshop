//! What printshop decides, such as which of two weights to believe.
//!
//! Nothing here reads files, asks the network, looks at a clock or starts a thread. `clippy.toml` forbids it, and
//! `check.sh` also builds this for the browser. What's needed from outside is given to it, the time included.

pub mod ids;
pub mod json;
pub mod record;
pub mod settings;
pub mod shop;
pub mod time;
pub mod values;

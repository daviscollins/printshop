//! What things go by. Each kind of id is a type of its own, so one can't be given where another belongs.

use crate::record::Field;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

macro_rules! ids {
    ($($(#[$about:meta])* $name:ident)*) => {$(
        $(#[$about])*
        #[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize, Serialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            pub fn new(id: impl Into<String>) -> Self {
                Self(id.into())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl From<&str> for $name {
            fn from(id: &str) -> Self {
                Self::new(id)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
                to.write_str(&self.0)
            }
        }

        impl Field for $name {
            const KIND: &'static str = "text";

            fn read(value: &Value) -> Option<Self> {
                value.as_str().map(Self::new)
            }

            fn write(&self) -> Value {
                Value::String(self.0.clone())
            }
        }
    )*};
}

ids! {
    /// The first printer is always "first". Others have a random one.
    PrinterId
    SpoolId
    /// Anything that isn't filament: a plate, a hotend, an AMS unit, the printer itself.
    PartId
    /// Where a spool is on its printer, such as "0-3". Every printer has a 0-0.
    SlotId
}

impl PrinterId {
    pub fn first() -> Self {
        Self::new("first")
    }

    pub fn is_first(&self) -> bool {
        self.as_str() == "first"
    }
}

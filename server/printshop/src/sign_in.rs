//! Passkeys, sessions and guest links for the public address. T045 builds it.

/// Whose session a visitor has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Owner,
    Guest,
}

/// Whose session it is, going by the cookies that were sent. Until this is built, there are none.
pub fn session(_cookies: &str) -> Option<Session> {
    None
}

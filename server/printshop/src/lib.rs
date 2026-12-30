//! The program around the rules: files, the network, the clock and the web server. `main.rs` starts it.

pub mod access;
pub mod app;
pub mod certificate;
pub mod clock;
pub mod config;
pub mod connection;
pub mod der;
pub mod files;
pub mod follow;
pub mod mqtt;
pub mod page;
pub mod routes;
pub mod secrets;
pub mod setup;
pub mod shared;
pub mod sign_in;
pub mod web;

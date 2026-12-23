//! ldap backend.
//!
//! Serves a JSON API under /api and the Dioxus bundle on every other path.

pub mod admin;
pub mod api;
pub mod config;
pub mod directory;
pub mod ds389;
pub mod envfile;
pub mod gui;
pub mod idp;
pub mod parts;
pub mod service;
pub mod settings;
pub mod status;
pub mod status_log;
pub mod system;

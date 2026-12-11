//! ldap - the view.
//!
//! A launcher and nothing else. The router and layout live in app.rs, the
//! fetch helpers in api/: a page that wants data calls api/, a page that
//! wants to navigate names a Route. Neither reaches for reqwest directly.
mod api;
mod app;
mod components;
mod pages;
mod theme;

fn main() {
    dioxus::launch(app::App);
}

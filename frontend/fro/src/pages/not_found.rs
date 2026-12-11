use crate::app::Route;
use dioxus::prelude::*;
use dioxus_router::Link;

#[component]
pub fn PageNotFound(segments: Vec<String>) -> Element {
    let path = segments.join("/");
    rsx! {
        div { class: "flex min-h-screen flex-col items-center justify-center gap-4 bg-base-200 text-base-content",
            h1 { class: "text-2xl font-semibold", "Not found" }
            p { class: "opacity-70", "/{path}" }
            Link { class: "btn btn-primary", to: Route::Home {}, "Home" }
        }
    }
}

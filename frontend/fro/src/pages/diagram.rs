//! Building blocks for the Security page's flow diagrams (Authentication,
//! Authorisation): boxes with an orange heading, connectors with an
//! arrowhead, and small labels. All in svg user units.
use dioxus::prelude::*;

/// An arrowhead whose tip is at (x, y), pointing right, left, up or down.
pub(super) fn head(x: f64, y: f64, dir: char) -> String {
    let (a, b) = match dir {
        'r' => ((x - 9.0, y - 4.5), (x - 9.0, y + 4.5)),
        'l' => ((x + 9.0, y - 4.5), (x + 9.0, y + 4.5)),
        'u' => ((x - 4.5, y + 9.0), (x + 4.5, y + 9.0)),
        _ => ((x - 4.5, y - 9.0), (x + 4.5, y - 9.0)),
    };
    format!("{x},{y} {},{} {},{}", a.0, a.1, b.0, b.1)
}

/// A line split around the first linked phrase it contains.
fn split_link<'a>(
    line: &'a str,
    linked: &[&'static str],
) -> Option<(&'a str, &'static str, &'a str)> {
    linked
        .iter()
        .find_map(|p| line.split_once(p).map(|(a, b)| (a, *p, b)))
}

/// A box with an orange heading (blue when it is a link) and plain lines under it. Phrases in
/// `linked` are drawn as links (a Hotspot over them opens the modal);
/// `title_link` does the same for the heading.
#[component]
pub(super) fn Node(
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    title: &'static str,
    lines: Vec<&'static str>,
    #[props(default)] linked: Vec<&'static str>,
    #[props(default)] title_link: bool,
) -> Element {
    rsx! {
        rect {
            x: "{x}", y: "{y}", width: "{w}", height: "{h}", rx: "8",
            class: "fill-base-100 stroke-base-content/30",
            stroke_width: "1",
        }
        // A linked heading is blue, as every link is; a plain one orange.
        text { x: "{x + 10.0}", y: "{y + 22.0}", font_size: "13", font_weight: "600",
            class: if title_link { "text-primary" } else { "text-red-orange" }, fill: "currentColor",
            text_decoration: if title_link { "underline" } else { "none" },
            "{title}"
        }
        for (j , line) in lines.iter().enumerate() {
            text { key: "{j}", x: "{x + 10.0}", y: "{y + 42.0 + j as f64 * 17.0}", font_size: "12", class: "fill-base-content/80",
                match split_link(line, &linked) {
                    Some((before, phrase, after)) => rsx! {
                        tspan { "{before}" }
                        tspan { class: "fill-primary underline", "{phrase}" }
                        tspan { "{after}" }
                    },
                    None => rsx! { "{line}" },
                }
            }
        }
    }
}

/// A connector: a polyline through `points`, an arrowhead at its end.
#[component]
pub(super) fn Wire(points: Vec<(f64, f64)>, dir: char) -> Element {
    let path = points
        .iter()
        .map(|(x, y)| format!("{x},{y}"))
        .collect::<Vec<_>>()
        .join(" ");
    let (tx, ty) = *points.last().unwrap_or(&(0.0, 0.0));
    rsx! {
        polyline { points: "{path}", fill: "none", class: "stroke-base-content/60", stroke_width: "1.5" }
        polygon { points: head(tx, ty, dir), class: "fill-base-content/60" }
    }
}

/// A small label beside a connector; a phrase in `linked` drawn as a link.
#[component]
pub(super) fn Label(
    x: f64,
    y: f64,
    text: &'static str,
    #[props(default)] middle: bool,
    #[props(default)] linked: Vec<&'static str>,
) -> Element {
    rsx! {
        text {
            x: "{x}", y: "{y}", font_size: "11.5",
            text_anchor: if middle { "middle" } else { "start" },
            class: "fill-base-content/70",
            match split_link(text, &linked) {
                Some((before, phrase, after)) => rsx! {
                    tspan { "{before}" }
                    tspan { class: "fill-primary underline", "{phrase}" }
                    tspan { "{after}" }
                },
                None => rsx! { "{text}" },
            }
        }
    }
}

/// A clickable area over part of a drawing, placed in svg units and turned
/// into percentages of the drawing (vw x vh), so it stays over its text as
/// the svg scales. Its parent must be `relative` and exactly the svg's size.
/// The child is usually a Term or InfoButton with a `trigger`.
#[component]
pub(super) fn Hotspot(
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    vw: f64,
    vh: f64,
    children: Element,
) -> Element {
    let style = format!(
        "left: {}%; top: {}%; width: {}%; height: {}%",
        x / vw * 100.0,
        y / vh * 100.0,
        w / vw * 100.0,
        h / vh * 100.0
    );
    rsx! {
        div { class: "absolute [&>button]:h-full [&>button]:w-full", style: "{style}", {children} }
    }
}

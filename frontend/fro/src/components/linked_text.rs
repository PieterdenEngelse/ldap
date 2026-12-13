//! A paragraph whose terms are links, each opening its own modal - for
//! prose where a word deserves its own explanation.
use super::info::InfoModal;
use super::where_to_find::WhereToFind;
use dioxus::prelude::*;

/// A phrase that opens a modal wherever a LinkedText meets it.
#[derive(PartialEq)]
pub struct TextTerm {
    /// The exact words in the text that become the link.
    pub phrase: &'static str,
    pub title: &'static str,
    /// Paragraphs split on a blank line.
    pub body: &'static str,
    /// WhereToFind topic; "" for none.
    pub place: &'static str,
}

/// Whether `word` sits at byte `at` of `text` as a whole word.
fn whole_word(text: &str, at: usize, word: &str) -> bool {
    let before = text[..at].chars().next_back();
    let after = text[at + word.len()..].chars().next();
    let edge = |c: Option<char>| c.is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
    edge(before) && edge(after)
}

/// `text` cut into runs, each term's first whole-word use a link.
fn runs(text: &'static str, terms: &'static [TextTerm]) -> Vec<(&'static str, Option<usize>)> {
    let mut left: Vec<usize> = (0..terms.len()).collect();
    let mut out = Vec::new();
    let mut rest = text;
    loop {
        let next = left
            .iter()
            .enumerate()
            .filter_map(|(slot, &k)| {
                let w = terms[k].phrase;
                rest.match_indices(w)
                    .find(|(at, _)| whole_word(rest, *at, w))
                    .map(|(at, _)| (at, slot, k))
            })
            .min();
        let Some((at, slot, k)) = next else {
            out.push((rest, None));
            break;
        };
        if at > 0 {
            out.push((&rest[..at], None));
        }
        let len = terms[k].phrase.len();
        out.push((&rest[at..at + len], Some(k)));
        rest = &rest[at + len..];
        left.remove(slot);
    }
    out
}

#[component]
pub fn LinkedText(text: &'static str, terms: &'static [TextTerm], class: &'static str) -> Element {
    let mut open = use_signal(|| None::<usize>);
    rsx! {
        p { class,
            for (i , (words , term)) in runs(text, terms).into_iter().enumerate() {
                match term {
                    Some(k) => rsx! {
                        button { key: "{i}", class: "link link-primary",
                            aria_label: "What \"{words}\" is",
                            onclick: move |_| open.set(Some(k)),
                            "{words}"
                        }
                    },
                    None => rsx! { span { key: "{i}", "{words}" } },
                }
            }
        }
        if let Some(k) = open() {
            InfoModal {
                title: terms[k].title.to_string(),
                body: terms[k].body.to_string(),
                wide: !terms[k].place.is_empty(),
                onclose: move |_| open.set(None),
                WhereToFind { topic: terms[k].place }
            }
        }
    }
}

use crate::state::AppState;
use dioxus::prelude::*;

#[component]
pub fn ShareDialog() -> Element {
    let state = use_context::<AppState>();
    let mut share = state.share;

    let Some((name, url)) = share() else {
        return rsx! {};
    };
    let copy_url = url.clone();
    let open_url = url.clone();

    rsx! {
        div { class: "overlay", onclick: move |_| share.set(None),
            div { class: "dialog", onclick: move |e| e.stop_propagation(),
                h2 { "Share" }
                p { class: "dialog-file", "{name}" }
                input { class: "link", readonly: true, value: "{url}" }
                p { class: "muted hint", "Anyone with this link can open the file." }
                div { class: "dialog-actions",
                    button { class: "btn", onclick: move |_| share.set(None), "Close" }
                    button {
                        class: "btn",
                        onclick: move |_| {
                            let _ = open::that(&open_url);
                        },
                        "Open in browser"
                    }
                    button {
                        class: "btn primary",
                        onclick: move |_| state.copy_link(&copy_url),
                        "Copy link"
                    }
                }
            }
        }
    }
}

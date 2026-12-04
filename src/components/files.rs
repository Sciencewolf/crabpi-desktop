use crate::components::icons;
use crate::state::AppState;
use crate::util::{ext_color, ext_label, human_size};
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum SortKey {
    Name,
    Size,
}

#[component]
pub fn FileList() -> Element {
    let state = use_context::<AppState>();
    let mut query = use_signal(String::new);
    let mut sort = use_signal(|| (SortKey::Name, true));

    let files = state.files.read();
    let load_error = state.load_error.read();

    let q = query().to_lowercase();
    let mut rows: Vec<(String, u64)> = files
        .iter()
        .filter(|f| f.name.to_lowercase().contains(&q))
        .map(|f| (f.name.clone(), f.size))
        .collect();
    let (key, asc) = sort();
    match key {
        SortKey::Name => rows.sort_by_key(|r| r.0.to_lowercase()),
        SortKey::Size => rows.sort_by_key(|r| r.1),
    }
    if !asc {
        rows.reverse();
    }

    let mut toggle = move |k: SortKey| {
        let (key, asc) = sort();
        sort.set((k, if key == k { !asc } else { true }));
    };
    let arrow = |k: SortKey| match (key == k, asc) {
        (false, _) => "",
        (true, true) => "▲",
        (true, false) => "▼",
    };

    let count = if q.is_empty() {
        files.len().to_string()
    } else {
        format!("{} / {}", rows.len(), files.len())
    };

    rsx! {
        section { class: "card files",
            div { class: "files-head",
                h2 {
                    "Files"
                    span { class: "count", "{count}" }
                }
                label { class: "search",
                    span { class: "search-icon", dangerous_inner_html: icons::SEARCH }
                    input {
                        placeholder: "Search files",
                        value: "{query}",
                        oninput: move |e| query.set(e.value()),
                        onkeydown: move |e| {
                            if e.key() == Key::Escape {
                                query.set(String::new());
                            }
                        },
                    }
                }
            }
            if let Some(err) = load_error.as_ref() {
                p { class: "error", "Could not load files: {err}" }
            }
            if files.is_empty() {
                p { class: "empty", "No files on the server yet" }
            } else if rows.is_empty() {
                p { class: "empty", "No files match \"{query}\"" }
            } else {
                table {
                    thead {
                        tr {
                            th { class: "sortable", onclick: move |_| toggle(SortKey::Name),
                                "Name"
                                span { class: "arrow", "{arrow(SortKey::Name)}" }
                            }
                            th { class: "size sortable", onclick: move |_| toggle(SortKey::Size),
                                span { class: "arrow", "{arrow(SortKey::Size)}" }
                                "Size"
                            }
                            th {}
                        }
                    }
                    tbody {
                        for (name, size) in rows {
                            FileRow { key: "{name}", name: name.clone(), size }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn FileRow(name: ReadSignal<String>, size: u64) -> Element {
    let state = use_context::<AppState>();
    let mut editing = use_signal(|| None::<String>);
    let mut confirm = use_signal(|| false);
    let busy = state.is_busy();

    let mut save = move || {
        if let Some(new) = editing() {
            state.rename(name(), new);
        }
        editing.set(None);
    };

    let color = ext_color(&name.read());
    let label = ext_label(&name.read());

    rsx! {
        tr {
            td { class: "name",
                div { class: "name-cell",
                    span {
                        class: "badge",
                        style: "color: {color}; background: {color}1f; border-color: {color}55",
                        "{label}"
                    }
                    if let Some(value) = editing() {
                        input {
                            class: "rename",
                            value: "{value}",
                            onmounted: move |e| async move {
                                let _ = e.set_focus(true).await;
                            },
                            oninput: move |e| editing.set(Some(e.value())),
                            onkeydown: move |e| match e.key() {
                                Key::Enter => save(),
                                Key::Escape => editing.set(None),
                                _ => {}
                            },
                        }
                    } else {
                        span { class: "file-name", "{name}" }
                    }
                }
            }
            td { class: "size", "{human_size(size)}" }
            td { class: "actions",
                if editing().is_some() {
                    button { class: "btn small primary", onclick: move |_| save(), "Save" }
                    button { class: "btn small", onclick: move |_| editing.set(None), "Cancel" }
                } else if confirm() {
                    span { class: "confirm", "Delete?" }
                    button {
                        class: "btn small danger",
                        onclick: move |_| {
                            confirm.set(false);
                            state.delete(name());
                        },
                        "Yes"
                    }
                    button { class: "btn small", onclick: move |_| confirm.set(false), "No" }
                } else {
                    div { class: "row-actions",
                        button {
                            class: "icon-btn",
                            title: "Share",
                            onclick: move |_| state.share(name()),
                            dangerous_inner_html: icons::SHARE,
                        }
                        button {
                            class: "icon-btn",
                            title: "Download",
                            disabled: busy,
                            onclick: move |_| state.download(name()),
                            dangerous_inner_html: icons::DOWNLOAD,
                        }
                        button {
                            class: "icon-btn",
                            title: "Rename",
                            disabled: busy,
                            onclick: move |_| editing.set(Some(name())),
                            dangerous_inner_html: icons::RENAME,
                        }
                        button {
                            class: "icon-btn danger",
                            title: "Delete",
                            disabled: busy,
                            onclick: move |_| confirm.set(true),
                            dangerous_inner_html: icons::DELETE,
                        }
                    }
                }
            }
        }
    }
}

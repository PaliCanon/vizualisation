//! A titled section of the text panel that folds (`src/components/Section.tsx`): closed until
//! the reader opens it, but the panel's first section, open with the text until the reader
//! folds it; open or closed is remembered per section in the browser's localStorage
//! (`suttasmap.section.v2.<id>`, the React page's key, so a reader's choices carry over), and
//! only once the reader has toggled it. The content is rendered folded too (`hidden`), so the
//! server's page lists every neighbour; the browser reads the remembered state after
//! hydrating, so the first render is the same on both sides.

use leptos::prelude::*;
use palicanon_ui_lib::{Icon, IconName};

/// The localStorage key of section `id` (Section.tsx line 17).
pub fn storage_key(id: &str) -> String {
    format!("suttasmap.section.v2.{id}")
}

/// Whether a stored value says open: `"1"` only (Section.tsx line 19); anything else, or
/// nothing, is closed.
pub fn stored_open(value: Option<&str>) -> bool {
    value == Some("1")
}

/// Whether a read of the storage says open: `"1"` open, `"0"` folded; nothing stored, any
/// other value or a refused read (`Err`, a private window) is `default`.
pub fn remembered_or<E>(read: Result<Option<String>, E>, default: bool) -> bool {
    match read.ok().flatten().as_deref() {
        Some("1") => true,
        Some("0") => false,
        _ => default,
    }
}

/// The value stored for `open` (Section.tsx line 22).
pub fn stored_value(open: bool) -> &'static str {
    if open { "1" } else { "0" }
}

/// A folding section: a button with a chevron, the title and the count, then the content.
#[component]
pub fn Section(
    /// Names the section in localStorage: the link type (`full`, `similar`…).
    #[prop(into)]
    id: String,
    /// The title.
    #[prop(into)]
    title: Signal<String>,
    /// How many items it holds, after the title.
    #[prop(optional)]
    count: Option<usize>,
    /// Open until the reader folds it: the panel's first section.
    #[prop(optional)]
    open_by_default: bool,
    /// The content.
    children: Children,
) -> impl IntoView {
    let open = RwSignal::new(open_by_default);
    let key = storage_key(&id);
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    {
        // After hydrating: the server rendered it as `open_by_default`, as the browser's first
        // render.
        let key = key.clone();
        Effect::new(move |_| open.set(remembered_or(storage::get(&key), open_by_default)));
    }
    let toggle = move |_| {
        let next = !open.get_untracked();
        open.set(next);
        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        storage::set(&key, stored_value(next));
        #[cfg(not(all(feature = "browser", target_arch = "wasm32")))]
        let _ = &key;
    };
    view! {
        <section>
            <button
                type="button"
                on:click=toggle
                aria-expanded=move || open.get().to_string()
                class="flex w-full cursor-pointer items-center gap-1.5 px-4 pb-1 pt-4 text-[11px] font-medium uppercase tracking-wider text-subtle transition hover:text-heading"
            >
                <span class="transition-transform" class:rotate-90=move || open.get()>
                    <Icon name=IconName::ChevronRight size=12 />
                </span>
                {move || title.get()}
                {count
                    .map(|count| {
                        view! { <span class="tabular-nums">{format!("· {count}")}</span> }
                    })}
            </button>
            <div hidden=move || !open.get()>{children()}</div>
        </section>
    }
}

/// The browser's localStorage, read and written as the React page did: a private window
/// that refuses it reads nothing and keeps nothing.
#[cfg(all(feature = "browser", target_arch = "wasm32"))]
mod storage {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(catch, js_namespace = localStorage, js_name = getItem)]
        fn get_item(key: &str) -> Result<Option<String>, JsValue>;
        #[wasm_bindgen(catch, js_namespace = localStorage, js_name = setItem)]
        fn set_item(key: &str, value: &str) -> Result<(), JsValue>;
    }

    /// The value stored under `key`, if any; `Err` when the browser refuses the read.
    pub(super) fn get(key: &str) -> Result<Option<String>, JsValue> {
        get_item(key)
    }

    /// Stores `value` under `key`, when the browser lets it.
    pub(super) fn set(key: &str, value: &str) {
        let _ = set_item(key, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_is_closed_unless_stored_open() {
        // Section.tsx:17-19 `localStorage.getItem(`suttasmap.section.v2.${id}`) === "1"`
        assert_eq!(storage_key("full"), "suttasmap.section.v2.full");
        assert!(stored_open(Some("1")));
        assert!(!stored_open(Some("0")));
        assert!(!stored_open(Some("open")));
        assert!(!stored_open(None));
        // Section.tsx:22 `localStorage.setItem(key, o ? "0" : "1")`
        assert_eq!(stored_value(true), "1");
        assert_eq!(stored_value(false), "0");
    }

    /// 006 review R4: each section its own key, the React page's; a browser refusing the
    /// storage (a private window) leaves every section closed.
    #[test]
    fn a_section_is_remembered_under_its_own_key_and_a_refused_storage_keeps_it_closed() {
        assert_eq!(storage_key("similar"), "suttasmap.section.v2.similar");
        assert_ne!(storage_key("full"), storage_key("resembling"));
        assert!(remembered_or::<()>(Ok(Some("1".to_owned())), false));
        assert!(!remembered_or::<()>(Ok(Some("0".to_owned())), false));
        assert!(!remembered_or::<()>(Ok(None), false));
        assert!(
            !remembered_or(Err("SecurityError"), false),
            "a refused read"
        );
    }

    /// 029 Q4: the first section opens with the text; a reader's stored choice wins.
    #[test]
    fn a_stored_choice_wins_over_the_default() {
        assert!(
            !remembered_or::<()>(Ok(Some("0".to_owned())), true),
            "a stored \"0\" folds an open-by-default section"
        );
        assert!(
            remembered_or::<()>(Ok(Some("1".to_owned())), false),
            "a stored \"1\" opens a folded section"
        );
        assert!(
            remembered_or::<()>(Ok(None), true),
            "nothing stored: the default"
        );
        assert!(
            remembered_or(Err("SecurityError"), true),
            "a refused read: the default"
        );
        assert!(
            remembered_or::<()>(Ok(Some("open".to_owned())), true),
            "another value: the default"
        );
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn a_section_renders_folded_with_its_title_and_count() {
        use palicanon_ui_lib::Language;

        use crate::map::ui::test_support::{plain, render, tag_around};

        // Section.tsx:28-34 `aria-expanded={open}`, `{title}`, `· {count}`
        let html = plain(&render(Language::En, || {
            view! {
                <Section id="full" title="Full parallel".to_owned() count=2>
                    <p>"inside"</p>
                </Section>
            }
        }));
        let button = tag_around(&html, "aria-expanded");
        assert!(button.contains(r#"aria-expanded="false""#), "{button}");
        assert!(html.contains("Full parallel"), "{html}");
        assert!(html.contains("· 2"), "{html}");
        // Folded, yet in the page: the server lists every neighbour.
        assert!(html.contains("inside"), "{html}");
        assert!(html.contains("<div hidden"), "{html}");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn a_section_open_by_default_renders_open() {
        use palicanon_ui_lib::Language;

        use crate::map::ui::test_support::{plain, render, tag_around};

        let html = plain(&render(Language::En, || {
            view! {
                <Section id="full" title="Full parallel".to_owned() count=2 open_by_default=true>
                    <p>"inside"</p>
                </Section>
            }
        }));
        let button = tag_around(&html, "aria-expanded");
        assert!(button.contains(r#"aria-expanded="true""#), "open: {button}");
        assert!(!html.contains("<div hidden"), "not folded: {html}");
        assert!(html.contains("inside"), "{html}");
    }
}

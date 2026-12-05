use leptos::ev;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DropdownOption {
    pub value: &'static str,
    pub label: &'static str,
}

#[component]
pub fn MorphDropdown(
    options: &'static [DropdownOption],
    value: Signal<String>,
    on_change: Callback<String>,
    #[prop(optional)] compact: bool,
    #[prop(optional)] aria_label: &'static str,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let drop_up = RwSignal::new(false);
    let align_right = RwSignal::new(false);
    let root_ref = NodeRef::<leptos::html::Div>::new();
    let drawer_inner_ref = NodeRef::<leptos::html::Div>::new();

    // Global click-outside dismissal (cleaned up on Owner drop)
    let click_handle = window_event_listener(ev::click, move |ev| {
        if !is_open.try_get_untracked().unwrap_or(false) {
            return;
        }
        if let Some(root) = root_ref.try_get_untracked().flatten() {
            if let Some(target) = ev.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok()) {
                let root_node: &web_sys::Node = root.as_ref();
                if !root_node.contains(Some(&target)) {
                    let _ = is_open.try_set(false);
                }
            }
        }
    });

    // Global Escape dismissal (cleaned up on Owner drop)
    let key_handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" && is_open.try_get_untracked().unwrap_or(false) {
            let _ = is_open.try_set(false);
        }
    });

    on_cleanup(move || {
        click_handle.remove();
        key_handle.remove();
    });

    let toggle = move |_ev: web_sys::MouseEvent| {
        let next = !is_open.try_get_untracked().unwrap_or(false);
        if !next {
            let _ = is_open.try_set(false);
            return;
        }

        if let (Some(win), Some(root)) = (web_sys::window(), root_ref.try_get_untracked().flatten()) {
            let win_h = win
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(800.0);
            let win_w = win
                .inner_width()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(360.0);
            let root_el: &web_sys::Element = root.as_ref();
            let rect = root_el.get_bounding_client_rect();
            let menu_h = drawer_inner_ref
                .try_get_untracked()
                .flatten()
                .map(|el| el.scroll_height() as f64)
                .filter(|&h| h > 0.0)
                .unwrap_or(160.0);
            let space_below = win_h - rect.bottom();
            let space_above = rect.top();
            let _ = drop_up.try_set(space_below < menu_h + 16.0 && space_above > menu_h + 16.0);
            // Expand toward whichever side has more horizontal room
            let space_left = rect.left();
            let space_right = (win_w - rect.right()).max(0.0);
            let _ = align_right.try_set(space_left > space_right);
        }

        let _ = is_open.try_set(true);
    };

    let selected_label = move || {
        let cur = value.try_get().unwrap_or_default();
        options
            .iter()
            .find(|o| o.value == cur)
            .map(|o| o.label)
            .unwrap_or_else(|| {
                options
                    .first()
                    .map(|o| o.label)
                    .unwrap_or("")
            })
            .to_string()
    };

    view! {
        <div
            node_ref=root_ref
            class=move || {
                let mut cls = String::from("custom-dropdown");
                if compact {
                    cls.push_str(" compact");
                }
                if is_open.try_get().unwrap_or(false) {
                    cls.push_str(" dropdown-open z-30");
                }
                if drop_up.try_get().unwrap_or(false) {
                    cls.push_str(" drop-up");
                }
                if align_right.try_get().unwrap_or(false) {
                    cls.push_str(" align-right");
                }
                cls
            }
        >
            <div class="dropdown-shell">
                <button
                    type="button"
                    aria-haspopup="listbox"
                    aria-label=aria_label
                    aria-expanded=move || if is_open.try_get().unwrap_or(false) { "true" } else { "false" }
                    class="dropdown-trigger"
                    on:click=toggle
                >
                    <span class="dropdown-value">{selected_label}</span>
                    <svg
                        class="dropdown-chevron"
                        width="14"
                        height="14"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.75"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        aria-hidden="true"
                    >
                        <path d="m6 9 6 6 6-6"></path>
                    </svg>
                </button>

                <div class="dropdown-drawer">
                    <div class="dropdown-drawer-inner" node_ref=drawer_inner_ref>
                        <div role="listbox" class="dropdown-listbox">
                            {options.iter().map(|opt| {
                                let opt_val = opt.value;
                                let opt_label = opt.label;
                                let is_sel = move || value.try_get().as_deref() == Some(opt_val);
                                view! {
                                    <button
                                        type="button"
                                        role="option"
                                        aria-selected=move || if is_sel() { "true" } else { "false" }
                                        class=move || if is_sel() { "dropdown-option selected" } else { "dropdown-option" }
                                        on:click=move |ev| {
                                            ev.stop_propagation();
                                            let _ = is_open.try_set(false);
                                            on_change.run(opt_val.to_string());
                                        }
                                    >
                                        <span>{opt_label}</span>
                                        <svg
                                            class=move || if is_sel() { "option-check visible" } else { "option-check" }
                                            width="13"
                                            height="13"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                            stroke-width="2.25"
                                            stroke-linecap="round"
                                            stroke-linejoin="round"
                                            aria-hidden="true"
                                        >
                                            <polyline points="20 6 9 17 4 12"></polyline>
                                        </svg>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}

use leptos::ev;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlAnchorElement, HtmlInputElement};

use crate::bridge::{
    delete_flow_batch, generate_flow_image, mount_effort_slider, open_external_url,
    set_effort_slider_level, storage_set, sync_flow_project, sync_flow_settings,
};
use crate::components::morph_dropdown::{DropdownOption, MorphDropdown};
use crate::image_utils::read_file_as_data_url;
use crate::state::{
    is_valid_flow_project_url, ActiveTab, AppState, FlowBatch, QueueItem, FLOW_BATCHES_KEY,
    FLOW_PROJECT_URL_KEY,
};

const FLOW_MODEL_OPTS: &[DropdownOption] = &[
    DropdownOption {
        value: "Nano Banana 2.1",
        label: "Nano Banana 2.1",
    },
    DropdownOption {
        value: "Nano Banana Pro",
        label: "Nano Banana Pro",
    },
    DropdownOption {
        value: "Nano Banana 2 Lite",
        label: "Nano Banana 2 Lite",
    },
];

const FLOW_ASPECT_OPTS: &[DropdownOption] = &[
    DropdownOption { value: "21:9", label: "21:9" },
    DropdownOption { value: "9:16", label: "9:16" },
    DropdownOption { value: "16:9", label: "16:9" },
    DropdownOption { value: "2:3", label: "2:3" },
    DropdownOption { value: "3:2", label: "3:2" },
    DropdownOption { value: "3:4", label: "3:4" },
    DropdownOption { value: "4:3", label: "4:3" },
    DropdownOption { value: "1:1", label: "1:1" },
];

const FLOW_COUNT_OPTS: &[DropdownOption] = &[
    DropdownOption { value: "1", label: "x1" },
    DropdownOption { value: "2", label: "x2" },
    DropdownOption { value: "3", label: "x3" },
    DropdownOption { value: "4", label: "x4" },
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FlowGeneratePayload {
    project_url: String,
    prompt: String,
    negative_prompt: String,
    mode: String,
    model: String,
    aspect: String,
    thinking: String,
    count: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    ref_image: Option<String>,
}

#[derive(Deserialize)]
struct FlowGenerateResponse {
    success: bool,
    images: Option<Vec<String>>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct FlowSyncResponse {
    success: bool,
    batches: Option<Vec<FlowBatch>>,
    error: Option<String>,
}

fn persist_flow_url(url: String) {
    spawn_local(async move {
        if let Ok(json) = serde_json::to_string(&serde_json::json!({
            FLOW_PROJECT_URL_KEY: url
        })) {
            let _ = storage_set(&json).await;
        }
    });
}

fn persist_flow_batches(batches: Vec<FlowBatch>) {
    spawn_local(async move {
        if let Ok(json) = serde_json::to_string(&serde_json::json!({
            FLOW_BATCHES_KEY: batches
        })) {
            let _ = storage_set(&json).await;
        }
    });
}

fn trigger_sync_flow_project(
    state: AppState,
    flow_error: RwSignal<Option<String>>,
    silent: bool,
) {
    if state.flow_syncing.get_untracked() || state.flow_busy.get_untracked() {
        return;
    }
    let project_url = state.flow_project_url.get_untracked().trim().to_string();
    if !is_valid_flow_project_url(&project_url) {
        if !silent {
            state.flow_url_drawer_open.set(true);
            state.notify("Link a valid Google Flow Project URL first", true);
        }
        return;
    }
    state.flow_syncing.set(true);
    if !silent {
        flow_error.set(None);
        state.status_text.set("Syncing Flow project...".to_string());
        state.status_error.set(false);
    }
    spawn_local(async move {
        match sync_flow_project(&project_url).await {
            Ok(raw) => match serde_json::from_str::<FlowSyncResponse>(&raw) {
                Ok(resp) if resp.success => {
                    let synced = resp.batches.unwrap_or_default();
                    let n = synced.len();
                    if !state.flow_busy.get_untracked()
                        && (!synced.is_empty() || state.flow_batches.get_untracked().is_empty())
                    {
                        let existing = state.flow_batches.get_untracked();
                        let merged: Vec<FlowBatch> = synced
                            .into_iter()
                            .map(|mut b| {
                                let p_norm = b.prompt.trim().to_lowercase();
                                if let Some(prev) = existing
                                    .iter()
                                    .find(|e| e.prompt.trim().to_lowercase() == p_norm)
                                {
                                    if !prev.negative_prompt.is_empty() {
                                        b.negative_prompt = prev.negative_prompt.clone();
                                    }
                                    if prev.model != "Flow" && !prev.model.is_empty() {
                                        b.model = prev.model.clone();
                                    }
                                    if prev.thinking != "Synced" && !prev.thinking.is_empty() {
                                        b.thinking = prev.thinking.clone();
                                    }
                                    if prev.ref_thumb.is_some() {
                                        b.ref_thumb = prev.ref_thumb.clone();
                                    }
                                }
                                b
                            })
                            .collect();
                        state.flow_batches.set(merged.clone());
                        persist_flow_batches(merged);
                    }
                    if !silent {
                        state.status_text.set(format!("Synced {} Flow batch(es)", n));
                        state.notify(format!("Synced {} batch(es) from Flow", n), false);
                    }
                }
                Ok(resp) => {
                    if !silent {
                        let msg = resp.error.unwrap_or_else(|| "Flow sync failed".to_string());
                        flow_error.set(Some(msg.clone()));
                        state.notify(msg, true);
                    }
                }
                Err(e) => {
                    if !silent {
                        flow_error.set(Some(e.to_string()));
                    }
                }
            },
            Err(e) => {
                if !silent {
                    flow_error.set(Some(e.clone()));
                    state.notify(e, true);
                }
            }
        }
        state.flow_syncing.set(false);
    });
}

fn trigger_image_download(url: &str, filename: &str) {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Ok(el) = doc.create_element("a") {
            if let Ok(anchor) = el.dyn_into::<HtmlAnchorElement>() {
                anchor.set_href(url);
                anchor.set_download(filename);
                anchor.set_target("_blank");
                anchor.set_rel("noopener noreferrer");
                if let Some(body) = doc.body() {
                    let _ = body.append_child(&anchor);
                    anchor.click();
                    let _ = body.remove_child(&anchor);
                }
            }
        }
    }
}

fn aspect_css_value(aspect: &str) -> &'static str {
    match aspect {
        "21:9" => "21 / 9",
        "9:16" => "9 / 16",
        "16:9" => "16 / 9",
        "2:3" => "2 / 3",
        "3:2" => "3 / 2",
        "3:4" => "3 / 4",
        "4:3" => "4 / 3",
        "1:1" => "1 / 1",
        _ => "16 / 9",
    }
}

#[component]
pub fn FlowTab(state: AppState) -> impl IntoView {
    let settings_open = RwSignal::new(false);
    let flow_error = RwSignal::new(Option::<String>::None);
    let file_input_ref = NodeRef::<leptos::html::Input>::new();
    let popover_ref = NodeRef::<leptos::html::Div>::new();
    let pill_btn_ref = NodeRef::<leptos::html::Button>::new();
    let effort_mount_ref = NodeRef::<leptos::html::Div>::new();
    let effort_mounted = RwSignal::new(false);
    let auto_synced_once = RwSignal::new(false);

    Effect::new(move |_| {
        let url = state.flow_project_url.get();
        if !auto_synced_once.get_untracked()
            && is_valid_flow_project_url(&url)
            && state.flow_batches.get_untracked().is_empty()
        {
            auto_synced_once.set(true);
            trigger_sync_flow_project(state, flow_error, true);
        }
    });

    let sync_flow_now = move || {
        let project_url = state.flow_project_url.get_untracked().trim().to_string();
        if !is_valid_flow_project_url(&project_url) {
            return;
        }
        let payload = serde_json::json!({
            "projectUrl": project_url,
            "mode": state.flow_mode.get_untracked(),
            "model": state.flow_model.get_untracked(),
            "aspect": state.flow_aspect.get_untracked(),
            "thinking": state.flow_thinking.get_untracked(),
            "count": state.flow_batch_count.get_untracked().clamp(1, 4),
            "keepOpen": false
        });
        if let Ok(json) = serde_json::to_string(&payload) {
            spawn_local(async move {
                let _ = sync_flow_settings(&json).await;
            });
        }
    };

    Effect::new(move |_| {
        if let Some(el) = effort_mount_ref.get() {
            let html_el: &web_sys::HtmlElement = el.as_ref();
            let lvl = state.flow_thinking.get();
            if !effort_mounted.get_untracked() {
                effort_mounted.set(true);
                mount_effort_slider(html_el, &lvl, move |new_lvl| {
                    state.flow_thinking.set(new_lvl);
                    sync_flow_now();
                });
            } else {
                set_effort_slider_level(html_el, &lvl);
            }
        }
    });

    let click_outside_handle = window_event_listener(ev::click, move |ev| {
        if !settings_open.try_get_untracked().unwrap_or(false) {
            return;
        }
        let Some(target) = ev.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok()) else {
            return;
        };
        if let Some(pop) = popover_ref.try_get_untracked().flatten() {
            let pop_node: &web_sys::Node = pop.as_ref();
            if pop_node.contains(Some(&target)) {
                return;
            }
        }
        if let Some(pill) = pill_btn_ref.try_get_untracked().flatten() {
            let pill_node: &web_sys::Node = pill.as_ref();
            if pill_node.contains(Some(&target)) {
                return;
            }
        }
        if let Ok(Some(target_el)) = target.clone().dyn_into::<web_sys::Element>().map(Some) {
            if target_el
                .closest(".custom-dropdown, .dropdown-drawer, .dropdown-listbox")
                .ok()
                .flatten()
                .is_some()
            {
                return;
            }
        }
        let _ = settings_open.try_set(false);
    });

    let esc_handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" && settings_open.try_get_untracked().unwrap_or(false) {
            let _ = settings_open.try_set(false);
        }
    });

    on_cleanup(move || {
        click_outside_handle.remove();
        esc_handle.remove();
        if let Some(el) = effort_mount_ref.try_get_untracked().flatten() {
            let html_el: &web_sys::HtmlElement = el.as_ref();
            let _ = js_sys::Reflect::get(&js_sys::global(), &"__caelumEffortSlider".into())
                .ok()
                .and_then(|obj| {
                    let destroy = js_sys::Reflect::get(&obj, &"destroy".into()).ok()?;
                    let f: js_sys::Function = destroy.dyn_into().ok()?;
                    f.call1(&obj, html_el).ok()
                });
        }
    });

    let on_generate = move |_| {
        if state.flow_busy.get_untracked() || state.flow_syncing.get_untracked() {
            return;
        }
        let project_url = state.flow_project_url.get_untracked().trim().to_string();
        if !is_valid_flow_project_url(&project_url) {
            state.flow_url_drawer_open.set(true);
            state.notify(
                "Link a valid Google Flow Project URL (https://flow.google.com/project/...)",
                true,
            );
            return;
        }
        let prompt = state.flow_prompt.get_untracked().trim().to_string();
        if prompt.is_empty() {
            state.notify("Enter a prompt to generate in Flow", true);
            return;
        }

        settings_open.set(false);
        flow_error.set(None);
        state.flow_busy.set(true);
        state.status_text.set("Generating in Flow...".to_string());
        state.status_error.set(false);

        let negative = state.flow_negative.get_untracked().trim().to_string();
        let mode = state.flow_mode.get_untracked();
        let model = state.flow_model.get_untracked();
        let aspect = state.flow_aspect.get_untracked();
        let thinking = state.flow_thinking.get_untracked();
        let count = state.flow_batch_count.get_untracked().clamp(1, 4);
        let ref_thumb = state.flow_ref_thumb.get_untracked();

        spawn_local(async move {
            let payload = FlowGeneratePayload {
                project_url: project_url.clone(),
                prompt: prompt.clone(),
                negative_prompt: negative.clone(),
                mode: mode.clone(),
                model: model.clone(),
                aspect: aspect.clone(),
                thinking: thinking.clone(),
                count,
                ref_image: ref_thumb.clone(),
            };
            let payload_json = match serde_json::to_string(&payload) {
                Ok(j) => j,
                Err(e) => {
                    state.status_text.set("Flow payload error".to_string());
                    state.status_error.set(true);
                    state.notify(e.to_string(), true);
                    state.flow_busy.set(false);
                    return;
                }
            };

            match generate_flow_image(&payload_json).await {
                Ok(raw) => match serde_json::from_str::<FlowGenerateResponse>(&raw) {
                    Ok(resp) if resp.success => {
                        let imgs = resp.images.unwrap_or_default();
                        if imgs.is_empty() {
                            state.status_text.set("No images returned".to_string());
                            state.status_error.set(true);
                            flow_error.set(Some("Flow finished without returning images.".to_string()));
                            state.notify("Flow finished without returning images", true);
                        } else {
                            let n = imgs.len();
                            let batch = FlowBatch {
                                id: format!("flow_{}", js_sys::Date::now() as u64),
                                prompt,
                                negative_prompt: negative,
                                model,
                                aspect,
                                thinking,
                                count,
                                images: imgs,
                                ref_thumb,
                            };
                            state.flow_batches.update(|list| list.insert(0, batch));
                            persist_flow_batches(state.flow_batches.get_untracked());
                            state.status_text.set(format!("{} Flow image(s) ready", n));
                            state.notify(format!("Generated {} image(s) via Flow", n), false);
                        }
                    }
                    Ok(resp) => {
                        let msg = resp
                            .error
                            .unwrap_or_else(|| "Flow generation failed".to_string());
                        state.status_text.set("Flow error".to_string());
                        state.status_error.set(true);
                        flow_error.set(Some(msg.clone()));
                        state.notify(msg, true);
                    }
                    Err(e) => {
                        state.status_text.set("Flow parse error".to_string());
                        state.status_error.set(true);
                        flow_error.set(Some(e.to_string()));
                        state.notify(e.to_string(), true);
                    }
                },
                Err(e) => {
                    state.status_text.set("Flow error".to_string());
                    state.status_error.set(true);
                    flow_error.set(Some(e.clone()));
                    state.notify(e, true);
                }
            }

            state.flow_busy.set(false);
        });
    };

    let on_paste_latest = move |_| {
        if let Some(res) = state.results.get_untracked().first() {
            state.flow_prompt.set(res.prompt.clone());
            state.flow_negative.set(res.negative_prompt.clone());
            state.notify("Loaded latest Studio prompt", false);
            return;
        }
        if let Some(res) = state.magic_results.get_untracked().first() {
            state.flow_prompt.set(res.prompt.clone());
            state.flow_negative.set(res.negative_prompt.clone());
            state.notify("Loaded latest Magic prompt", false);
            return;
        }
        if let Some(entry) = state.history.get_untracked().first() {
            state.flow_prompt.set(entry.prompt.clone());
            state.flow_negative.set(entry.negative_prompt.clone());
            state.notify("Loaded latest History prompt", false);
            return;
        }
        state.notify("No recent Studio, Magic, or History prompt found", true);
    };

    let on_attach_ref = move |_| {
        if let Some(selected) = state
            .queue
            .get_untracked()
            .into_iter()
            .find(|q| q.selected)
        {
            let thumb = selected
                .base64_jpeg
                .clone()
                .unwrap_or_else(|| selected.url.clone());
            state.flow_ref_thumb.set(Some(thumb));
            state.notify("Attached selected Studio queue image", false);
            return;
        }
        if let Some(input) = file_input_ref.get() {
            input.click();
        }
    };

    let on_file_selected = move |ev: leptos::ev::Event| {
        let Some(target) = ev.target() else {
            return;
        };
        let Ok(input) = target.dyn_into::<HtmlInputElement>() else {
            return;
        };
        let Some(files) = input.files() else {
            return;
        };
        let Some(file) = files.get(0) else {
            return;
        };
        spawn_local(async move {
            match read_file_as_data_url(&file).await {
                Ok(data_url) => {
                    state.flow_ref_thumb.set(Some(data_url));
                    state.notify("Reference image attached", false);
                }
                Err(e) => state.notify(e, true),
            }
        });
        input.set_value("");
    };

    view! {
        <section class="tab-panel tab-panel-enter flow-tab-panel desktop-split">
            <aside class="desktop-left-rail">
                <Show when=move || state.flow_url_drawer_open.get()>
                    <div class="surface-card glass-card flow-url-drawer">
                        <div class="card-header">
                            <span class="field-label">"GOOGLE FLOW PROJECT URL"</span>
                            {move || {
                                let linked = is_valid_flow_project_url(&state.flow_project_url.get());
                                view! {
                                    <span class=if linked { "flow-link-badge linked" } else { "flow-link-badge unlinked" }>
                                        {if linked { "Linked" } else { "Unlinked" }}
                                    </span>
                                }
                            }}
                        </div>
                        <div class="flow-url-row">
                            <input
                                type="url"
                                class="input input-mono"
                                placeholder="https://flow.google.com/project/..."
                                prop:value=move || state.flow_project_url.get()
                                on:input=move |ev| {
                                    let v = event_target_value(&ev);
                                    state.flow_project_url.set(v.clone());
                                    persist_flow_url(v);
                                }
                            />
                            <button
                                type="button"
                                class="btn-secondary flow-url-done-btn"
                                on:click=move |_| {
                                    let v = state.flow_project_url.get_untracked().trim().to_string();
                                    state.flow_project_url.set(v.clone());
                                    persist_flow_url(v.clone());
                                    state.flow_url_drawer_open.set(false);
                                    if is_valid_flow_project_url(&v) {
                                        trigger_sync_flow_project(state, flow_error, false);
                                    }
                                }
                            >
                                "Done"
                            </button>
                        </div>
                    </div>
                </Show>

                <div class="flow-composer-anchor">
                    <div
                        class=move || {
                            if settings_open.get() {
                                "flow-settings-dropup open"
                            } else {
                                "flow-settings-dropup"
                            }
                        }
                        aria-hidden=move || if settings_open.get() { "false" } else { "true" }
                    >
                        <div class="flow-settings-dropup-inner">
                            <div node_ref=popover_ref class="surface-card-glow glass-card flow-settings-popover">
                                <div class="flow-mode-toggle" role="tablist" aria-label="Flow generation mode">
                                    <button
                                        type="button"
                                        class=move || if state.flow_mode.get() == "Image" { "flow-mode-btn active" } else { "flow-mode-btn" }
                                        on:click=move |_| {
                                            state.flow_mode.set("Image".to_string());
                                            sync_flow_now();
                                        }
                                    >
                                        "Image"
                                    </button>
                                    <button
                                        type="button"
                                        class=move || if state.flow_mode.get() == "Video" { "flow-mode-btn active" } else { "flow-mode-btn" }
                                        on:click=move |_| {
                                            state.flow_mode.set("Video".to_string());
                                            sync_flow_now();
                                        }
                                    >
                                        "Video"
                                    </button>
                                </div>

                                <div class="flow-pop-controls">
                                    <div class="flow-pop-field flow-pop-model">
                                        <span class="field-label">"MODEL"</span>
                                        <MorphDropdown
                                            options=FLOW_MODEL_OPTS
                                            value=Signal::derive(move || state.flow_model.get())
                                            on_change=Callback::new(move |val: String| {
                                                state.flow_model.set(val);
                                                sync_flow_now();
                                            })
                                            compact=true
                                            aria_label="Flow Model"
                                        />
                                    </div>

                                    <div class="flow-pop-field flow-pop-aspect">
                                        <span class="field-label">"ASPECT"</span>
                                        <MorphDropdown
                                            options=FLOW_ASPECT_OPTS
                                            value=Signal::derive(move || state.flow_aspect.get())
                                            on_change=Callback::new(move |val: String| {
                                                state.flow_aspect.set(val);
                                                sync_flow_now();
                                            })
                                            compact=true
                                            aria_label="Flow Aspect Ratio"
                                        />
                                    </div>

                                    <div class="flow-pop-field flow-pop-batch">
                                        <span class="field-label">"BATCH"</span>
                                        <MorphDropdown
                                            options=FLOW_COUNT_OPTS
                                            value=Signal::derive(move || state.flow_batch_count.get().to_string())
                                            on_change=Callback::new(move |val: String| {
                                                if let Ok(n) = val.parse::<u8>() {
                                                    state.flow_batch_count.set(n.clamp(1, 4));
                                                    sync_flow_now();
                                                }
                                            })
                                            compact=true
                                            aria_label="Flow Batch Count"
                                        />
                                    </div>
                                </div>

                                <div node_ref=effort_mount_ref class="flow-effort-host"></div>
                            </div>
                        </div>
                    </div>

                    <div class="surface-card-glow flow-composer-card">
                        <div class="flow-composer-top">
                            <div class="flow-ref-slot">
                                {move || state.flow_ref_thumb.get().map(|src| view! {
                                    <div class="flow-ref-chip">
                                        <img src=src alt="Reference" class="flow-ref-img" />
                                        <button
                                            type="button"
                                            class="flow-ref-remove"
                                            aria-label="Remove reference"
                                            on:click=move |_| state.flow_ref_thumb.set(None)
                                        >
                                            "×"
                                        </button>
                                    </div>
                                })}
                            </div>
                            <div class="flow-composer-quick">
                                <button
                                    type="button"
                                    class="flow-mini-btn"
                                    on:click=on_paste_latest
                                >
                                    "Paste"
                                </button>
                                <button
                                    type="button"
                                    class="flow-mini-btn"
                                    on:click=move |_| {
                                        state.flow_prompt.set(String::new());
                                        state.flow_negative.set(String::new());
                                    }
                                >
                                    "Clear"
                                </button>
                            </div>
                        </div>

                        <textarea
                            class="flow-prompt-textarea"
                            rows="2"
                            placeholder="What do you want to create in Google Flow..."
                            prop:value=move || state.flow_prompt.get()
                            on:input=move |ev| state.flow_prompt.set(event_target_value(&ev))
                        ></textarea>

                        <div class="flow-neg-pill">
                            <span class="flow-neg-label">"NEG"</span>
                            <input
                                type="text"
                                class="flow-neg-input"
                                placeholder="Optional negative prompt..."
                                prop:value=move || state.flow_negative.get()
                                on:input=move |ev| state.flow_negative.set(event_target_value(&ev))
                            />
                        </div>

                        <div class="flow-composer-bottom">
                            <input
                                node_ref=file_input_ref
                                type="file"
                                accept="image/*"
                                class="hidden-svg"
                                on:change=on_file_selected
                            />
                            <button
                                type="button"
                                class="flow-attach-btn"
                                title="Attach selected Studio image or upload reference"
                                aria-label="Attach reference image"
                                on:click=on_attach_ref
                            >
                                <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <path d="M5 12h14"></path>
                                    <path d="M12 5v14"></path>
                                </svg>
                            </button>

                            <div class="flow-composer-right">
                                <button
                                    node_ref=pill_btn_ref
                                    type="button"
                                    class=move || if settings_open.get() { "flow-settings-pill open" } else { "flow-settings-pill" }
                                    on:click=move |_| settings_open.update(|v| *v = !*v)
                                >
                                    <span>{move || format!("{} · x{}", state.flow_model.get(), state.flow_batch_count.get())}</span>
                                    <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                        <path d="m18 15-6-6-6 6"></path>
                                    </svg>
                                </button>

                                <button
                                    type="button"
                                    aria-label="Generate in Flow"
                                    title="Generate in Flow"
                                    class=move || if state.flow_busy.get() { "tactile shiny-btn flow-gen-btn is-loading" } else { "tactile shiny-btn flow-gen-btn" }
                                    disabled=move || state.flow_busy.get() || state.flow_syncing.get()
                                    on:click=on_generate
                                >
                                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                        <path d="M5 12h14"></path>
                                        <path d="m12 5 7 7-7 7"></path>
                                    </svg>
                                </button>
                            </div>
                        </div>
                    </div>
                </div>
            </aside>

            <section class="desktop-right-stage" aria-label="Flow render gallery">
                <div class="flow-outputs-header desktop-stage-header">
                    <span class="field-label">"GENERATED OUTPUTS"</span>
                    <div class="flow-outputs-right">
                        <button
                            type="button"
                            class="flow-sync-btn"
                            title="Sync full history from Google Flow"
                            disabled=move || state.flow_syncing.get() || state.flow_busy.get()
                            on:click=move |_| trigger_sync_flow_project(state, flow_error, false)
                        >
                            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"></path>
                                <path d="M3 3v5h5"></path>
                                <path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16"></path>
                                <path d="M16 16h5v5"></path>
                            </svg>
                            <span>{move || if state.flow_syncing.get() { "Syncing..." } else { "Sync" }}</span>
                        </button>
                        <span class="flow-batch-counter tabular-nums">
                            {move || {
                                let n = state.flow_batches.get().len();
                                if n == 1 {
                                    "1 batch".to_string()
                                } else {
                                    format!("{} batches", n)
                                }
                            }}
                        </span>
                    </div>
                </div>

                {move || flow_error.get().map(|err| view! {
                    <div class="error-banner" role="alert">
                        <span>{err}</span>
                    </div>
                })}

                {move || {
                    let batches = state.flow_batches.get();
                    if batches.is_empty() {
                        view! {
                            <div class="surface-card glass-card empty-card flow-empty-card desktop-empty-stage">
                                <div class="empty-icon-circle">
                                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                        <path d="M12 3l1.912 5.813a2 2 0 0 0 1.275 1.275L21 12l-5.813 1.912a2 2 0 0 0-1.275 1.275L12 21l-1.912-5.813a2 2 0 0 0-1.275-1.275L3 12l5.813-1.912a2 2 0 0 0 1.275-1.275L12 3z"></path>
                                    </svg>
                                </div>
                                <p class="card-title">"Ready to generate in Google Flow"</p>
                                <p class="card-meta">
                                    "Link your Flow project URL above, paste a prompt from Studio or Magic, and hit Generate."
                                </p>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="flow-batches-list">
                                {batches
                                    .into_iter()
                                    .map(|batch| view! { <FlowBatchCard state=state batch=batch /> })
                                    .collect_view()}
                            </div>
                        }.into_any()
                    }
                }}

                <div class="flow-composer-spacer" aria-hidden="true"></div>
            </section>
        </section>
    }
}

#[component]
fn FlowBatchCard(state: AppState, batch: FlowBatch) -> impl IntoView {
    let active_idx = RwSignal::new(0usize);
    let expanded = RwSignal::new(false);
    let total = batch.images.len();
    let images_for_hero = batch.images.clone();
    let images_for_strip = batch.images.clone();
    let images_for_studio = batch.images.clone();
    let images_for_dl = batch.images.clone();

    let prompt_reuse = batch.prompt.clone();
    let prompt_delete = batch.prompt.clone();
    let batch_id_delete = batch.id.clone();
    let neg_reuse = batch.negative_prompt.clone();
    let ref_reuse = batch.ref_thumb.clone();
    let aspect_style = format!("aspect-ratio: {};", aspect_css_value(&batch.aspect));
    let meta_pill = format!("{} · {}", batch.aspect, batch.thinking);
    let has_neg = !batch.negative_prompt.trim().is_empty();
    let is_long = batch.prompt.len() > 140 || batch.negative_prompt.len() > 100;

    view! {
        <article class="surface-card glass-card flow-batch-card">
            <div class="flow-card-topbar">
                <div class="flow-hero-badges-left">
                    <span class="flow-badge-pill tabular-nums">
                        {move || format!("{}/{}", active_idx.get() + 1, total)}
                    </span>
                </div>

                <div class="trend-action-cluster flow-hero-actions">
                    <button
                        type="button"
                        class="trend-action-btn"
                        title="Reuse prompt"
                        on:click=move |_| {
                            state.flow_prompt.set(prompt_reuse.clone());
                            state.flow_negative.set(neg_reuse.clone());
                            if let Some(r) = ref_reuse.clone() {
                                state.flow_ref_thumb.set(Some(r));
                            }
                            state.notify("Prompt loaded into Flow composer", false);
                        }
                    >
                        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"></path>
                            <path d="M3 3v5h5"></path>
                        </svg>
                        <span class="trend-action-label">"Reuse"</span>
                    </button>
                    <span class="trend-action-divider"></span>
                    <button
                        type="button"
                        class="trend-action-btn accent"
                        title="Send to Studio queue"
                        on:click=move |_| {
                            let idx = active_idx.get_untracked();
                            if let Some(url) = images_for_studio.get(idx).cloned() {
                                let item = QueueItem {
                                    id: format!("flow_q_{}", js_sys::Date::now() as u64),
                                    url: url.clone(),
                                    alt: "Flow Generated".to_string(),
                                    width: 1024,
                                    height: 1024,
                                    selected: true,
                                    is_upload: url.starts_with("data:"),
                                    base64_jpeg: if url.starts_with("data:") { Some(url) } else { None },
                                };
                                state.queue.update(|q| q.insert(0, item));
                                state.active_tab.set(ActiveTab::Studio);
                                state.notify("Sent image to Studio queue", false);
                            }
                        }
                    >
                        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <rect width="7" height="7" x="3" y="3" rx="1.5"></rect>
                            <rect width="7" height="7" x="14" y="3" rx="1.5"></rect>
                            <rect width="7" height="7" x="14" y="14" rx="1.5"></rect>
                            <rect width="7" height="7" x="3" y="14" rx="1.5"></rect>
                        </svg>
                        <span class="trend-action-label">"Studio"</span>
                    </button>
                    <span class="trend-action-divider"></span>
                    <button
                        type="button"
                        class="trend-action-btn"
                        title="Download image"
                        on:click=move |_| {
                            let idx = active_idx.get_untracked();
                            if let Some(url) = images_for_dl.get(idx) {
                                trigger_image_download(url, &format!("flow-image-{}.png", idx + 1));
                            }
                        }
                    >
                        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
                            <polyline points="7 10 12 15 17 10"></polyline>
                            <line x1="12" x2="12" y1="15" y2="3"></line>
                        </svg>
                        <span class="trend-action-label">"Save"</span>
                    </button>
                    <span class="trend-action-divider"></span>
                    <button
                        type="button"
                        class="trend-action-btn"
                        title="Open Flow Project"
                        on:click=move |_| {
                            let url = state.flow_project_url.get_untracked();
                            if !url.trim().is_empty() {
                                spawn_local(async move {
                                    let _ = open_external_url(&url).await;
                                });
                            }
                        }
                    >
                        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M15 3h6v6"></path>
                            <path d="M10 14 21 3"></path>
                            <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"></path>
                        </svg>
                        <span class="trend-action-label">"Open"</span>
                    </button>
                    <span class="trend-action-divider"></span>
                    <button
                        type="button"
                        class="trend-action-btn danger"
                        title="Move batch to Trash in Flow"
                        on:click=move |_| {
                            let bid = batch_id_delete.clone();
                            let prompt_for_del = prompt_delete.clone();
                            let project_url = state.flow_project_url.get_untracked();
                            if is_valid_flow_project_url(&project_url) {
                                let payload = serde_json::json!({
                                    "projectUrl": project_url,
                                    "prompt": prompt_for_del,
                                });
                                if let Ok(json) = serde_json::to_string(&payload) {
                                    state.notify("Moving batch to Trash in Flow...", false);
                                    spawn_local(async move {
                                        match delete_flow_batch(&json).await {
                                            Ok(_) => {
                                                state.flow_batches.update(|list| list.retain(|b| b.id != bid));
                                                persist_flow_batches(state.flow_batches.get_untracked());
                                                state.notify("Batch moved to Trash in Flow", false);
                                            }
                                            Err(e) => state.notify(format!("Delete failed: {}", e), true),
                                        }
                                    });
                                }
                            } else {
                                state.flow_batches.update(|list| list.retain(|b| b.id != bid));
                                persist_flow_batches(state.flow_batches.get_untracked());
                                state.notify("Batch removed", false);
                            }
                        }
                    >
                        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M3 6h18"></path>
                            <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"></path>
                            <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"></path>
                        </svg>
                        <span class="trend-action-label">"Delete"</span>
                    </button>
                </div>
            </div>

            <div class="flow-hero-wrap" style=aspect_style>
                {move || {
                    let idx = active_idx.get();
                    let src = images_for_hero.get(idx).cloned().unwrap_or_default();
                    view! {
                        <img src=src alt="Generated Flow image" class="flow-hero-img" />
                    }
                }}
            </div>

            <div class="flow-thumb-strip">
                {images_for_strip
                    .into_iter()
                    .enumerate()
                    .map(|(i, src)| {
                        view! {
                            <button
                                type="button"
                                class=move || if active_idx.get() == i { "flow-thumb-btn active" } else { "flow-thumb-btn" }
                                on:click=move |_| active_idx.set(i)
                            >
                                <img src=src alt=format!("Variation {}", i + 1) class="flow-thumb-img" />
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="flow-batch-prompts">
                <div class=move || if !expanded.get() && is_long { "prompt-collapse-wrap is-collapsed" } else { "prompt-collapse-wrap" }>
                    <div class="flow-prompt-line">
                        <span class="prompt-tag">"POS"</span>
                        <p class="prompt-text">{batch.prompt.clone()}</p>
                    </div>
                    <Show when=move || has_neg>
                        <div class="flow-prompt-line">
                            <span class="prompt-tag neg">"NEG"</span>
                            <p class="prompt-text neg">{batch.negative_prompt.clone()}</p>
                        </div>
                    </Show>
                </div>
                <Show when=move || is_long>
                    <button
                        type="button"
                        class="btn-show-toggle"
                        on:click=move |_| expanded.update(|v| *v = !*v)
                    >
                        {move || if expanded.get() { "Show less" } else { "Show full" }}
                    </button>
                </Show>

                <div class="flow-meta-footer">
                    <span class="flow-meta-chip">{meta_pill.clone()}</span>
                </div>
            </div>
        </article>
    }
}

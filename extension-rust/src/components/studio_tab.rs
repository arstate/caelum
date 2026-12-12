use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{DragEvent, HtmlAnchorElement, HtmlInputElement};

use crate::api::generate_for_image;
use crate::bridge::{copy_text, fetch_image_base64, scrape_images, storage_set};
use crate::components::morph_dropdown::{DropdownOption, MorphDropdown};
use crate::image_utils::{read_file_as_data_url, resize_to_jpeg_base64};
use crate::state::{
    compact_history_for_storage, ActiveTab, AppState, GenMode, HistoryEntry, PromptResult,
    QueueItem, SourceMode, HISTORY_STORAGE_KEY, MAX_HISTORY_ENTRIES,
};

#[derive(Deserialize)]
struct ScrapedImg {
    url: String,
    alt: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
}

const STYLE_PRESETS: &[DropdownOption] = &[
    DropdownOption { value: "Auto", label: "Auto (Match Reference)" },
    DropdownOption { value: "Photorealistic Editorial", label: "Photorealistic Editorial" },
    DropdownOption { value: "Cinematic Film Still", label: "Cinematic Film Still" },
    DropdownOption { value: "Minimalist Studio Product", label: "Minimalist Studio Product" },
    DropdownOption { value: "3D Octane Render", label: "3D Octane Render" },
    DropdownOption { value: "Architectural Photography", label: "Architectural Photography" },
    DropdownOption { value: "Documentary Street", label: "Documentary Street" },
    DropdownOption { value: "Fine Art Portrait", label: "Fine Art Portrait" },
];

const VARIATION_OPTIONS: &[DropdownOption] = &[
    DropdownOption { value: "None", label: "None" },
    DropdownOption { value: "Subtle Angle Shift", label: "Subtle Angle Shift" },
    DropdownOption { value: "Dramatic Reinterpretation", label: "Dramatic Reinterpretation" },
    DropdownOption { value: "Minimalist Clean", label: "Minimalist Clean" },
];

const LIGHTING_OPTIONS: &[DropdownOption] = &[
    DropdownOption { value: "Auto", label: "Auto" },
    DropdownOption { value: "Golden Hour Rim", label: "Golden Hour Rim" },
    DropdownOption { value: "Soft Studio Diffused", label: "Soft Studio Diffused" },
    DropdownOption { value: "High-Contrast Chiaroscuro", label: "High-Contrast Chiaroscuro" },
];

const LENS_OPTIONS: &[DropdownOption] = &[
    DropdownOption { value: "Auto", label: "Auto" },
    DropdownOption { value: "35mm f/1.8 Prime", label: "35mm f/1.8 Prime" },
    DropdownOption { value: "85mm f/1.4 Portrait", label: "85mm f/1.4 Portrait" },
    DropdownOption { value: "24mm Wide Architectural", label: "24mm Wide Architectural" },
    DropdownOption { value: "100mm Macro", label: "100mm Macro" },
];

fn format_now_short() -> String {
    let d = js_sys::Date::new_0();
    let h = d.get_hours();
    let m = d.get_minutes();
    format!("{:02}:{:02}", h, m)
}

fn extract_tags(alt: &str, style: &str) -> Vec<String> {
    let mut tags: Vec<String> = alt
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .map(|w| w.trim().to_lowercase())
        .filter(|w| w.len() >= 3)
        .take(8)
        .collect();
    if tags.is_empty() {
        tags.push("studio".to_string());
        tags.push("prompt".to_string());
    }
    let style_tag = style.split_whitespace().next().unwrap_or("editorial").to_lowercase();
    if !tags.contains(&style_tag) {
        tags.push(style_tag);
    }
    tags
}

fn persist_history(entries: &[HistoryEntry]) {
    let compacted = compact_history_for_storage(entries);
    let payload = serde_json::json!({
        HISTORY_STORAGE_KEY: compacted
    });
    if let Ok(json_str) = serde_json::to_string(&payload) {
        spawn_local(async move {
            let _ = storage_set(&json_str).await;
        });
    }
}

#[component]
pub fn StudioTab(state: AppState) -> impl IntoView {
    let show_enhance = RwSignal::new(false);
    let drag_over = RwSignal::new(false);
    let queue_fullscreen = RwSignal::new(false);
    let copied_id = RwSignal::new(Option::<String>::None);
    let file_input_ref = NodeRef::<leptos::html::Input>::new();

    let on_scrape = move |_| {
        if state.is_busy.get_untracked() {
            return;
        }
        state.is_busy.set(true);
        state.busy_source.set(Some("scan"));
        state.status_text.set("Scraping...".to_string());
        state.status_error.set(false);

        spawn_local(async move {
            match scrape_images().await {
                Ok(json_str) => {
                    let min_sz = state.min_image_size.get_untracked();
                    let parsed: Vec<ScrapedImg> = serde_json::from_str(&json_str).unwrap_or_default();
                    let items: Vec<QueueItem> = parsed
                        .into_iter()
                        .enumerate()
                        .filter(|(_, img)| {
                            let w = img.width.unwrap_or(0);
                            let h = img.height.unwrap_or(0);
                            w >= min_sz && h >= min_sz
                        })
                        .map(|(i, img)| QueueItem {
                            id: format!("scr-{}", i),
                            url: img.url,
                            alt: img.alt.unwrap_or_default(),
                            width: img.width.unwrap_or(0),
                            height: img.height.unwrap_or(0),
                            selected: i < 4,
                            is_upload: false,
                            base64_jpeg: None,
                        })
                        .collect();

                    let count = items.len();
                    state.queue.set(items);
                    state.status_text.set(format!("{} found", count));
                }
                Err(e) => {
                    state.status_text.set("Scrape error".to_string());
                    state.status_error.set(true);
                    state.notify(e, true);
                }
            }
            state.is_busy.set(false);
            state.busy_source.set(None);
        });
    };

    let handle_files = move |files: web_sys::FileList| {
        let len = files.length();
        if len == 0 {
            return;
        }
        state.is_busy.set(true);
        state.busy_source.set(Some("upload"));
        state.status_text.set("Processing...".to_string());

        spawn_local(async move {
            let mut added = 0usize;
            for i in 0..len {
                if let Some(file) = files.item(i) {
                    if let Ok(data_url) = read_file_as_data_url(&file).await {
                        if let Ok(b64_jpeg) = resize_to_jpeg_base64(&data_url).await {
                            let preview_url = format!("data:image/jpeg;base64,{}", b64_jpeg);
                            let item = QueueItem {
                                id: format!("upl-{}-{}", js_sys::Date::now() as u64, i),
                                url: preview_url,
                                alt: file.name(),
                                width: 0,
                                height: 0,
                                selected: true,
                                is_upload: true,
                                base64_jpeg: Some(b64_jpeg),
                            };
                            state.queue.update(|q| q.push(item));
                            added += 1;
                        }
                    }
                }
            }
            state.status_text.set(format!("{} added", added));
            state.is_busy.set(false);
            state.busy_source.set(None);
        });
    };

    let on_file_change = move |ev: web_sys::Event| {
        if let Some(input) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) {
            if let Some(files) = input.files() {
                handle_files(files);
            }
        }
    };

    let on_drop = move |ev: DragEvent| {
        ev.prevent_default();
        drag_over.set(false);
        if let Some(dt) = ev.data_transfer() {
            if let Some(files) = dt.files() {
                handle_files(files);
            }
        }
    };

    let on_generate = move |_| {
        if state.is_busy.get_untracked() {
            return;
        }
        let selected: Vec<QueueItem> = state
            .queue
            .get_untracked()
            .into_iter()
            .filter(|it| it.selected)
            .collect();

        if selected.is_empty() {
            state.notify("Select at least one image first", true);
            return;
        }

        state.is_busy.set(true);
        state.busy_source.set(Some("generate"));
        state.status_error.set(false);
        state.studio_saved_banner.set(false);

        spawn_local(async move {
            let provider = state.provider.get_untracked();
            let model = state.active_model();
            let keys = state.active_keys();
            let mode = state.gen_mode.get_untracked();
            let style = state.style_preset.get_untracked();
            let enhance = state.enhance.get_untracked();
            let save_meta = state.adobe_stock_meta.get_untracked();

            let total = selected.len();
            let mut new_results = Vec::new();
            let mut new_history = Vec::new();
            let now_ts = format_now_short();

            for (idx, item) in selected.into_iter().enumerate() {
                state.status_text.set(format!("{}/{}", idx + 1, total));
                let raw_b64_res = if let Some(ref b64) = item.base64_jpeg {
                    Ok(b64.clone())
                } else {
                    match fetch_image_base64(&item.url).await {
                        Ok(raw) => resize_to_jpeg_base64(&raw).await,
                        Err(e) => Err(e),
                    }
                };

                match raw_b64_res {
                    Ok(jpeg_b64) => {
                        match generate_for_image(
                            provider,
                            &model,
                            &keys,
                            &jpeg_b64,
                            mode,
                            &style,
                            &enhance,
                        )
                        .await
                        {
                            Ok((prompt, neg)) => {
                                let title = if item.alt.is_empty() {
                                    format!("Image {}", idx + 1)
                                } else {
                                    item.alt.clone()
                                };
                                let id = format!("res-{}-{}", js_sys::Date::now() as u64, idx);
                                new_results.push(PromptResult {
                                    id: id.clone(),
                                    thumb_url: item.url.clone(),
                                    title: title.clone(),
                                    prompt: prompt.clone(),
                                    negative_prompt: neg.clone(),
                                });

                                let source_label = if item.is_upload {
                                    "LOCAL UPLOAD".to_string()
                                } else if save_meta {
                                    "ADOBE STOCK ASSET".to_string()
                                } else {
                                    "WEB CAPTURE".to_string()
                                };

                                let tags = if save_meta {
                                    extract_tags(&title, &style)
                                } else {
                                    vec![style.to_lowercase()]
                                };

                                new_history.push(HistoryEntry {
                                    id,
                                    timestamp: now_ts.clone(),
                                    thumb_url: item.url,
                                    title,
                                    width: item.width,
                                    height: item.height,
                                    style: style.clone(),
                                    mode: mode.label().to_string(),
                                    prompt,
                                    negative_prompt: neg,
                                    source_label,
                                    tags,
                                });
                            }
                            Err(e) => {
                                state.status_error.set(true);
                                state.notify(e, true);
                            }
                        }
                    }
                    Err(e) => {
                        state.status_error.set(true);
                        state.notify(format!("Image {}: {}", idx + 1, e), true);
                    }
                }
            }

            let ok_count = new_results.len();
            if ok_count > 0 {
                state.results.set(new_results);
                state.history.update(|h| {
                    let mut combined = new_history;
                    combined.append(h);
                    combined.truncate(MAX_HISTORY_ENTRIES);
                    *h = combined;
                });
                persist_history(&state.history.get_untracked());
                state.studio_saved_banner.set(true);
                state.status_text.set(format!("{} ready", ok_count));
            } else {
                state.status_text.set("Failed".to_string());
            }
            state.is_busy.set(false);
            state.busy_source.set(None);
        });
    };

    let on_export_txt = move |_| {
        let res = state.results.get_untracked();
        if res.is_empty() {
            return;
        }
        let mut out = String::new();
        for (i, r) in res.iter().enumerate() {
            out.push_str(&format!(
                "=== {} ({}) ===\nPrompt: {}\nNegative Prompt: {}\n\n",
                i + 1,
                r.title,
                r.prompt,
                r.negative_prompt
            ));
        }
        if let Some(win) = web_sys::window() {
            if let Some(doc) = win.document() {
                let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(&out));
                if let Ok(blob) = web_sys::Blob::new_with_str_sequence(&parts) {
                    if let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) {
                        if let Ok(el) = doc.create_element("a") {
                            if let Ok(a) = el.dyn_into::<HtmlAnchorElement>() {
                                a.set_href(&url);
                                a.set_download("prompts.txt");
                                a.click();
                                let _ = web_sys::Url::revoke_object_url(&url);
                            }
                        }
                    }
                }
            }
        }
    };

    let has_queue = Memo::new(move |_| !state.queue.with(|q| q.is_empty()));
    let queue_count = Memo::new(move |_| state.queue.with(|q| q.len()));
    let queue_sel_count = Memo::new(move |_| state.queue.with(|q| q.iter().filter(|i| i.selected).count()));

    view! {
        <section class="tab-panel tab-panel-enter desktop-split">
            <aside class="desktop-left-rail">
                // Card 1: Minimal Source Capture
                <div class="surface-card glass-card">
                    <div class="segmented-well" role="tablist" aria-label="Source mode">
                        <button
                            type="button"
                            role="tab"
                            aria-selected=move || if state.source_mode.get() == SourceMode::Scrape { "true" } else { "false" }
                            class=move || if state.source_mode.get() == SourceMode::Scrape { "tactile seg-pill pill-active" } else { "tactile seg-pill" }
                            on:click=move |_| state.source_mode.set(SourceMode::Scrape)
                        >
                            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <circle cx="12" cy="12" r="10"></circle>
                                <path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"></path>
                                <path d="M2 12h20"></path>
                            </svg>
                            <span>"Scrape Page"</span>
                        </button>
                        <button
                            type="button"
                            role="tab"
                            aria-selected=move || if state.source_mode.get() == SourceMode::Upload { "true" } else { "false" }
                            class=move || if state.source_mode.get() == SourceMode::Upload { "tactile seg-pill pill-active" } else { "tactile seg-pill" }
                            on:click=move |_| state.source_mode.set(SourceMode::Upload)
                        >
                            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M12 13v8"></path>
                                <path d="M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"></path>
                                <path d="m8 17 4-4 4 4"></path>
                            </svg>
                            <span>"Upload File"</span>
                        </button>
                    </div>

                    {move || match state.source_mode.get() {
                        SourceMode::Scrape => view! {
                            <div class="source-stack">
                                <button
                                    type="button"
                                    class=move || if state.busy_source.get() == Some("scan") { "tactile shiny-btn btn-glow-glass btn-full is-loading" } else { "tactile shiny-btn btn-glow-glass btn-full" }
                                    disabled=move || state.is_busy.get()
                                    on:click=on_scrape
                                >
                                    <svg class="accent-icon" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                        <path d="M3 7V5a2 2 0 0 1 2-2h2"></path>
                                        <path d="M17 3h2a2 2 0 0 1 2 2v2"></path>
                                        <path d="M21 17v2a2 2 0 0 1-2 2h-2"></path>
                                        <path d="M7 21H5a2 2 0 0 1-2-2v-2"></path>
                                        <circle cx="12" cy="12" r="3"></circle>
                                        <path d="m16 16-1.9-1.9"></path>
                                    </svg>
                                    <span>{move || if state.busy_source.get() == Some("scan") { "Scanning..." } else { "Scan Active Tab Images" }}</span>
                                </button>

                                <label class="meta-toggle-pill">
                                    <span class="meta-toggle-left">
                                        <svg class="accent-icon" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                            <path d="M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z"></path>
                                            <circle cx="7.5" cy="7.5" r=".5" fill="currentColor"></circle>
                                        </svg>
                                        <span class="meta-toggle-title">"Adobe Stock Metadata"</span>
                                    </span>
                                    <span class="meta-toggle-right">
                                        <span class="mono-xs">"Tags + EXIF"</span>
                                        <input
                                            type="checkbox"
                                            class="pill-check"
                                            prop:checked=move || state.adobe_stock_meta.get()
                                            on:change=move |ev| {
                                                if let Some(inp) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) {
                                                    state.adobe_stock_meta.set(inp.checked());
                                                }
                                            }
                                        />
                                    </span>
                                </label>
                            </div>
                        }.into_any(),
                        SourceMode::Upload => view! {
                            <div
                                class=move || if drag_over.get() { "tactile dropzone drag-over" } else { "tactile dropzone" }
                                on:dragover=move |ev: DragEvent| {
                                    ev.prevent_default();
                                    drag_over.set(true);
                                }
                                on:dragleave=move |_| drag_over.set(false)
                                on:drop=on_drop
                                on:click=move |_| {
                                    if let Some(input) = file_input_ref.get() {
                                        input.click();
                                    }
                                }
                            >
                                <input
                                    type="file"
                                    accept="image/*"
                                    multiple=true
                                    style="display:none"
                                    node_ref=file_input_ref
                                    on:click=|ev| ev.stop_propagation()
                                    on:change=move |ev| {
                                        on_file_change(ev);
                                        if let Some(input) = file_input_ref.try_get_untracked().flatten() {
                                            input.set_value("");
                                        }
                                    }
                                />
                                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <rect x="3" y="3" width="18" height="18" rx="2" ry="2"></rect>
                                    <line x1="12" y1="8" x2="12" y2="16"></line>
                                    <line x1="8" y1="12" x2="16" y2="12"></line>
                                </svg>
                                <span class="dropzone-label">"Drop images or click to browse"</span>
                                <span class="dropzone-sub">"Auto-resized to max 1024px JPEG"</span>
                            </div>
                        }.into_any(),
                    }}
                </div>

                // Card 2: Visual Queue (with Fullscreen Overlay Backdrop)
                <div
                    id="queue-backdrop"
                    class=move || if queue_fullscreen.get() { "is-visible" } else { "" }
                    on:click=move |_| queue_fullscreen.set(false)
                    aria-hidden="true"
                ></div>

                {move || {
                    if !has_queue.get() {
                        view! {
                            <div class="surface-card glass-card">
                                <div class="empty-state">"No images in queue. Scan the active tab or upload files."</div>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <section
                                id="queue-card"
                                class=move || if queue_fullscreen.get() { "surface-card glass-card queue-fullscreen" } else { "surface-card glass-card" }
                                aria-label="Visual queue"
                            >
                                <div class="card-header">
                                    <div class="queue-title-wrap">
                                        <h2 class="card-title tabular-nums">{move || format!("Scraped {} images", queue_count.get())}</h2>
                                        <span class="queue-sub-meta tabular-nums">{move || format!("{}/{} selected for prompts", queue_sel_count.get(), queue_count.get())}</span>
                                    </div>
                                    <div class="header-btn-row">
                                        <button
                                            type="button"
                                            class="tactile btn-mini"
                                            on:click=move |_| {
                                                state.queue.update(|q| {
                                                    let all_sel = q.iter().all(|x| x.selected);
                                                    for x in q.iter_mut() {
                                                        x.selected = !all_sel;
                                                    }
                                                });
                                            }
                                        >"All"</button>
                                        <button
                                            type="button"
                                            class="tactile btn-mini"
                                            on:click=move |_| {
                                                queue_fullscreen.set(false);
                                                state.queue.set(Vec::new());
                                            }
                                        >"Clear"</button>
                                        <button
                                            type="button"
                                            aria-label="Fullscreen image picker"
                                            title="Fullscreen image picker"
                                            aria-expanded=move || if queue_fullscreen.get() { "true" } else { "false" }
                                            class="tactile btn-mini-icon"
                                            on:click=move |_| queue_fullscreen.update(|v| *v = !*v)
                                        >
                                            {move || if queue_fullscreen.get() {
                                                view! {
                                                    <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                        <polyline points="4 14 10 14 10 20"></polyline>
                                                        <polyline points="20 10 14 10 14 4"></polyline>
                                                        <line x1="14" y1="10" x2="21" y2="3"></line>
                                                        <line x1="3" y1="21" x2="10" y2="14"></line>
                                                    </svg>
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                        <polyline points="15 3 21 3 21 9"></polyline>
                                                        <polyline points="9 21 3 21 3 15"></polyline>
                                                        <line x1="21" y1="3" x2="14" y2="10"></line>
                                                        <line x1="3" y1="21" x2="10" y2="14"></line>
                                                    </svg>
                                                }.into_any()
                                            }}
                                        </button>
                                    </div>
                                </div>

                                <div class="queue-scroll-stage">
                                    <div id="queue-scroll-box" class="queue-scroll">
                                        <div class="queue-masonry">
                                            <For
                                                each=move || state.queue.get()
                                                key=|item| item.id.clone()
                                                let:item
                                            >
                                                {
                                                    let id = item.id.clone();
                                                    let id_sel = item.id.clone();
                                                    let id_badge = item.id.clone();
                                                    let is_sel = move || {
                                                        state.queue.try_with(|q| {
                                                            q.iter().any(|x| x.id == id_sel && x.selected)
                                                        }).unwrap_or(false)
                                                    };
                                                    let dims = if item.width > 0 {
                                                        format!("{}x{}", item.width, item.height)
                                                    } else {
                                                        "LOCAL".to_string()
                                                    };
                                                    let aspect_style = if item.width > 0 && item.height > 0 {
                                                        format!("aspect-ratio: {} / {};", item.width, item.height)
                                                    } else {
                                                        "aspect-ratio: 4 / 3;".to_string()
                                                    };
                                                    view! {
                                                        <button
                                                            type="button"
                                                            style=aspect_style
                                                            class=move || if is_sel() { "tactile queue-tile selected" } else { "tactile queue-tile" }
                                                            on:click=move |_| {
                                                                state.queue.update(|q| {
                                                                    if let Some(found) = q.iter_mut().find(|x| x.id == id) {
                                                                        found.selected = !found.selected;
                                                                    }
                                                                });
                                                            }
                                                        >
                                                            <img src=item.url loading="lazy" alt=item.alt />
                                                            <span class=move || {
                                                                let active = state.queue.try_with(|q| q.iter().any(|x| x.id == id_badge && x.selected)).unwrap_or(false);
                                                                if active { "check-badge visible" } else { "check-badge" }
                                                            }>
                                                                <svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                                    <polyline points="20 6 9 17 4 12"></polyline>
                                                                </svg>
                                                            </span>
                                                            <span class="queue-dim-pill tabular-nums">{dims}</span>
                                                        </button>
                                                    }
                                                }
                                            </For>
                                        </div>
                                    </div>
                                    <div class="queue-edge-blur queue-edge-blur-top" aria-hidden="true"></div>
                                    <div class="queue-edge-blur queue-edge-blur-bottom" aria-hidden="true"></div>
                                </div>

                                <div class="queue-bottom-bar">
                                    <span class="card-meta tabular-nums">{move || format!("Queue {}/{} selected", queue_sel_count.get(), queue_count.get())}</span>
                                    <button
                                        type="button"
                                        class="tactile btn-glow-primary btn-sm-pill queue-fs-only"
                                        on:click=move |_| queue_fullscreen.set(false)
                                    >
                                        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                            <polyline points="20 6 9 17 4 12"></polyline>
                                        </svg>
                                        <span>"Use Selected"</span>
                                    </button>
                                </div>
                            </section>
                        }.into_any()
                    }
                }}

                // Card 3: Generation Controls
                <section class="surface-card glass-card" aria-label="Generation controls">
                    <div class="controls-top-row">
                        <div class="field-group">
                            <span class="field-label">"MODE"</span>
                            <div class="segmented-well compact">
                                <button
                                    type="button"
                                    class=move || if state.gen_mode.get() == GenMode::Image { "tactile seg-pill pill-active" } else { "tactile seg-pill" }
                                    on:click=move |_| state.gen_mode.set(GenMode::Image)
                                >
                                    <span>"Image"</span>
                                </button>
                                <button
                                    type="button"
                                    class=move || if state.gen_mode.get() == GenMode::Footage { "tactile seg-pill pill-active" } else { "tactile seg-pill" }
                                    on:click=move |_| state.gen_mode.set(GenMode::Footage)
                                >
                                    <span>"Video"</span>
                                </button>
                            </div>
                        </div>

                        <div class="field-group">
                            <span class="field-label">"STYLE"</span>
                            <MorphDropdown
                                options=STYLE_PRESETS
                                value=state.style_preset.into()
                                on_change=Callback::new(move |val| state.style_preset.set(val))
                                aria_label="Style preset"
                            />
                        </div>
                    </div>

                    {move || show_enhance.get().then(|| view! {
                        <div class="enhance-box">
                            <div class="row-2">
                                <div class="field-group">
                                    <span class="field-label">"VARIATION"</span>
                                    <MorphDropdown
                                        options=VARIATION_OPTIONS
                                        value=Signal::derive(move || state.enhance.get().variation)
                                        on_change=Callback::new(move |v| state.enhance.update(|e| e.variation = v))
                                        compact=true
                                        aria_label="Variation"
                                    />
                                </div>
                                <div class="field-group">
                                    <span class="field-label">"LIGHTING"</span>
                                    <MorphDropdown
                                        options=LIGHTING_OPTIONS
                                        value=Signal::derive(move || state.enhance.get().lighting)
                                        on_change=Callback::new(move |v| state.enhance.update(|e| e.lighting = v))
                                        compact=true
                                        aria_label="Lighting"
                                    />
                                </div>
                            </div>

                            <div class="field-group">
                                <span class="field-label">"LENS / CAMERA"</span>
                                <MorphDropdown
                                    options=LENS_OPTIONS
                                    value=Signal::derive(move || state.enhance.get().lens)
                                    on_change=Callback::new(move |v| state.enhance.update(|e| e.lens = v))
                                    compact=true
                                    aria_label="Lens or camera"
                                />
                            </div>

                            <div class="field-group">
                                <label class="field-label">"NEGATIVE PROMPT"</label>
                                <textarea
                                    class="textarea textarea-mono"
                                    rows="2"
                                    placeholder="blurry, watermark, oversaturated, plastic skin"
                                    prop:value=move || state.enhance.get().custom_negative
                                    on:input=move |ev| {
                                        let v = event_target_value(&ev);
                                        state.enhance.update(|e| e.custom_negative = v);
                                    }
                                ></textarea>
                            </div>
                        </div>
                    })}

                    <div class="controls-action-row">
                        <button
                            type="button"
                            class="tactile btn-enhance"
                            on:click=move |_| show_enhance.update(|v| *v = !*v)
                        >
                            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <line x1="21" x2="14" y1="4" y2="4"></line>
                                <line x1="10" x2="3" y1="4" y2="4"></line>
                                <line x1="21" x2="12" y1="12" y2="12"></line>
                                <line x1="8" x2="3" y1="12" y2="12"></line>
                                <line x1="21" x2="16" y1="20" y2="20"></line>
                                <line x1="12" x2="3" y1="20" y2="20"></line>
                                <line x1="14" x2="14" y1="2" y2="6"></line>
                                <line x1="8" x2="8" y1="10" y2="14"></line>
                                <line x1="16" x2="16" y1="18" y2="22"></line>
                            </svg>
                            <span>{move || if show_enhance.get() { "Hide" } else { "Enhance" }}</span>
                        </button>

                        <button
                            type="button"
                            class=move || if state.busy_source.get() == Some("generate") { "tactile shiny-btn btn-glow-primary btn-generate is-loading" } else { "tactile shiny-btn btn-glow-primary btn-generate" }
                            disabled=move || state.is_busy.get()
                            on:click=on_generate
                        >
                            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"></path>
                                <path d="M20 3v4"></path>
                                <path d="M22 5h-4"></path>
                            </svg>
                            <span>{move || if state.busy_source.get() == Some("generate") { "Generating..." } else { "Generate Prompts" }}</span>
                        </button>
                    </div>
                </section>
            </aside>

            // Right Pane: Generated Results Stage
            <section class="desktop-right-stage" aria-label="Generated results stage">
                {move || {
                    let results = state.results.get();
                    if results.is_empty() {
                        view! {
                            <section class="surface-card glass-card desktop-empty-stage" aria-label="Empty results">
                                <div class="empty-icon-circle">
                                    <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                        <path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"></path>
                                        <path d="M20 3v4"></path>
                                        <path d="M22 5h-4"></path>
                                    </svg>
                                </div>
                                <h2 class="card-title">"Ready to extract prompts"</h2>
                                <p class="card-subcopy center">"Select images in the left queue, pick mode and style, then click Generate Prompts."</p>
                            </section>
                        }.into_any()
                    } else {
                        view! {
                            <section class="surface-card-glow glass-card" aria-label="Generated results">
                                <div class="card-header desktop-stage-header">
                                    <h2 class="card-title tabular-nums">{format!("Results ({})", results.len())}</h2>
                                    <button type="button" class="tactile btn-glow-glass btn-export" on:click=on_export_txt>
                                        <svg class="accent-icon" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
                                            <polyline points="7 10 12 15 17 10"></polyline>
                                            <line x1="12" y1="15" x2="12" y2="3"></line>
                                        </svg>
                                        <span>"Export .txt"</span>
                                    </button>
                                </div>

                                {move || state.studio_saved_banner.get().then(|| view! {
                                    <div class="history-saved-toast">
                                        <span class="saved-toast-text">"Saved to History"</span>
                                        <button
                                            type="button"
                                            class="saved-toast-link"
                                            on:click=move |_| state.active_tab.set(ActiveTab::History)
                                        >"View History"</button>
                                    </div>
                                })}

                                <div class="results-stack">
                                    {results.into_iter().map(|r| {
                                        let p_id = format!("{}-p", r.id);
                                        let n_id = format!("{}-n", r.id);
                                        let p_id_chk = p_id.clone();
                                        let n_id_chk = n_id.clone();
                                        let p_copy = r.prompt.clone();
                                        let n_copy = r.negative_prompt.clone();
                                        view! {
                                            <article class="result-card">
                                                <header class="result-head">
                                                    {(!r.thumb_url.is_empty()).then(|| view! {
                                                        <img class="result-thumb" src=r.thumb_url.clone() alt=r.title.clone() />
                                                    })}
                                                    <div class="result-title-col">
                                                        <h3 class="result-title">{r.title}</h3>
                                                    </div>
                                                </header>

                                                    <div class="prompt-block">
                                                        <div class="prompt-block-head">
                                                            <span class="prompt-tag">"PROMPT"</span>
                                                            <button
                                                                type="button"
                                                                class="tactile btn-copy"
                                                                on:click=move |_| {
                                                                    let txt = p_copy.clone();
                                                                    let key = p_id.clone();
                                                                    spawn_local(async move {
                                                                        let _ = copy_text(&txt).await;
                                                                        let _ = copied_id.try_set(Some(key));
                                                                        state.notify("Prompt copied", false);
                                                                    });
                                                                }
                                                            >
                                                                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                                    <rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect>
                                                                    <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path>
                                                                </svg>
                                                                <span>{move || if copied_id.try_get().flatten().as_deref() == Some(p_id_chk.as_str()) { "Copied" } else { "Copy" }}</span>
                                                            </button>
                                                        </div>
                                                        {
                                                            let expanded = RwSignal::new(false);
                                                            let needs_toggle = r.prompt.len() > 180;
                                                            view! {
                                                                <div class=move || if needs_toggle && !expanded.try_get().unwrap_or(false) { "prompt-collapse-wrap is-collapsed" } else { "prompt-collapse-wrap" }>
                                                                    <p class="prompt-text">{r.prompt}</p>
                                                                    {move || (needs_toggle && !expanded.try_get().unwrap_or(false)).then(|| view! {
                                                                        <div class="prompt-collapse-fade" aria-hidden="true"></div>
                                                                    })}
                                                                </div>
                                                                {needs_toggle.then(|| view! {
                                                                    <button
                                                                        type="button"
                                                                        class="tactile btn-show-toggle"
                                                                        on:click=move |_| { let _ = expanded.try_update(|v| *v = !*v); }
                                                                    >
                                                                        {move || if expanded.try_get().unwrap_or(false) { "Show less" } else { "Show more" }}
                                                                    </button>
                                                                })}
                                                            }
                                                        }
                                                    </div>

                                                    <div class="prompt-block">
                                                        <div class="prompt-block-head">
                                                            <span class="prompt-tag neg">"NEGATIVE PROMPT"</span>
                                                            <button
                                                                type="button"
                                                                class="tactile btn-copy"
                                                                on:click=move |_| {
                                                                    let txt = n_copy.clone();
                                                                    let key = n_id.clone();
                                                                    spawn_local(async move {
                                                                        let _ = copy_text(&txt).await;
                                                                        let _ = copied_id.try_set(Some(key));
                                                                        state.notify("Negative prompt copied", false);
                                                                    });
                                                                }
                                                            >
                                                                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                                    <rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect>
                                                                    <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path>
                                                                </svg>
                                                                <span>{move || if copied_id.try_get().flatten().as_deref() == Some(n_id_chk.as_str()) { "Copied" } else { "Copy" }}</span>
                                                            </button>
                                                        </div>
                                                        {
                                                            let expanded = RwSignal::new(false);
                                                            let needs_toggle = r.negative_prompt.len() > 140;
                                                            view! {
                                                                <div class=move || if needs_toggle && !expanded.try_get().unwrap_or(false) { "prompt-collapse-wrap is-collapsed" } else { "prompt-collapse-wrap" }>
                                                                    <p class="prompt-text neg">{r.negative_prompt}</p>
                                                                    {move || (needs_toggle && !expanded.try_get().unwrap_or(false)).then(|| view! {
                                                                        <div class="prompt-collapse-fade" aria-hidden="true"></div>
                                                                    })}
                                                                </div>
                                                                {needs_toggle.then(|| view! {
                                                                    <button
                                                                        type="button"
                                                                        class="tactile btn-show-toggle"
                                                                        on:click=move |_| { let _ = expanded.try_update(|v| *v = !*v); }
                                                                    >
                                                                        {move || if expanded.try_get().unwrap_or(false) { "Show less" } else { "Show more" }}
                                                                    </button>
                                                                })}
                                                            }
                                                        }
                                                    </div>
                                            </article>
                                        }
                                    }).collect_view()}
                                </div>
                            </section>
                        }.into_any()
                    }
                }}
            </section>
        </section>
    }
}

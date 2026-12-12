use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{DragEvent, HtmlInputElement};

use crate::bridge::{scrape_images, scrape_trends};
use crate::image_utils::{read_file_as_data_url, resize_to_jpeg_base64};
use crate::state::{AppState, TrendItem};

use super::graph_state::{CanvasNode, GraphStore, NodeKind, NodeStatus};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScrapedThumb {
    pub url: String,
    #[serde(default)]
    pub alt: String,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
}

/// Renders the node card body for the 4 Capture & Input nodes:
/// `ImageUpload`, `TabScrape`, `TrendsRadar`, `AssetsLibrary`.
#[component]
pub fn CaptureNodeBody(
    node: CanvasNode,
    store: GraphStore,
    state: AppState,
) -> impl IntoView {
    match node.kind {
        NodeKind::ImageUpload => view! {
            <ImageUploadBody node=node store=store state=state />
        }.into_any(),
        NodeKind::TabScrape => view! {
            <TabScrapeBody node=node store=store state=state />
        }.into_any(),
        NodeKind::TrendsRadar => view! {
            <TrendsRadarBody node=node store=store state=state />
        }.into_any(),
        NodeKind::AssetsLibrary => view! {
            <AssetsLibraryBody node=node store=store state=state />
        }.into_any(),
        _ => view! {
            <div style="font-size:11px;color:#94949E;">"Unsupported capture node."</div>
        }.into_any(),
    }
}

fn live_node_data(store: &GraphStore, node_id: &str) -> serde_json::Value {
    store
        .pages
        .get()
        .into_iter()
        .find(|p| p.id == store.active_page_id.get())
        .and_then(|p| p.nodes.into_iter().find(|n| n.id == node_id))
        .map(|n| n.data)
        .unwrap_or(serde_json::Value::Null)
}

fn apply_uploaded_file(
    file: web_sys::File,
    node_id: String,
    store: GraphStore,
    state: AppState,
) {
    let fname = file.name();
    store.set_node_status(
        &node_id,
        NodeStatus::Running,
        Some("Loading image...".to_string()),
        None,
    );
    spawn_local(async move {
        match read_file_as_data_url(&file).await {
            Ok(data_url) => match resize_to_jpeg_base64(&data_url).await {
                Ok(b64) => {
                    let preview = format!("data:image/jpeg;base64,{b64}");
                    store.update_node_data(
                        &node_id,
                        serde_json::json!({
                            "imageUrl": preview.clone(),
                            "fileName": fname,
                            "width": 1024,
                            "height": 1024,
                        }),
                    );
                    store.set_node_status(
                        &node_id,
                        NodeStatus::Success,
                        Some("1 image ready".to_string()),
                        Some(serde_json::json!({ "out_image": preview })),
                    );
                    state.notify("Image loaded into node", false);
                }
                Err(err) => {
                    store.set_node_status(&node_id, NodeStatus::Error, Some(err.clone()), None);
                    state.notify(err, true);
                }
            },
            Err(err) => {
                store.set_node_status(&node_id, NodeStatus::Error, Some(err.clone()), None);
                state.notify(err, true);
            }
        }
    });
}

#[component]
fn ImageUploadBody(
    node: CanvasNode,
    store: GraphStore,
    state: AppState,
) -> impl IntoView {
    let node_id = node.id.clone();
    let drag_over = RwSignal::new(false);
    let file_input_ref = NodeRef::<leptos::html::Input>::new();

    let nid_data = node_id.clone();
    let image_url = move || {
        live_node_data(&store, &nid_data)
            .get("imageUrl")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };

    let nid_name = node_id.clone();
    let file_label = move || {
        let d = live_node_data(&store, &nid_name);
        let fname = d
            .get("fileName")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if !fname.is_empty() {
            return fname;
        }
        let w = d.get("width").and_then(|v| v.as_u64()).unwrap_or(0);
        let h = d.get("height").and_then(|v| v.as_u64()).unwrap_or(0);
        if w > 0 && h > 0 {
            format!("{w}×{h}")
        } else {
            "Drop / Paste image".to_string()
        }
    };

    let nid_drop = node_id.clone();
    let on_drop = move |ev: DragEvent| {
        ev.prevent_default();
        ev.stop_propagation();
        drag_over.set(false);
        if let Some(dt) = ev.data_transfer() {
            if let Some(files) = dt.files() {
                if let Some(file) = files.item(0) {
                    apply_uploaded_file(file, nid_drop.clone(), store, state);
                }
            }
        }
    };

    let nid_file = node_id.clone();
    let on_file_change = move |ev: web_sys::Event| {
        if let Some(input) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) {
            if let Some(files) = input.files() {
                if let Some(file) = files.item(0) {
                    apply_uploaded_file(file, nid_file.clone(), store, state);
                }
            }
            input.set_value("");
        }
    };

    let nid_paste = node_id.clone();
    let on_paste_from_queue_or_clipboard = move |_| {
        let nid = nid_paste.clone();
        spawn_local(async move {
            let mut pasted_url: Option<String> = None;
            if let Some(win) = web_sys::window() {
                if let Ok(nav) = js_sys::Reflect::get(&win, &wasm_bindgen::JsValue::from_str("navigator")) {
                    if let Ok(clip) = js_sys::Reflect::get(&nav, &wasm_bindgen::JsValue::from_str("clipboard")) {
                        if let Ok(read_fn) = js_sys::Reflect::get(&clip, &wasm_bindgen::JsValue::from_str("readText")) {
                            if let Some(func) = read_fn.dyn_ref::<js_sys::Function>() {
                                if let Ok(promise_val) = func.call0(&clip) {
                                    if let Ok(promise) = promise_val.dyn_into::<js_sys::Promise>() {
                                        if let Ok(val) = wasm_bindgen_futures::JsFuture::from(promise).await {
                                            if let Some(txt) = val.as_string() {
                                                let trimmed = txt.trim().to_string();
                                                if trimmed.starts_with("data:image/")
                                                    || trimmed.starts_with("http://")
                                                    || trimmed.starts_with("https://")
                                                    || trimmed.starts_with("blob:")
                                                {
                                                    pasted_url = Some(trimmed);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if let Some(trimmed) = pasted_url {
                store.update_node_data(
                    &nid,
                    serde_json::json!({
                        "imageUrl": trimmed.clone(),
                        "fileName": "clipboard_ref.jpg",
                        "width": 1024,
                        "height": 1024,
                    }),
                );
                store.set_node_status(
                    &nid,
                    NodeStatus::Success,
                    Some("Pasted image ready".to_string()),
                    Some(serde_json::json!({ "out_image": trimmed })),
                );
                state.notify("Pasted image URL into node", false);
                return;
            }

            if let Some(first_q) = state.queue.get_untracked().into_iter().next() {
                store.update_node_data(
                    &nid,
                    serde_json::json!({
                        "imageUrl": first_q.url.clone(),
                        "fileName": if first_q.alt.is_empty() { "queue_ref.jpg".to_string() } else { first_q.alt },
                        "width": first_q.width.max(1024),
                        "height": first_q.height.max(1024),
                    }),
                );
                store.set_node_status(
                    &nid,
                    NodeStatus::Success,
                    Some("Loaded from Studio queue".to_string()),
                    Some(serde_json::json!({ "out_image": first_q.url })),
                );
                state.notify("Loaded image from Studio queue", false);
            } else {
                state.notify("Paste an image URL, press Ctrl/Cmd+V, or drop a file", true);
            }
        });
    };

    let nid_paste_ev = node_id.clone();
    let on_paste_event = move |ev: web_sys::Event| {
        if let Ok(ev) = ev.dyn_into::<web_sys::ClipboardEvent>() {
            if let Some(dt) = ev.clipboard_data() {
                if let Some(files) = dt.files() {
                    if let Some(file) = files.item(0) {
                        ev.prevent_default();
                        ev.stop_propagation();
                        apply_uploaded_file(file, nid_paste_ev.clone(), store, state);
                        return;
                    }
                }
                if let Ok(txt) = dt.get_data("text/plain") {
                    let trimmed = txt.trim().to_string();
                    if trimmed.starts_with("data:image/")
                        || trimmed.starts_with("http://")
                        || trimmed.starts_with("https://")
                        || trimmed.starts_with("blob:")
                    {
                        ev.prevent_default();
                        ev.stop_propagation();
                        store.update_node_data(
                            &nid_paste_ev,
                            serde_json::json!({
                                "imageUrl": trimmed.clone(),
                                "fileName": "clipboard_ref.jpg",
                                "width": 1024,
                                "height": 1024,
                            }),
                        );
                        store.set_node_status(
                            &nid_paste_ev,
                            NodeStatus::Success,
                            Some("Pasted image ready".to_string()),
                            Some(serde_json::json!({ "out_image": trimmed })),
                        );
                        state.notify("Pasted image URL into node", false);
                    }
                }
            }
        }
    };

    view! {
        <div
            tabindex="0"
            style="display:flex;flex-direction:column;gap:8px;outline:none;"
            on:paste=on_paste_event
            on:dragover=move |ev: DragEvent| {
                ev.prevent_default();
                ev.stop_propagation();
                drag_over.set(true);
            }
            on:dragleave=move |_| drag_over.set(false)
            on:drop=on_drop
        >
            <input
                node_ref=file_input_ref
                type="file"
                accept="image/*"
                style="display:none;"
                on:click=move |ev| ev.stop_propagation()
                on:change=on_file_change
            />

            <div
                style=move || {
                    let border = if drag_over.get() { "#3B82F6" } else { "#2E2E34" };
                    format!(
                        "height:112px;border-radius:10px;overflow:hidden;background-color:#161618;border:1px solid {border};display:flex;align-items:center;justify-content:center;cursor:pointer;"
                    )
                }
                on:click=move |ev| {
                    ev.stop_propagation();
                    if let Some(el) = file_input_ref.get() {
                        el.click();
                    }
                }
            >
                {move || {
                    let url = image_url();
                    if url.is_empty() {
                        view! {
                            <div style="display:flex;flex-direction:column;align-items:center;gap:4px;color:#94949E;font-size:10px;text-align:center;padding:8px;">
                                <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
                                    <polyline points="17 8 12 3 7 8"></polyline>
                                    <line x1="12" x2="12" y1="3" y2="15"></line>
                                </svg>
                                <span>"Drop image or click to pick"</span>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <img
                                src=url
                                alt="Uploaded reference"
                                style="width:100%;height:100%;object-fit:cover;display:block;"
                            />
                        }.into_any()
                    }
                }}
            </div>

            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;font-size:10px;">
                <span style="font-family:var(--font-mono);color:#94949E;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:124px;">
                    {file_label}
                </span>
                <div style="display:flex;align-items:center;gap:4px;">
                    <button
                        type="button"
                        style="padding:3px 7px;border-radius:6px;background-color:#27272C;border:1px solid #34343B;color:#D4D4D8;font-size:10px;font-weight:500;cursor:pointer;"
                        on:click=move |ev| {
                            ev.stop_propagation();
                            on_paste_from_queue_or_clipboard(ev);
                        }
                    >
                        "Paste"
                    </button>
                    <button
                        type="button"
                        style="padding:3px 7px;border-radius:6px;background-color:#27272C;border:1px solid #34343B;color:#F4F4F5;font-size:10px;font-weight:500;cursor:pointer;"
                        on:click=move |ev| {
                            ev.stop_propagation();
                            if let Some(el) = file_input_ref.get() {
                                el.click();
                            }
                        }
                    >
                        "Replace"
                    </button>
                </div>
            </div>
        </div>
    }
}

#[component]
fn TabScrapeBody(
    node: CanvasNode,
    store: GraphStore,
    state: AppState,
) -> impl IntoView {
    let node_id = node.id.clone();
    let busy = RwSignal::new(false);

    let nid_thumbs = node_id.clone();
    let scraped_list = move || -> Vec<ScrapedThumb> {
        let d = live_node_data(&store, &nid_thumbs);
        d.get("scraped")
            .and_then(|v| serde_json::from_value::<Vec<ScrapedThumb>>(v.clone()).ok())
            .unwrap_or_default()
    };

    let nid_sel = node_id.clone();
    let selected_urls = move || -> Vec<String> {
        let d = live_node_data(&store, &nid_sel);
        d.get("selectedUrls")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };

    let nid_url = node_id.clone();
    let tab_url_label = move || {
        let u = live_node_data(&store, &nid_url)
            .get("tabUrl")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if u.is_empty() {
            "active tab · scrapeImages".to_string()
        } else {
            u
        }
    };

    let nid_auto_frame = node_id.clone();
    let auto_frame_enabled = move || {
        live_node_data(&store, &nid_auto_frame)
            .get("autoFrame")
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    };

    let nid_toggle_af = node_id.clone();
    let nid_group_btn = node_id.clone();
    let group_in_frame = move |nid: &str| {
        let d = live_node_data(&store, nid);
        let scraped: Vec<ScrapedThumb> = d
            .get("scraped")
            .and_then(|v| serde_json::from_value::<Vec<ScrapedThumb>>(v.clone()).ok())
            .unwrap_or_default();
        let sel: Vec<String> = d
            .get("selectedUrls")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        let pairs: Vec<(String, String)> = if !sel.is_empty() {
            sel.into_iter()
                .map(|u| {
                    let alt = scraped
                        .iter()
                        .find(|t| t.url == u)
                        .map(|t| t.alt.clone())
                        .unwrap_or_default();
                    (u, alt)
                })
                .collect()
        } else {
            scraped.into_iter().take(48).map(|t| (t.url, t.alt)).collect()
        };
        if pairs.is_empty() {
            state.notify("No scraped images to group in frame", true);
            return;
        }
        let (ax, ay) = store
            .active_nodes()
            .into_iter()
            .find(|n| n.id == nid)
            .map(|n| (n.x + n.width + 48.0, n.y))
            .unwrap_or((360.0, 120.0));
        let count = pairs.len();
        store.spawn_images_in_frame("Scraped Images", pairs, ax, ay);
        state.notify(format!("Grouped {count} scraped image(s) into Frame"), false);
    };

    let nid_scan = node_id.clone();
    let run_scrape = Callback::new(move |_| {
        if busy.get_untracked() {
            return;
        }
        let nid = nid_scan.clone();
        busy.set(true);
        store.set_node_status(&nid, NodeStatus::Running, Some("Scraping tab...".to_string()), None);
        spawn_local(async move {
            match scrape_images().await {
                Ok(raw) => {
                    let min_sz = state.min_image_size.get_untracked();
                    let parsed: Vec<ScrapedThumb> = serde_json::from_str(&raw).unwrap_or_default();
                    let filtered: Vec<ScrapedThumb> = parsed
                        .into_iter()
                        .filter(|t| (t.width == 0 && t.height == 0) || (t.width >= min_sz && t.height >= min_sz))
                        .take(48)
                        .collect();
                    let sel: Vec<String> = filtered.iter().take(4).map(|t| t.url.clone()).collect();
                    let count = filtered.len();
                    let auto_frame = live_node_data(&store, &nid)
                        .get("autoFrame")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(true);
                    store.update_node_data(
                        &nid,
                        serde_json::json!({
                            "tabUrl": "active-tab://scraped",
                            "scraped": filtered.clone(),
                            "selectedUrls": sel.clone(),
                        }),
                    );
                    if count == 0 {
                        store.set_node_status(&nid, NodeStatus::Error, Some("0 images found".to_string()), None);
                        state.notify("No images scraped from active tab", true);
                    } else {
                        store.set_node_status(
                            &nid,
                            NodeStatus::Success,
                            Some(format!("{} / {} selected", sel.len(), count)),
                            Some(serde_json::json!({ "out_image": sel })),
                        );
                        if auto_frame {
                            let pairs: Vec<(String, String)> =
                                filtered.into_iter().map(|t| (t.url, t.alt)).collect();
                            let (ax, ay) = store
                                .active_nodes()
                                .into_iter()
                                .find(|n| n.id == nid)
                                .map(|n| (n.x + n.width + 48.0, n.y))
                                .unwrap_or((360.0, 120.0));
                            store.spawn_images_in_frame("Scraped Images", pairs, ax, ay);
                        }
                    }
                }
                Err(err) => {
                    store.set_node_status(&nid, NodeStatus::Error, Some(err.clone()), None);
                    state.notify(err, true);
                }
            }
            busy.set(false);
        });
    });

    let nid_all = node_id.clone();
    let select_all = move |_| {
        let all_urls: Vec<String> = live_node_data(&store, &nid_all)
            .get("scraped")
            .and_then(|v| serde_json::from_value::<Vec<ScrapedThumb>>(v.clone()).ok())
            .unwrap_or_default()
            .into_iter()
            .take(48)
            .map(|t| t.url)
            .collect();
        let n = all_urls.len();
        store.update_node_data(&nid_all, serde_json::json!({ "selectedUrls": all_urls.clone() }));
        store.set_node_status(
            &nid_all,
            if n > 0 { NodeStatus::Success } else { NodeStatus::Idle },
            Some(format!("{n} / {n} selected")),
            Some(serde_json::json!({ "out_image": all_urls })),
        );
    };

    let nid_clear = node_id.clone();
    let clear_sel = move |_| {
        store.update_node_data(&nid_clear, serde_json::json!({ "selectedUrls": [] }));
        store.set_node_status(
            &nid_clear,
            NodeStatus::Idle,
            None,
            Some(serde_json::json!({ "out_image": [] })),
        );
    };

    view! {
        <div style="display:flex;flex-direction:column;gap:8px;">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;">
                <span style="font-size:10px;font-family:var(--font-mono);color:#94949E;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:110px;">
                    {tab_url_label}
                </span>
                <div style="display:flex;align-items:center;gap:4px;">
                    <button
                        type="button"
                        title="Auto-spawn scraped images into a FrameGroup"
                        style=move || {
                            if auto_frame_enabled() {
                                "padding:2px 6px;border-radius:5px;background-color:#172536;border:1px solid #38BDF8;color:#38BDF8;font-size:9px;font-weight:600;cursor:pointer;"
                            } else {
                                "padding:2px 6px;border-radius:5px;background-color:#26262C;border:1px solid #34343B;color:#94949E;font-size:9px;cursor:pointer;"
                            }
                        }
                        on:click=move |ev| {
                            ev.stop_propagation();
                            let next = !live_node_data(&store, &nid_toggle_af)
                                .get("autoFrame")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(true);
                            store.update_node_data(&nid_toggle_af, serde_json::json!({ "autoFrame": next }));
                        }
                    >
                        "Auto-Frame"
                    </button>
                    <button
                        type="button"
                        style="padding:2px 6px;border-radius:5px;background-color:#26262C;border:1px solid #34343B;color:#D4D4D8;font-size:10px;cursor:pointer;"
                        on:click=move |ev| {
                            ev.stop_propagation();
                            select_all(ev);
                        }
                    >
                        "All"
                    </button>
                    <button
                        type="button"
                        style="padding:2px 6px;border-radius:5px;background-color:#26262C;border:1px solid #34343B;color:#94949E;font-size:10px;cursor:pointer;"
                        on:click=move |ev| {
                            ev.stop_propagation();
                            clear_sel(ev);
                        }
                    >
                        "Clear"
                    </button>
                </div>
            </div>

            {move || {
                let items = scraped_list();
                let sel = selected_urls();
                if items.is_empty() {
                    view! {
                        <button
                            type="button"
                            disabled=move || busy.get()
                            style="height:88px;border-radius:10px;background-color:#161618;border:1px dashed #34343B;color:#38BDF8;font-size:11px;font-weight:500;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:4px;cursor:pointer;"
                            on:click=move |ev| {
                                ev.stop_propagation();
                                run_scrape.run(());
                            }
                        >
                            <span>{move || if busy.get() { "Scanning Active Tab..." } else { "Scan Active Tab (up to 48)" }}</span>
                            <span style="font-size:10px;color:#94949E;">"scrapeImages"</span>
                        </button>
                    }.into_any()
                } else {
                    let visible: Vec<ScrapedThumb> = items.into_iter().take(48).collect();
                    let total = visible.len();
                    let sel_count = sel.len();
                    let nid_gf = nid_group_btn.clone();
                    view! {
                        <div style="display:flex;flex-direction:column;gap:8px;">
                            <div
                                style="max-height:192px;overflow-y:auto;padding-right:2px;"
                                on:wheel=|ev| ev.stop_propagation()
                                on:mousedown=|ev| ev.stop_propagation()
                            >
                                <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:6px;">
                                    {visible.into_iter().map(|thumb| {
                                        let t_url = thumb.url.clone();
                                        let t_url_click = thumb.url.clone();
                                        let is_selected = sel.contains(&t_url);
                                        let nid_toggle = node_id.clone();
                                        let thumb_style = if is_selected {
                                            "height:48px;width:100%;object-fit:cover;border-radius:6px;border:2px solid #3B82F6;display:block;cursor:pointer;"
                                        } else {
                                            "height:48px;width:100%;object-fit:cover;border-radius:6px;border:1px solid #2E2E34;opacity:0.58;display:block;cursor:pointer;"
                                        };
                                        view! {
                                            <img
                                                src=thumb.url
                                                alt=thumb.alt
                                                referrerpolicy="no-referrer"
                                                style=thumb_style
                                                on:click=move |ev| {
                                                    ev.stop_propagation();
                                                    let mut next_sel = live_node_data(&store, &nid_toggle)
                                                        .get("selectedUrls")
                                                        .and_then(|v| v.as_array())
                                                        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect::<Vec<_>>())
                                                        .unwrap_or_default();
                                                    if let Some(pos) = next_sel.iter().position(|u| u == &t_url_click) {
                                                        next_sel.remove(pos);
                                                    } else {
                                                        next_sel.push(t_url_click.clone());
                                                    }
                                                    let n = next_sel.len();
                                                    store.update_node_data(&nid_toggle, serde_json::json!({ "selectedUrls": next_sel.clone() }));
                                                    store.set_node_status(
                                                        &nid_toggle,
                                                        if n > 0 { NodeStatus::Success } else { NodeStatus::Idle },
                                                        Some(format!("{n} selected")),
                                                        Some(serde_json::json!({ "out_image": next_sel })),
                                                    );
                                                }
                                            />
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;font-size:10px;">
                                <span style="font-family:var(--font-mono);color:#38BDF8;">
                                    {format!("{sel_count} / {total} selected")}
                                </span>
                                <div style="display:flex;align-items:center;gap:6px;">
                                    <button
                                        type="button"
                                        style="padding:2px 6px;border-radius:5px;background-color:#26262C;border:1px solid #34343B;color:#E4E4E7;font-size:10px;cursor:pointer;"
                                        on:click=move |ev| {
                                            ev.stop_propagation();
                                            group_in_frame(&nid_gf);
                                        }
                                    >
                                        "Group in Frame"
                                    </button>
                                    <button
                                        type="button"
                                        style="background:none;border:none;padding:0;color:#94949E;font-size:10px;cursor:pointer;"
                                        on:click=move |ev| {
                                            ev.stop_propagation();
                                            run_scrape.run(());
                                        }
                                    >
                                        {move || if busy.get() { "Scanning..." } else { "Rescan" }}
                                    </button>
                                </div>
                            </div>
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}

#[component]
fn TrendsRadarBody(
    node: CanvasNode,
    store: GraphStore,
    state: AppState,
) -> impl IntoView {
    let node_id = node.id.clone();
    let busy = RwSignal::new(false);

    let nid_src = node_id.clone();
    let active_source = Memo::new(move |_| {
        live_node_data(&store, &nid_src)
            .get("source")
            .and_then(|v| v.as_str())
            .unwrap_or("adobe_stock")
            .to_string()
    });

    let nid_items = node_id.clone();
    let trend_items = Memo::new(move |_| -> Vec<TrendItem> {
        live_node_data(&store, &nid_items)
            .get("items")
            .and_then(|v| serde_json::from_value::<Vec<TrendItem>>(v.clone()).ok())
            .unwrap_or_default()
    });

    let nid_terms = node_id.clone();
    let selected_terms = Memo::new(move |_| -> Vec<String> {
        live_node_data(&store, &nid_terms)
            .get("selectedTerms")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
            .unwrap_or_default()
    });

    let nid_thumbs = node_id.clone();
    let selected_thumbs = Memo::new(move |_| -> Vec<String> {
        live_node_data(&store, &nid_thumbs)
            .get("selectedThumbs")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
            .unwrap_or_default()
    });

    let nid_query = node_id.clone();
    let query_val = Memo::new(move |_| {
        live_node_data(&store, &nid_query)
            .get("query")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    });

    let nid_af = node_id.clone();
    let auto_frame_enabled = move || {
        live_node_data(&store, &nid_af)
            .get("autoFrame")
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    };

    let group_trends_in_frame = move |nid: &str| {
        let d = live_node_data(&store, nid);
        let items: Vec<TrendItem> = d
            .get("items")
            .and_then(|v| serde_json::from_value::<Vec<TrendItem>>(v.clone()).ok())
            .unwrap_or_default();
        let sel_thumbs: Vec<String> = d
            .get("selectedThumbs")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        let pairs: Vec<(String, String)> = if !sel_thumbs.is_empty() {
            sel_thumbs
                .into_iter()
                .map(|u| {
                    let term = items
                        .iter()
                        .find(|i| i.thumb_url == u)
                        .map(|i| i.term.clone())
                        .unwrap_or_default();
                    (u, term)
                })
                .collect()
        } else {
            items
                .into_iter()
                .filter(|i| !i.thumb_url.is_empty())
                .take(20)
                .map(|i| (i.thumb_url, i.term))
                .collect()
        };
        if pairs.is_empty() {
            state.notify("No trend thumbnails to group in frame", true);
            return;
        }
        let (ax, ay) = store
            .active_nodes()
            .into_iter()
            .find(|n| n.id == nid)
            .map(|n| (n.x + n.width + 48.0, n.y))
            .unwrap_or((360.0, 120.0));
        let count = pairs.len();
        store.spawn_images_in_frame("Trends Radar", pairs, ax, ay);
        state.notify(format!("Grouped {count} trend image(s) into Frame"), false);
    };

    let nid_refresh = node_id.clone();
    let run_refresh = Callback::new(move |_| {
        if busy.get_untracked() {
            return;
        }
        let nid = nid_refresh.clone();
        busy.set(true);
        store.set_node_status(&nid, NodeStatus::Running, Some("Fetching trends...".to_string()), None);

        let d = live_node_data(&store, &nid);
        let source = d.get("source").and_then(|v| v.as_str()).unwrap_or("adobe_stock").to_string();
        let query = d.get("query").and_then(|v| v.as_str()).unwrap_or("").to_string();

        spawn_local(async move {
            let opts = serde_json::json!({
                "platform": source,
                "region": "global",
                "assetType": "all",
                "sortBy": "downloads",
                "limit": 20,
                "keyword": query,
                "keepOpen": false,
            });
            match scrape_trends(&opts.to_string()).await {
                Ok(raw) => {
                    let items: Vec<TrendItem> = serde_json::from_str(&raw).unwrap_or_default();
                    let terms: Vec<String> = items.iter().take(12).map(|i| i.term.clone()).collect();
                    let thumbs: Vec<String> = items
                        .iter()
                        .filter(|i| !i.thumb_url.is_empty())
                        .take(20)
                        .map(|i| i.thumb_url.clone())
                        .collect();
                    let auto_frame = live_node_data(&store, &nid)
                        .get("autoFrame")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(true);
                    let count = items.len();
                    store.update_node_data(
                        &nid,
                        serde_json::json!({
                            "items": items.clone(),
                            "selectedTerms": terms.clone(),
                            "selectedThumbs": thumbs.clone(),
                        }),
                    );
                    if count == 0 {
                        store.set_node_status(&nid, NodeStatus::Error, Some("No trends found".to_string()), None);
                    } else {
                        store.set_node_status(
                            &nid,
                            NodeStatus::Success,
                            Some(format!("{count} live trends")),
                            Some(serde_json::json!({
                                "out_text": terms.join(", "),
                                "out_image": thumbs.clone(),
                            })),
                        );
                        if auto_frame && !thumbs.is_empty() {
                            let pairs: Vec<(String, String)> = items
                                .into_iter()
                                .filter(|i| !i.thumb_url.is_empty())
                                .take(20)
                                .map(|i| (i.thumb_url, i.term))
                                .collect();
                            let (ax, ay) = store
                                .active_nodes()
                                .into_iter()
                                .find(|n| n.id == nid)
                                .map(|n| (n.x + n.width + 48.0, n.y))
                                .unwrap_or((360.0, 120.0));
                            store.spawn_images_in_frame("Trends Radar", pairs, ax, ay);
                        }
                    }
                }
                Err(err) => {
                    store.set_node_status(&nid, NodeStatus::Error, Some(err.clone()), None);
                    state.notify(err, true);
                }
            }
            busy.set(false);
        });
    });

    let nid_set_src1 = node_id.clone();
    let nid_set_src2 = node_id.clone();
    let nid_q_input = node_id.clone();
    let nid_toggle_af = node_id.clone();
    let nid_thumbs_all = node_id.clone();
    let nid_thumbs_clear = node_id.clone();
    let nid_group_trends = node_id.clone();
    let nid_pill_base = node_id.clone();
    let nid_thumb_base = node_id.clone();

    view! {
        <div style="display:flex;flex-direction:column;gap:8px;">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;">
                <span style="padding:2px 6px;border-radius:4px;background-color:#2A1D12;border:1px solid #FF7A1A;color:#FF7A1A;font-size:9px;font-weight:600;">
                    "Live"
                </span>
                <div style="display:flex;align-items:center;gap:4px;">
                    <button
                        type="button"
                        title="Auto-spawn trend thumbnails into a FrameGroup"
                        style=move || {
                            if auto_frame_enabled() {
                                "padding:2px 6px;border-radius:5px;background-color:#2A1D12;border:1px solid #FF7A1A;color:#FF7A1A;font-size:9px;font-weight:600;cursor:pointer;"
                            } else {
                                "padding:2px 6px;border-radius:5px;background-color:#26262C;border:1px solid #34343B;color:#94949E;font-size:9px;cursor:pointer;"
                            }
                        }
                        on:click=move |ev| {
                            ev.stop_propagation();
                            let next = !live_node_data(&store, &nid_toggle_af)
                                .get("autoFrame")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(true);
                            store.update_node_data(&nid_toggle_af, serde_json::json!({ "autoFrame": next }));
                        }
                    >
                        "Auto-Frame"
                    </button>
                    <button
                        type="button"
                        disabled=move || busy.get()
                        style="padding:2px 8px;border-radius:6px;background-color:#26262C;border:1px solid #34343B;color:#FF7A1A;font-size:10px;font-weight:600;cursor:pointer;"
                        on:click=move |ev| {
                            ev.stop_propagation();
                            run_refresh.run(());
                        }
                    >
                        {move || if busy.get() { "Fetching..." } else { "Refresh" }}
                    </button>
                </div>
            </div>

            // Keyword Query Input + Refresh
            <div
                style="display:flex;align-items:center;gap:4px;"
                on:mousedown=|ev| ev.stop_propagation()
            >
                <input
                    type="text"
                    class="node-input-field"
                    style="flex:1;min-width:0;height:26px;padding:0 8px;font-size:10px;background-color:#151517;border:1px solid #2C2C32;border-radius:6px;color:#F4F4F5;"
                    placeholder="Keyword query (e.g. minimalist watch)..."
                    prop:value=move || query_val.get()
                    on:input=move |ev| {
                        let val = event_target_value(&ev);
                        store.update_node_data(&nid_q_input, serde_json::json!({ "query": val }));
                    }
                    on:keydown=move |ev: web_sys::KeyboardEvent| {
                        if ev.key() == "Enter" {
                            ev.prevent_default();
                            run_refresh.run(());
                        }
                    }
                />
            </div>

            // Segmented Toggle: Adobe Stock | Shutterstock
            <div style="display:flex;align-items:center;gap:4px;padding:2px;border-radius:8px;background-color:#151517;border:1px solid #2C2C32;">
                <button
                    type="button"
                    style=move || {
                        if active_source.get() == "adobe_stock" {
                            "flex:1;padding:4px 0;border-radius:6px;background-color:#28282E;border:none;font-size:10px;font-weight:600;color:#F4F4F5;cursor:pointer;"
                        } else {
                            "flex:1;padding:4px 0;border-radius:6px;background-color:transparent;border:none;font-size:10px;font-weight:500;color:#94949E;cursor:pointer;"
                        }
                    }
                    on:click=move |ev| {
                        ev.stop_propagation();
                        store.update_node_data(&nid_set_src1, serde_json::json!({ "source": "adobe_stock" }));
                    }
                >
                    "Adobe Stock"
                </button>
                <button
                    type="button"
                    style=move || {
                        if active_source.get() == "shutterstock" {
                            "flex:1;padding:4px 0;border-radius:6px;background-color:#28282E;border:none;font-size:10px;font-weight:600;color:#F4F4F5;cursor:pointer;"
                        } else {
                            "flex:1;padding:4px 0;border-radius:6px;background-color:transparent;border:none;font-size:10px;font-weight:500;color:#94949E;cursor:pointer;"
                        }
                    }
                    on:click=move |ev| {
                        ev.stop_propagation();
                        store.update_node_data(&nid_set_src2, serde_json::json!({ "source": "shutterstock" }));
                    }
                >
                    "Shutterstock"
                </button>
            </div>

            // Clickable Keyword Pills (up to 12, scrollable/wrapped)
            <div
                style="display:flex;flex-wrap:wrap;gap:4px;max-height:76px;overflow-y:auto;"
                on:wheel=|ev| ev.stop_propagation()
                on:mousedown=|ev| ev.stop_propagation()
            >
                {move || {
                    let items = trend_items.get();
                    let sel = selected_terms.get();
                    let terms: Vec<String> = if items.is_empty() {
                        vec!["Brushed Titanium".to_string(), "Warm Caustics".to_string()]
                    } else {
                        items.iter().take(12).map(|i| i.term.clone()).collect()
                    };
                    terms
                        .into_iter()
                        .map(|term| {
                            let is_sel = sel.contains(&term);
                            let t_click = term.clone();
                            let nid_pill = nid_pill_base.clone();
                            let style = if is_sel {
                                "padding:2px 8px;border-radius:9999px;background-color:#2A1D12;border:1px solid #FF7A1A;font-size:10px;color:#FF7A1A;cursor:pointer;"
                            } else {
                                "padding:2px 8px;border-radius:9999px;background-color:#26262C;border:1px solid #34343B;font-size:10px;color:#E4E4E7;cursor:pointer;"
                            };
                            view! {
                                <button
                                    type="button"
                                    style=style
                                    on:click=move |ev| {
                                        ev.stop_propagation();
                                        let mut cur = live_node_data(&store, &nid_pill)
                                            .get("selectedTerms")
                                            .and_then(|v| v.as_array())
                                            .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect::<Vec<_>>())
                                            .unwrap_or_default();
                                        if let Some(pos) = cur.iter().position(|x| x == &t_click) {
                                            cur.remove(pos);
                                        } else {
                                            cur.push(t_click.clone());
                                        }
                                        let thumbs = live_node_data(&store, &nid_pill)
                                            .get("selectedThumbs")
                                            .cloned()
                                            .unwrap_or_else(|| serde_json::json!([]));
                                        let joined = cur.join(", ");
                                        store.update_node_data(&nid_pill, serde_json::json!({ "selectedTerms": cur }));
                                        store.set_node_status(
                                            &nid_pill,
                                            NodeStatus::Success,
                                            Some("Tags updated".to_string()),
                                            Some(serde_json::json!({
                                                "out_text": joined,
                                                "out_image": thumbs,
                                            })),
                                        );
                                    }
                                >
                                    {term}
                                </button>
                            }
                        })
                        .collect_view()
                }}
            </div>

            // 3-Column Scrollable Trend Reference Thumbnails (up to 20)
            <div
                style="max-height:176px;overflow-y:auto;padding-right:2px;"
                on:wheel=|ev| ev.stop_propagation()
                on:mousedown=|ev| ev.stop_propagation()
            >
                <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:6px;">
                    {move || {
                        let thumbs: Vec<TrendItem> = trend_items.get()
                            .into_iter()
                            .filter(|i| !i.thumb_url.is_empty())
                            .take(20)
                            .collect();
                        let sel_t = selected_thumbs.get();
                        if thumbs.is_empty() {
                            view! {
                                <div style="grid-column:span 3;height:48px;border-radius:7px;background-color:#161618;border:1px solid #2C2C32;display:flex;align-items:center;justify-content:center;font-size:10px;color:#94949E;">
                                    "Click Refresh for trend thumbnails"
                                </div>
                            }.into_any()
                        } else {
                            thumbs
                                .into_iter()
                                .map(|item| {
                                    let t_url = item.thumb_url.clone();
                                    let t_click = item.thumb_url.clone();
                                    let is_sel = sel_t.contains(&t_url);
                                    let nid_t = nid_thumb_base.clone();
                                    let style = if is_sel {
                                        "height:48px;width:100%;object-fit:cover;border-radius:7px;border:2px solid #FF7A1A;display:block;cursor:pointer;"
                                    } else {
                                        "height:48px;width:100%;object-fit:cover;border-radius:7px;border:1px solid #2E2E34;opacity:0.58;display:block;cursor:pointer;"
                                    };
                                    view! {
                                        <img
                                            src=item.thumb_url
                                            alt=item.term
                                            referrerpolicy="no-referrer"
                                            style=style
                                            on:click=move |ev| {
                                                ev.stop_propagation();
                                                let d = live_node_data(&store, &nid_t);
                                                let mut cur = d
                                                    .get("selectedThumbs")
                                                    .and_then(|v| v.as_array())
                                                    .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect::<Vec<_>>())
                                                    .unwrap_or_default();
                                                if let Some(pos) = cur.iter().position(|u| u == &t_click) {
                                                    cur.remove(pos);
                                                } else {
                                                    cur.push(t_click.clone());
                                                }
                                                let terms_joined = d
                                                    .get("selectedTerms")
                                                    .and_then(|v| v.as_array())
                                                    .map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", "))
                                                    .unwrap_or_default();
                                                let n = cur.len();
                                                store.update_node_data(&nid_t, serde_json::json!({ "selectedThumbs": cur.clone() }));
                                                store.set_node_status(
                                                    &nid_t,
                                                    if n > 0 || !terms_joined.is_empty() { NodeStatus::Success } else { NodeStatus::Idle },
                                                    Some(format!("{n} thumb(s) selected")),
                                                    Some(serde_json::json!({
                                                        "out_text": terms_joined,
                                                        "out_image": cur,
                                                    })),
                                                );
                                            }
                                        />
                                    }
                                })
                                .collect_view()
                                .into_any()
                        }
                    }}
                </div>
            </div>

            // Footer actions: All / Clear / Group in Frame
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;font-size:10px;">
                <div style="display:flex;align-items:center;gap:4px;">
                    <button
                        type="button"
                        style="padding:2px 6px;border-radius:5px;background-color:#26262C;border:1px solid #34343B;color:#D4D4D8;font-size:10px;cursor:pointer;"
                        on:click=move |ev| {
                            ev.stop_propagation();
                            let d = live_node_data(&store, &nid_thumbs_all);
                            let all_thumbs: Vec<String> = d
                                .get("items")
                                .and_then(|v| serde_json::from_value::<Vec<TrendItem>>(v.clone()).ok())
                                .unwrap_or_default()
                                .into_iter()
                                .filter(|i| !i.thumb_url.is_empty())
                                .take(20)
                                .map(|i| i.thumb_url)
                                .collect();
                            let terms_joined = d
                                .get("selectedTerms")
                                .and_then(|v| v.as_array())
                                .map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", "))
                                .unwrap_or_default();
                            let n = all_thumbs.len();
                            store.update_node_data(&nid_thumbs_all, serde_json::json!({ "selectedThumbs": all_thumbs.clone() }));
                            store.set_node_status(
                                &nid_thumbs_all,
                                if n > 0 { NodeStatus::Success } else { NodeStatus::Idle },
                                Some(format!("{n} thumb(s) selected")),
                                Some(serde_json::json!({
                                    "out_text": terms_joined,
                                    "out_image": all_thumbs,
                                })),
                            );
                        }
                    >
                        "All"
                    </button>
                    <button
                        type="button"
                        style="padding:2px 6px;border-radius:5px;background-color:#26262C;border:1px solid #34343B;color:#94949E;font-size:10px;cursor:pointer;"
                        on:click=move |ev| {
                            ev.stop_propagation();
                            let d = live_node_data(&store, &nid_thumbs_clear);
                            let terms_joined = d
                                .get("selectedTerms")
                                .and_then(|v| v.as_array())
                                .map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", "))
                                .unwrap_or_default();
                            store.update_node_data(&nid_thumbs_clear, serde_json::json!({ "selectedThumbs": [] }));
                            store.set_node_status(
                                &nid_thumbs_clear,
                                if terms_joined.is_empty() { NodeStatus::Idle } else { NodeStatus::Success },
                                Some("0 thumb(s) selected".to_string()),
                                Some(serde_json::json!({
                                    "out_text": terms_joined,
                                    "out_image": [],
                                })),
                            );
                        }
                    >
                        "Clear"
                    </button>
                </div>
                <button
                    type="button"
                    style="padding:2px 6px;border-radius:5px;background-color:#26262C;border:1px solid #34343B;color:#E4E4E7;font-size:10px;cursor:pointer;"
                    on:click=move |ev| {
                        ev.stop_propagation();
                        group_trends_in_frame(&nid_group_trends);
                    }
                >
                    "Group in Frame"
                </button>
            </div>
        </div>
    }
}

#[component]
fn AssetsLibraryBody(
    node: CanvasNode,
    store: GraphStore,
    state: AppState,
) -> impl IntoView {
    let node_id = node.id.clone();

    let nid_sel = node_id.clone();
    let selected_urls = Memo::new(move |_| -> Vec<String> {
        live_node_data(&store, &nid_sel)
            .get("selectedUrls")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
            .unwrap_or_default()
    });

    let nid_col = node_id.clone();
    let collection_label = Memo::new(move |_| {
        let raw = live_node_data(&store, &nid_col)
            .get("collection")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if raw.is_empty() {
            "Brand Kit".to_string()
        } else {
            raw
        }
    });

    view! {
        <div style="display:flex;flex-direction:column;gap:8px;">
            <div style="display:flex;align-items:center;justify-content:space-between;font-size:10px;">
                <span style="padding:2px 6px;border-radius:4px;background-color:#26262C;border:1px solid #34343B;font-family:var(--font-mono);color:#D4D4D8;max-width:136px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                    {move || collection_label.get()}
                </span>
                <span style="color:#94949E;">
                    {move || format!("{} saved assets", state.history.get().len())}
                </span>
            </div>

            {move || {
                let assets: Vec<(String, String)> = state
                    .history
                    .get()
                    .into_iter()
                    .filter(|h| !h.thumb_url.trim().is_empty())
                    .take(6)
                    .map(|h| (h.thumb_url, h.title))
                    .collect();
                let sel = selected_urls.get();

                if assets.is_empty() {
                    view! {
                        <div style="height:56px;border-radius:8px;background-color:#161618;border:1px solid #2C2C32;display:flex;align-items:center;justify-content:center;font-size:10px;color:#94949E;padding:0 8px;text-align:center;">
                            "No saved history assets yet."
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:6px;">
                            {assets.into_iter().map(|(url, alt)| {
                                let url_click = url.clone();
                                let is_sel = sel.contains(&url);
                                let nid_click = node_id.clone();
                                let border = if is_sel { "2px solid #3B82F6" } else { "1px solid #34343B" };
                                view! {
                                    <img
                                        src=url
                                        alt=alt
                                        referrerpolicy="no-referrer"
                                        style=format!("height:56px;width:100%;object-fit:cover;border-radius:7px;border:{border};display:block;cursor:pointer;")
                                        on:click=move |ev| {
                                            ev.stop_propagation();
                                            let mut cur = live_node_data(&store, &nid_click)
                                                .get("selectedUrls")
                                                .and_then(|v| v.as_array())
                                                .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect::<Vec<_>>())
                                                .unwrap_or_default();
                                            if let Some(pos) = cur.iter().position(|u| u == &url_click) {
                                                cur.remove(pos);
                                            } else {
                                                cur.push(url_click.clone());
                                            }
                                            let n = cur.len();
                                            store.update_node_data(&nid_click, serde_json::json!({ "selectedUrls": cur.clone() }));
                                            store.set_node_status(
                                                &nid_click,
                                                if n > 0 { NodeStatus::Success } else { NodeStatus::Idle },
                                                Some(format!("{n} asset(s)")),
                                                Some(serde_json::json!({ "out_image": cur })),
                                            );
                                        }
                                    />
                                }
                            }).collect_view()}
                        </div>
                    }.into_any()
                }
            }}

            <div style="display:flex;align-items:center;justify-content:space-between;font-size:10px;">
                <span style="color:#94949E;">
                    {move || format!("{} selected", selected_urls.get().len())}
                </span>
                <button
                    type="button"
                    style="padding:3px 8px;border-radius:6px;background-color:#27272C;border:1px solid #34343B;color:#E4E4E7;font-size:10px;font-weight:500;cursor:pointer;"
                    on:click=move |ev| {
                        ev.stop_propagation();
                        state.active_tab.set(crate::state::ActiveTab::History);
                    }
                >
                    "Browse"
                </button>
            </div>
        </div>
    }
}

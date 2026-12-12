use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlAnchorElement;

use crate::bridge::{copy_text, download_file};
use crate::nodes::dag_runner::resolve_node_inputs;
use crate::nodes::graph_state::{CanvasNode, GraphStore, NodeKind, NodeStatus};

const STOCK_CATEGORIES: &[&str] = &[
    "Business & Lifestyle",
    "Technology",
    "Architecture",
    "Food & Drink",
    "Nature & Landscape",
    "People & Portraits",
    "Abstract & Backgrounds",
];

const DETAIL_PASSES: &[&str] = &["Micro-Grain", "Crisp Edge", "Natural"];

fn live_node(store: &GraphStore, node_id: &str, fallback: &CanvasNode) -> CanvasNode {
    let pid = store.active_page_id.get();
    store
        .pages
        .get()
        .into_iter()
        .find(|p| p.id == pid)
        .and_then(|p| p.nodes.into_iter().find(|n| n.id == node_id))
        .unwrap_or_else(|| fallback.clone())
}

fn live_node_untracked(store: &GraphStore, node_id: &str) -> Option<CanvasNode> {
    store
        .active_nodes()
        .into_iter()
        .find(|n| n.id == node_id)
}

fn collect_json_strings(val: Option<&serde_json::Value>) -> Vec<String> {
    let Some(v) = val else {
        return Vec::new();
    };
    if let Some(s) = v.as_str() {
        let trimmed = s.trim();
        return if trimmed.is_empty() {
            Vec::new()
        } else {
            vec![trimmed.to_string()]
        };
    }
    if let Some(arr) = v.as_array() {
        return arr
            .iter()
            .filter_map(|x| {
                x.as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            })
            .collect();
    }
    Vec::new()
}

fn collect_upstream_strings(store: &GraphStore, node_id: &str, port_id: &str) -> Vec<String> {
    let page = store.active_page();
    let inputs = resolve_node_inputs(node_id, &page.nodes, &page.edges);
    let Some(vals) = inputs.get(port_id) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for v in vals {
        if let Some(s) = v.as_str() {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                out.push(trimmed.to_string());
            }
        } else if let Some(arr) = v.as_array() {
            for item in arr {
                if let Some(s) = item.as_str() {
                    let trimmed = s.trim();
                    if !trimmed.is_empty() {
                        out.push(trimmed.to_string());
                    }
                }
            }
        }
    }
    out
}

fn trigger_csv_download(csv_doc: &str, filename: &str) {
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(csv_doc));
            if let Ok(blob) = web_sys::Blob::new_with_str_sequence(&parts) {
                if let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) {
                    if let Ok(el) = doc.create_element("a") {
                        if let Ok(a) = el.dyn_into::<HtmlAnchorElement>() {
                            a.set_href(&url);
                            a.set_download(filename);
                            if let Some(body) = doc.body() {
                                let _ = body.append_child(&a);
                                a.click();
                                let _ = body.remove_child(&a);
                            } else {
                                a.click();
                            }
                            let _ = web_sys::Url::revoke_object_url(&url);
                        }
                    }
                }
            }
        }
    }
}

fn build_adobe_stock_csv(title: &str, tags: &[String], category: &str, releases: &str) -> String {
    let esc = |s: &str| s.replace('"', "\"\"");
    format!(
        "Filename,Title,Keywords,Category,Releases\n\"caelum_asset.png\",\"{}\",\"{}\",\"{}\",\"{}\"\n",
        esc(title),
        esc(&tags.join(", ")),
        esc(category),
        esc(releases),
    )
}

fn build_csv_data_url(title: &str, tags: &[String], category: &str, releases: &str) -> String {
    let csv_doc = build_adobe_stock_csv(title, tags, category, releases);
    format!(
        "data:text/csv;charset=utf-8,{}",
        js_sys::encode_uri_component(&csv_doc)
    )
}

fn sync_stock_metadata_output(store: &GraphStore, node_id: &str) {
    let Some(live) = live_node_untracked(store, node_id) else {
        return;
    };
    let title = live
        .data
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("Commercial Stock Asset");
    let tags = collect_json_strings(live.data.get("tags"));
    let category = live
        .data
        .get("category")
        .and_then(|v| v.as_str())
        .unwrap_or("Business & Lifestyle");
    let releases = live
        .data
        .get("releases")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let data_url = build_csv_data_url(title, &tags, category, releases);
    let status = if title.trim().is_empty() && tags.is_empty() {
        NodeStatus::Idle
    } else {
        NodeStatus::Success
    };
    let msg = if status == NodeStatus::Success {
        Some(format!("{} tags ready", tags.len()))
    } else {
        None
    };
    store.set_node_status(
        node_id,
        status,
        msg,
        Some(serde_json::json!({ "out_metadata": data_url })),
    );
}

fn infer_export_ext(url: &str) -> &'static str {
    if url.starts_with("data:text/csv") || url.ends_with(".csv") {
        "csv"
    } else if url.contains("video/") || url.ends_with(".mp4") {
        "mp4"
    } else {
        "png"
    }
}

fn display_filename_for_url(url: &str, idx: usize) -> String {
    if let Some(tail) = url.rsplit('/').next() {
        let clean = tail.split('?').next().unwrap_or(tail).trim();
        if !clean.is_empty()
            && clean.len() <= 48
            && !url.starts_with("data:")
            && (clean.ends_with(".png")
                || clean.ends_with(".jpg")
                || clean.ends_with(".webp")
                || clean.ends_with(".mp4")
                || clean.ends_with(".csv"))
        {
            return clean.to_string();
        }
    }
    let ext = infer_export_ext(url);
    match ext {
        "csv" => format!("caelum_stock_metadata_{}.csv", idx + 1),
        "mp4" => format!("caelum_flow_video_{}.mp4", idx + 1),
        _ => format!("caelum_flow_asset_{:02}_4K.png", idx + 1),
    }
}

#[component]
pub fn ExportNodeBody(node: CanvasNode, store: GraphStore) -> impl IntoView {
    match node.kind {
        NodeKind::ImageUpscaler => view! {
            <ImageUpscalerBody node=node store=store />
        }
        .into_any(),
        NodeKind::ImageVariations => view! {
            <ImageVariationsBody node=node store=store />
        }
        .into_any(),
        NodeKind::StockMetadata => view! {
            <StockMetadataBody node=node store=store />
        }
        .into_any(),
        NodeKind::AutoDownload => view! {
            <AutoDownloadBody node=node store=store />
        }
        .into_any(),
        _ => view! {
            <div style="font-size:11px;color:#94949E;">"Unsupported export node."</div>
        }
        .into_any(),
    }
}

#[component]
fn ImageUpscalerBody(node: CanvasNode, store: GraphStore) -> impl IntoView {
    let node_id = node.id.clone();
    let fallback = node.clone();

    let current_node = {
        let nid = node_id.clone();
        let fb = fallback.clone();
        Memo::new(move |_| live_node(&store, &nid, &fb))
    };

    let scale_factor = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("scaleFactor")
            .and_then(|v| v.as_u64())
            .unwrap_or(4)
    });

    let detail_pass = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("detailPass")
            .and_then(|v| v.as_str())
            .unwrap_or("Micro-Grain")
            .to_string()
    });

    let split_percent = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("splitPercent")
            .and_then(|v| v.as_u64())
            .unwrap_or(50)
            .clamp(5, 95)
    });

    let preview_image = {
        let nid = node_id.clone();
        Memo::new(move |_| {
            let n = current_node.get();
            collect_json_strings(n.outputs.as_ref().and_then(|o| o.get("out_image")))
                .into_iter()
                .next()
                .or_else(|| {
                    collect_upstream_strings(&store, &nid, "in_image")
                        .into_iter()
                        .next()
                })
        })
    };

    let nid_split = node_id.clone();
    let nid_scale = node_id.clone();
    let nid_detail = node_id.clone();

    view! {
        <div
            style="width:100%;display:flex;flex-direction:column;gap:10px;"
            on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            // Header strip: 4x UltraSharp badge + 1024 -> 4096x4096 readout
            <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                <div style="display:flex;align-items:center;gap:6px;">
                    <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="#60A5FA" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <polyline points="15 3 21 3 21 9"></polyline>
                        <polyline points="9 21 3 21 3 15"></polyline>
                        <line x1="21" x2="14" y1="3" y2="10"></line>
                        <line x1="3" x2="10" y1="21" y2="14"></line>
                    </svg>
                    <span style="padding:2px 7px;border-radius:5px;background-color:#1E2538;font-family:var(--font-mono);font-size:10px;font-weight:600;color:#60A5FA;">
                        {move || format!("{}x UltraSharp", scale_factor.get())}
                    </span>
                </div>
                <span style="font-family:var(--font-mono);font-size:10px;color:#34D399;">
                    {move || {
                        if scale_factor.get() == 2 {
                            "1024 -> 2048×2048"
                        } else {
                            "1024 -> 4096×4096"
                        }
                    }}
                </span>
            </div>

            // Split Before/After Preview + Controls
            <div style="display:flex;align-items:stretch;gap:12px;">
                // Interactive Before/After Split Viewport
                <div style="position:relative;width:188px;height:124px;border-radius:9px;overflow:hidden;border:1px solid #2E2E34;background-color:#141416;flex-shrink:0;">
                    {move || {
                        let pct = split_percent.get();
                        let right_clip = 100u64.saturating_sub(pct);
                        if let Some(url) = preview_image.get() {
                            view! {
                                <div style="position:relative;width:100%;height:100%;">
                                    // Right (4K Upscaled base layer)
                                    <img
                                        src=url.clone()
                                        alt="Upscaled 4K"
                                        style="position:absolute;inset:0;width:100%;height:100%;object-fit:cover;display:block;filter:contrast(1.06) saturate(1.04);"
                                    />
                                    // Left (1K Original clipped by slider)
                                    <img
                                        src=url
                                        alt="Original 1K"
                                        style=format!(
                                            "position:absolute;inset:0;width:100%;height:100%;object-fit:cover;display:block;filter:blur(0.8px) brightness(0.92);clip-path:inset(0 {}% 0 0);",
                                            right_clip
                                        )
                                    />
                                </div>
                            }
                            .into_any()
                        } else {
                            view! {
                                <div style="position:relative;width:100%;height:100%;">
                                    <div style="position:absolute;inset:0;background-color:#1B1C22;"></div>
                                    <div
                                        style=format!(
                                            "position:absolute;inset:0;background-color:#141416;clip-path:inset(0 {}% 0 0);",
                                            right_clip
                                        )
                                    ></div>
                                    <div style="position:absolute;inset:0;display:flex;align-items:center;justify-content:center;font-family:var(--font-mono);font-size:10px;color:#71717A;">
                                        "Connect Image"
                                    </div>
                                </div>
                            }
                            .into_any()
                        }
                    }}

                    // Vertical divider line
                    <div
                        style=move || {
                            format!(
                                "position:absolute;top:0;bottom:0;left:{}%;width:2px;background-color:#F4F4F5;pointer-events:none;transform:translateX(-1px);",
                                split_percent.get()
                            )
                        }
                    >
                        <div style="position:absolute;top:50%;left:50%;transform:translate(-50%,-50%);width:16px;height:16px;border-radius:9999px;background-color:#F4F4F5;color:#141414;font-family:var(--font-mono);font-size:9px;font-weight:700;display:flex;align-items:center;justify-content:center;">
                            "↔"
                        </div>
                    </div>

                    <span style="position:absolute;left:6px;top:6px;padding:2px 6px;border-radius:4px;background-color:rgba(20,20,20,0.88);font-family:var(--font-mono);font-size:9px;color:#D4D4D8;pointer-events:none;">
                        "1K"
                    </span>
                    <span style="position:absolute;right:6px;top:6px;padding:2px 6px;border-radius:4px;background-color:rgba(20,20,20,0.88);font-family:var(--font-mono);font-size:9px;color:#60A5FA;pointer-events:none;">
                        {move || if scale_factor.get() == 2 { "2K" } else { "4K" }}
                    </span>

                    // Interactive range overlay
                    <input
                        type="range"
                        min="5"
                        max="95"
                        aria-label="Before and after split comparison"
                        prop:value=move || split_percent.get().to_string()
                        style="position:absolute;inset:0;width:100%;height:100%;opacity:0;cursor:ew-resize;margin:0;"
                        on:input=move |ev| {
                            if let Ok(v) = event_target_value(&ev).parse::<u64>() {
                                store.update_node_data(
                                    &nid_split,
                                    serde_json::json!({ "splitPercent": v.clamp(5, 95) }),
                                );
                            }
                        }
                    />
                </div>

                // Upscale Parameter Controls
                <div style="flex:1;min-width:0;display:flex;flex-direction:column;justify-content:space-between;gap:8px;font-size:11px;">
                    <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                        <span style="color:#94949E;">"Scale Factor"</span>
                        <div style="display:inline-flex;align-items:center;gap:4px;">
                            {[2u64, 4u64].into_iter().map(|fac| {
                                let nid_s = nid_scale.clone();
                                view! {
                                    <button
                                        type="button"
                                        style=move || {
                                            if scale_factor.get() == fac {
                                                "padding:3px 8px;border-radius:6px;border:1px solid #3B82F6;background-color:#1E2538;font-family:var(--font-mono);font-size:10px;font-weight:600;color:#F4F4F5;cursor:pointer;"
                                            } else {
                                                "padding:3px 8px;border-radius:6px;border:1px solid #323237;background-color:#242428;font-family:var(--font-mono);font-size:10px;color:#A1A1AA;cursor:pointer;"
                                            }
                                        }
                                        on:click=move |_| {
                                            store.update_node_data(&nid_s, serde_json::json!({ "scaleFactor": fac }));
                                        }
                                    >
                                        {format!("{fac}x")}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>

                    <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                        <span style="color:#94949E;">"Detail Pass"</span>
                        <select
                            class="node-input-field"
                            style="width:128px;height:26px;padding:0 6px;font-family:var(--font-mono);font-size:10px;background-color:#161618;border:1px solid #2C2C32;border-radius:6px;color:#F4F4F5;"
                            prop:value=move || detail_pass.get()
                            on:change=move |ev| {
                                let val = event_target_value(&ev);
                                store.update_node_data(&nid_detail, serde_json::json!({ "detailPass": val }));
                            }
                        >
                            {DETAIL_PASSES.iter().map(|dp| view! { <option value=*dp>{*dp}</option> }).collect_view()}
                        </select>
                    </div>

                    <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                        <span style="color:#94949E;">"Target Output"</span>
                        <span style="font-family:var(--font-mono);font-size:10px;color:#F4F4F5;">
                            {move || if scale_factor.get() == 2 { "2x (4.2 MP)" } else { "4x (16.7 MP)" }}
                        </span>
                    </div>

                    <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                        <span style="color:#94949E;">"Status"</span>
                        <span style="padding:2px 8px;border-radius:5px;background-color:#152B23;font-size:10px;font-weight:600;color:#34D399;">
                            {move || match current_node.get().status {
                                NodeStatus::Running => "Upscaling...",
                                NodeStatus::Error => "Error",
                                _ => "Ready",
                            }}
                        </span>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
fn ImageVariationsBody(node: CanvasNode, store: GraphStore) -> impl IntoView {
    let node_id = node.id.clone();
    let fallback = node.clone();

    let current_node = {
        let nid = node_id.clone();
        let fb = fallback.clone();
        Memo::new(move |_| live_node(&store, &nid, &fb))
    };

    let mode_val = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("mode")
            .and_then(|v| v.as_str())
            .unwrap_or("Restyle")
            .to_string()
    });

    let denoise_val = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("denoiseStrength")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.65)
            .clamp(0.0, 1.0)
    });

    let preview_thumbs = {
        let nid = node_id.clone();
        Memo::new(move |_| {
            let n = current_node.get();
            let out = collect_json_strings(n.outputs.as_ref().and_then(|o| o.get("out_image")));
            if !out.is_empty() {
                out
            } else {
                collect_upstream_strings(&store, &nid, "in_image")
            }
        })
    };

    let nid_mode = node_id.clone();
    let nid_denoise = node_id.clone();

    view! {
        <div
            style="width:100%;display:flex;flex-direction:column;gap:10px;"
            on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            // Mode Pill Toggle: Restyle | Inpaint
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;">
                <span style="font-size:10px;color:#94949E;">"Mode"</span>
                <div style="display:inline-flex;align-items:center;padding:2px;border-radius:7px;background-color:#161618;border:1px solid #2C2C32;gap:2px;">
                    {["Restyle", "Inpaint"].into_iter().map(|m| {
                        let nid_m = nid_mode.clone();
                        view! {
                            <button
                                type="button"
                                style=move || {
                                    if mode_val.get() == m {
                                        "padding:3px 8px;border-radius:5px;border:none;background-color:#252035;color:#C084FC;font-family:var(--font-mono);font-size:10px;font-weight:600;cursor:pointer;"
                                    } else {
                                        "padding:3px 8px;border-radius:5px;border:none;background-color:transparent;color:#94949E;font-family:var(--font-mono);font-size:10px;cursor:pointer;"
                                    }
                                }
                                on:click=move |_| {
                                    store.update_node_data(&nid_m, serde_json::json!({ "mode": m }));
                                }
                            >
                                {m}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </div>

            // 3-thumbnail variation strip
            <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:6px;">
                {(0..3usize).map(|idx| {
                    view! {
                        {move || {
                            let list = preview_thumbs.get();
                            if let Some(url) = list.get(idx).or_else(|| list.first()).cloned() {
                                view! {
                                    <div style="position:relative;height:56px;border-radius:7px;overflow:hidden;border:1px solid #34343B;background-color:#141416;">
                                        <img
                                            src=url
                                            alt=format!("Var {}", idx + 1)
                                            style="width:100%;height:100%;object-fit:cover;display:block;"
                                        />
                                        <span style="position:absolute;left:4px;bottom:4px;padding:1px 4px;border-radius:4px;background-color:rgba(20,20,20,0.85);font-family:var(--font-mono);font-size:8px;color:#E4E4E7;">
                                            {format!("V{}", idx + 1)}
                                        </span>
                                    </div>
                                }
                                .into_any()
                            } else {
                                view! {
                                    <div style="height:56px;border-radius:7px;border:1px dashed #2E2E34;background-color:#161618;display:flex;align-items:center;justify-content:center;font-family:var(--font-mono);font-size:9px;color:#52525B;">
                                        {format!("V{}", idx + 1)}
                                    </div>
                                }
                                .into_any()
                            }
                        }}
                    }
                }).collect_view()}
            </div>

            // Denoise Strength slider (0.00 - 1.00)
            <div style="display:flex;flex-direction:column;gap:5px;">
                <div style="display:flex;align-items:center;justify-content:space-between;font-size:10px;">
                    <span style="color:#94949E;">"Denoise Strength"</span>
                    <span style="font-family:var(--font-mono);color:#F4F4F5;">
                        {move || format!("{:.2}", denoise_val.get())}
                    </span>
                </div>
                <input
                    type="range"
                    min="0"
                    max="100"
                    step="1"
                    aria-label="Denoise Strength"
                    prop:value=move || ((denoise_val.get() * 100.0).round() as i32).to_string()
                    style="width:100%;accent-color:#A78BFA;cursor:pointer;"
                    on:input=move |ev| {
                        if let Ok(pct) = event_target_value(&ev).parse::<f64>() {
                            let val = ((pct / 100.0) * 100.0).round() / 100.0;
                            store.update_node_data(
                                &nid_denoise,
                                serde_json::json!({ "denoiseStrength": val.clamp(0.0, 1.0) }),
                            );
                        }
                    }
                />
            </div>
        </div>
    }
}

#[component]
fn StockMetadataBody(node: CanvasNode, store: GraphStore) -> impl IntoView {
    let node_id = node.id.clone();
    let fallback = node.clone();
    let new_tag_input = RwSignal::new(String::new());
    let copied_flash = RwSignal::new(false);

    let current_node = {
        let nid = node_id.clone();
        let fb = fallback.clone();
        Memo::new(move |_| live_node(&store, &nid, &fb))
    };

    let title_val = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    });

    let tags_list = Memo::new(move |_| collect_json_strings(current_node.get().data.get("tags")));

    let category_val = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("category")
            .and_then(|v| v.as_str())
            .unwrap_or("Business & Lifestyle")
            .to_string()
    });

    let releases_val = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("releases")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    });

    let nid_title = node_id.clone();
    let nid_add_tag = node_id.clone();
    let nid_add_enter = node_id.clone();
    let nid_rm_tag = node_id.clone();
    let nid_cat = node_id.clone();
    let nid_rel = node_id.clone();
    let nid_copy = node_id.clone();
    let nid_export = node_id.clone();

    let commit_new_tag = move |nid: String| {
        let raw = new_tag_input.get_untracked();
        let clean = raw.trim().to_lowercase();
        if clean.is_empty() {
            return;
        }
        let mut tags = live_node_untracked(&store, &nid)
            .map(|n| collect_json_strings(n.data.get("tags")))
            .unwrap_or_default();
        for piece in clean.split(',') {
            let t = piece.trim().to_string();
            if !t.is_empty() && !tags.contains(&t) && tags.len() < 50 {
                tags.push(t);
            }
        }
        store.update_node_data(&nid, serde_json::json!({ "tags": tags }));
        sync_stock_metadata_output(&store, &nid);
        new_tag_input.set(String::new());
    };

    view! {
        <div
            style="width:100%;display:flex;flex-direction:column;gap:10px;"
            on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            // Header count pill
            <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                <span style="font-size:10px;color:#94949E;">"Adobe Stock SEO Metadata"</span>
                <span style="font-family:var(--font-mono);font-size:10px;font-weight:600;color:#FB7185;">
                    {move || {
                        let count = tags_list.get().len();
                        if count == 0 {
                            "35 Ranked Tags".to_string()
                        } else {
                            format!("{count} / 35 Ranked Tags")
                        }
                    }}
                </span>
            </div>

            // Editable Commercial Stock Title (max 200 chars)
            <div class="surface-well" style="padding:8px 10px;display:flex;flex-direction:column;gap:4px;">
                <div style="display:flex;align-items:center;justify-content:space-between;">
                    <label style="font-family:var(--font-mono);font-size:9px;text-transform:uppercase;letter-spacing:0.06em;color:#94949E;">
                        "Commercial Stock Title"
                    </label>
                    <span style="font-family:var(--font-mono);font-size:9px;color:#71717A;">
                        {move || format!("{}/200", title_val.get().chars().count())}
                    </span>
                </div>
                <input
                    type="text"
                    maxlength="200"
                    class="node-input-field"
                    style="padding:4px 6px;font-size:11px;font-weight:500;background-color:#141416;border-color:#28282E;"
                    placeholder="Brushed Titanium Chronograph Watch on Warm Travertine Stone"
                    prop:value=move || title_val.get()
                    on:input=move |ev| {
                        let val: String = event_target_value(&ev).chars().take(200).collect();
                        store.update_node_data(&nid_title, serde_json::json!({ "title": val }));
                        sync_stock_metadata_output(&store, &nid_title);
                    }
                />
            </div>

            // Interactive Keyword Chips (add / remove)
            <div style="display:flex;flex-direction:column;gap:6px;">
                <div style="display:flex;flex-wrap:wrap;gap:5px;max-height:92px;overflow-y:auto;">
                    {move || {
                        let tags = tags_list.get();
                        if tags.is_empty() {
                            view! {
                                <span style="font-size:10px;color:#71717A;">
                                    "No tags yet. Run node or add keywords below."
                                </span>
                            }
                            .into_any()
                        } else {
                            tags.into_iter()
                                .enumerate()
                                .map(|(idx, tag)| {
                                    let nid_r = nid_rm_tag.clone();
                                    view! {
                                        <span style="display:inline-flex;align-items:center;gap:4px;padding:2px 8px;border-radius:9999px;background-color:#24242A;border:1px solid #34343B;font-size:10px;color:#E4E4E7;">
                                            <span>{tag}</span>
                                            <button
                                                type="button"
                                                title="Remove tag"
                                                style="border:none;background:transparent;padding:0;color:#94949E;font-size:11px;line-height:1;cursor:pointer;"
                                                on:click=move |_| {
                                                    let mut cur = live_node_untracked(&store, &nid_r)
                                                        .map(|n| collect_json_strings(n.data.get("tags")))
                                                        .unwrap_or_default();
                                                    if idx < cur.len() {
                                                        cur.remove(idx);
                                                        store.update_node_data(&nid_r, serde_json::json!({ "tags": cur }));
                                                        sync_stock_metadata_output(&store, &nid_r);
                                                    }
                                                }
                                            >
                                                "×"
                                            </button>
                                        </span>
                                    }
                                })
                                .collect_view()
                                .into_any()
                        }
                    }}
                </div>

                <div style="display:flex;align-items:center;gap:6px;">
                    <input
                        type="text"
                        class="node-input-field"
                        style="flex:1;height:26px;padding:0 8px;font-size:10px;"
                        placeholder="Add keyword(s), comma-separated..."
                        prop:value=move || new_tag_input.get()
                        on:input=move |ev| new_tag_input.set(event_target_value(&ev))
                        on:keydown=move |ev: web_sys::KeyboardEvent| {
                            if ev.key() == "Enter" {
                                ev.prevent_default();
                                commit_new_tag(nid_add_enter.clone());
                            }
                        }
                    />
                    <button
                        type="button"
                        style="height:26px;padding:0 10px;border-radius:6px;border:1px solid #34343B;background-color:#26262C;color:#F4F4F5;font-size:10px;font-weight:500;cursor:pointer;white-space:nowrap;"
                        on:click=move |_| commit_new_tag(nid_add_tag.clone())
                    >
                        "+ Add"
                    </button>
                </div>
            </div>

            // Category selector + Releases + Copy All Tags + Export CSV
            <div style="display:flex;align-items:center;gap:6px;">
                <span style="font-size:10px;color:#94949E;flex-shrink:0;">"Releases:"</span>
                <input
                    type="text"
                    class="node-input-field"
                    style="flex:1;height:26px;padding:0 8px;font-size:10px;background-color:#161618;border:1px solid #2C2C32;border-radius:6px;color:#F4F4F5;"
                    placeholder="Model / Property release IDs (optional)"
                    prop:value=move || releases_val.get()
                    on:input=move |ev| {
                        let val = event_target_value(&ev);
                        store.update_node_data(&nid_rel, serde_json::json!({ "releases": val }));
                        sync_stock_metadata_output(&store, &nid_rel);
                    }
                />
            </div>

            <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;padding-top:4px;border-top:1px solid #2A2A2E;">
                <div style="display:flex;align-items:center;gap:6px;min-width:0;">
                    <span style="font-size:10px;color:#94949E;flex-shrink:0;">"Category:"</span>
                    <select
                        class="node-input-field"
                        style="height:26px;padding:0 6px;font-size:10px;background-color:#161618;border:1px solid #2C2C32;border-radius:6px;color:#F4F4F5;max-width:154px;"
                        prop:value=move || category_val.get()
                        on:change=move |ev| {
                            let val = event_target_value(&ev);
                            store.update_node_data(&nid_cat, serde_json::json!({ "category": val }));
                            sync_stock_metadata_output(&store, &nid_cat);
                        }
                    >
                        {STOCK_CATEGORIES.iter().map(|cat| view! { <option value=*cat>{*cat}</option> }).collect_view()}
                    </select>
                </div>

                <div style="display:flex;align-items:center;gap:6px;flex-shrink:0;">
                    <button
                        type="button"
                        style="height:26px;padding:0 9px;border-radius:7px;border:none;background-color:#26262C;color:#F4F4F5;font-size:10px;font-weight:500;cursor:pointer;white-space:nowrap;"
                        on:click=move |_| {
                            let tags = live_node_untracked(&store, &nid_copy)
                                .map(|n| collect_json_strings(n.data.get("tags")))
                                .unwrap_or_default();
                            let joined = tags.join(", ");
                            if !joined.is_empty() {
                                spawn_local(async move {
                                    let _ = copy_text(&joined).await;
                                });
                                copied_flash.set(true);
                                spawn_local(async move {
                                    gloo_timers::future::TimeoutFuture::new(1400).await;
                                    let _ = copied_flash.try_set(false);
                                });
                            }
                        }
                    >
                        {move || if copied_flash.get() { "Copied!" } else { "Copy All Tags" }}
                    </button>

                    <button
                        type="button"
                        style="height:26px;padding:0 10px;border-radius:7px;border:none;background-color:#FB7185;color:#0A0809;font-size:10px;font-weight:600;cursor:pointer;white-space:nowrap;"
                        on:click=move |_| {
                            let Some(live) = live_node_untracked(&store, &nid_export) else {
                                return;
                            };
                            let title = live
                                .data
                                .get("title")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Commercial Stock Asset");
                            let tags = collect_json_strings(live.data.get("tags"));
                            let category = live
                                .data
                                .get("category")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Business & Lifestyle");
                            let releases = live
                                .data
                                .get("releases")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            let csv_doc = build_adobe_stock_csv(title, &tags, category, releases);
                            let data_url = build_csv_data_url(title, &tags, category, releases);
                            store.set_node_status(
                                &nid_export,
                                NodeStatus::Success,
                                Some(format!("CSV exported ({} tags)", tags.len())),
                                Some(serde_json::json!({ "out_metadata": data_url })),
                            );
                            trigger_csv_download(&csv_doc, "caelum_adobe_stock.csv");
                        }
                    >
                        "Export CSV"
                    </button>
                </div>
            </div>
        </div>
    }
}

#[component]
fn AutoDownloadBody(node: CanvasNode, store: GraphStore) -> impl IntoView {
    let node_id = node.id.clone();
    let fallback = node.clone();
    let downloading = RwSignal::new(false);

    let current_node = {
        let nid = node_id.clone();
        let fb = fallback.clone();
        Memo::new(move |_| live_node(&store, &nid, &fb))
    };

    let auto_save_on = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("autoSave")
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    });

    let export_folder = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("exportFolder")
            .and_then(|v| v.as_str())
            .unwrap_or("Caelum_Exports")
            .trim_matches('/')
            .to_string()
    });

    let upstream_files = {
        let nid = node_id.clone();
        Memo::new(move |_| collect_upstream_strings(&store, &nid, "in_any"))
    };

    let saved_files = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("downloadedFiles")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|item| {
                        if let Some(s) = item.as_str() {
                            return Some((s.to_string(), "Saved".to_string()));
                        }
                        let name = item.get("name").and_then(|v| v.as_str())?.to_string();
                        let status = item
                            .get("status")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Saved")
                            .to_string();
                        Some((name, status))
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    });

    let nid_toggle = node_id.clone();
    let nid_dl = node_id.clone();

    view! {
        <div
            style="width:100%;display:flex;flex-direction:column;gap:10px;"
            on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            // Auto-Save ON/OFF green pill + Download Now button
            <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                <button
                    type="button"
                    style=move || {
                        if auto_save_on.get() {
                            "padding:3px 9px;border-radius:9999px;border:1px solid #224739;background-color:#152B23;color:#34D399;font-size:10px;font-weight:600;cursor:pointer;"
                        } else {
                            "padding:3px 9px;border-radius:9999px;border:1px solid #34343B;background-color:#24242A;color:#94949E;font-size:10px;font-weight:600;cursor:pointer;"
                        }
                    }
                    on:click=move |_| {
                        let cur = live_node_untracked(&store, &nid_toggle)
                            .and_then(|n| n.data.get("autoSave").and_then(|v| v.as_bool()))
                            .unwrap_or(true);
                        store.update_node_data(&nid_toggle, serde_json::json!({ "autoSave": !cur }));
                    }
                >
                    {move || if auto_save_on.get() { "Auto-Save ON" } else { "Auto-Save OFF" }}
                </button>

                <button
                    type="button"
                    disabled=move || downloading.get()
                    style="height:26px;padding:0 10px;border-radius:7px;border:none;background-color:#34D399;color:#0A0809;font-size:10px;font-weight:600;display:inline-flex;align-items:center;gap:5px;cursor:pointer;"
                    on:click=move |_| {
                        if downloading.get_untracked() {
                            return;
                        }
                        let files = collect_upstream_strings(&store, &nid_dl, "in_any");
                        if files.is_empty() {
                            store.set_node_status(
                                &nid_dl,
                                NodeStatus::Error,
                                Some("No upstream files connected".to_string()),
                                None,
                            );
                            return;
                        }
                        let folder = live_node_untracked(&store, &nid_dl)
                            .and_then(|n| {
                                n.data
                                    .get("exportFolder")
                                    .and_then(|v| v.as_str())
                                    .map(|s| s.trim_matches('/').to_string())
                            })
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| "Caelum_Exports".to_string());

                        downloading.set(true);
                        let nid = nid_dl.clone();
                        store.set_node_status(
                            &nid,
                            NodeStatus::Running,
                            Some("Downloading...".to_string()),
                            None,
                        );
                        spawn_local(async move {
                            let mut saved_records: Vec<serde_json::Value> = Vec::new();
                            let mut last_err: Option<String> = None;
                            for (idx, url) in files.iter().enumerate() {
                                let short_name = display_filename_for_url(url, idx);
                                let full_path = format!("{folder}/{short_name}");
                                match download_file(url, &full_path).await {
                                    Ok(_) => {
                                        saved_records.push(serde_json::json!({
                                            "name": short_name,
                                            "status": "Saved",
                                        }));
                                    }
                                    Err(e) => {
                                        last_err = Some(e);
                                        saved_records.push(serde_json::json!({
                                            "name": short_name,
                                            "status": "Failed",
                                        }));
                                    }
                                }
                            }

                            let ok_count = saved_records
                                .iter()
                                .filter(|r| r["status"] == "Saved")
                                .count();
                            store.update_node_data(
                                &nid,
                                serde_json::json!({ "downloadedFiles": saved_records }),
                            );
                            if let Some(err) = last_err {
                                if ok_count == 0 {
                                    store.set_node_status(&nid, NodeStatus::Error, Some(err), None);
                                } else {
                                    store.set_node_status(
                                        &nid,
                                        NodeStatus::Success,
                                        Some(format!("{ok_count}/{} saved", files.len())),
                                        Some(serde_json::json!({ "savedCount": ok_count })),
                                    );
                                }
                            } else {
                                store.set_node_status(
                                    &nid,
                                    NodeStatus::Success,
                                    Some(format!("{ok_count} file(s) saved")),
                                    Some(serde_json::json!({ "savedCount": ok_count })),
                                );
                            }
                            downloading.set(false);
                        });
                    }
                >
                    <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
                        <polyline points="7 10 12 15 17 10"></polyline>
                        <line x1="12" x2="12" y1="15" y2="3"></line>
                    </svg>
                    <span>{move || if downloading.get() { "Saving..." } else { "Download Now" }}</span>
                </button>
            </div>

            // Destination Path Display
            <div class="surface-well" style="padding:6px 10px;display:flex;align-items:center;justify-content:space-between;font-family:var(--font-mono);font-size:10px;">
                <span style="color:#94949E;">
                    "Folder: "
                    <span style="color:#E4E4E7;">
                        {move || format!("Downloads/{}/", export_folder.get())}
                    </span>
                </span>
                <span style="color:#34D399;">
                    {move || {
                        let saved = saved_files.get().len();
                        let queued = upstream_files.get().len();
                        if saved > 0 {
                            format!("{saved} / {} Saved", saved.max(queued))
                        } else {
                            format!("{queued} Queued")
                        }
                    }}
                </span>
            </div>

            // Live File List
            <div style="display:flex;flex-direction:column;gap:4px;max-height:112px;overflow-y:auto;font-family:var(--font-mono);font-size:10px;">
                {move || {
                    let saved = saved_files.get();
                    if !saved.is_empty() {
                        saved
                            .into_iter()
                            .map(|(name, st)| {
                                let st_color = if st == "Failed" { "#FB7185" } else { "#34D399" };
                                view! {
                                    <div style="display:flex;align-items:center;justify-content:space-between;padding:5px 8px;border-radius:6px;background-color:#232328;">
                                        <span style="color:#F4F4F5;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">{name}</span>
                                        <span style=format!("color:{st_color};flex-shrink:0;")>{st}</span>
                                    </div>
                                }
                            })
                            .collect_view()
                            .into_any()
                    } else {
                        let queued = upstream_files.get();
                        if queued.is_empty() {
                            view! {
                                <div style="padding:8px;border-radius:6px;background-color:#161618;border:1px dashed #2E2E34;color:#71717A;text-align:center;">
                                    "Connect image, video, or CSV output"
                                </div>
                            }
                            .into_any()
                        } else {
                            queued
                                .into_iter()
                                .enumerate()
                                .map(|(idx, url)| {
                                    let name = display_filename_for_url(&url, idx);
                                    view! {
                                        <div style="display:flex;align-items:center;justify-content:space-between;padding:5px 8px;border-radius:6px;background-color:#232328;">
                                            <span style="color:#F4F4F5;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">{name}</span>
                                            <span style="color:#94949E;flex-shrink:0;">"Queued"</span>
                                        </div>
                                    }
                                })
                                .collect_view()
                                .into_any()
                        }
                    }
                }}
            </div>
        </div>
    }
}

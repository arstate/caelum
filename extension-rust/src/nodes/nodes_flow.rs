use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;

use crate::image_utils::{read_file_as_data_url, resize_to_jpeg_base64};
use crate::nodes::dag_runner::resolve_node_inputs;
use crate::nodes::graph_state::{CanvasNode, GraphStore, NodeKind, NodeStatus};
use crate::state::AppState;

const IMAGE_MODELS: &[(&str, &str)] = &[
    ("Nano Banana 2", "Pinned"),
    ("Imagen 3", "Google"),
];

const VIDEO_MODELS: &[(&str, &str)] = &[("Veo 3.1", "New")];

const STYLE_OPTIONS: &[&str] = &[
    "Auto",
    "Editorial",
    "Product Macro",
    "Cinematic",
    "Architectural",
];

const ASPECT_RATIOS: &[&str] = &["1:1", "4:5", "16:9", "9:16", "3:2", "2:3"];
const IMAGE_RESOLUTIONS: &[&str] = &["1K", "2K", "4K"];
const VIDEO_RESOLUTIONS: &[&str] = &["720p", "1080p"];
const VIDEO_DURATIONS: &[&str] = &["5s", "10s", "15s"];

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

fn first_upstream_string(store: &GraphStore, node_id: &str, port_id: &str) -> Option<String> {
    let page = store.active_page();
    let inputs = resolve_node_inputs(node_id, &page.nodes, &page.edges);
    let vals = inputs.get(port_id)?;
    for v in vals {
        if let Some(s) = v.as_str() {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        } else if let Some(arr) = v.as_array() {
            if let Some(first) = arr.iter().find_map(|x| x.as_str()) {
                let trimmed = first.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
    }
    None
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

fn normalize_image_model_label(raw: &str) -> String {
    if raw.eq_ignore_ascii_case("Nano Banana 2.1") || raw.trim().is_empty() {
        "Nano Banana 2".to_string()
    } else {
        raw.to_string()
    }
}

#[component]
pub fn FlowNodeBody(
    node: CanvasNode,
    store: GraphStore,
    app_state: AppState,
    on_run_node: Callback<String>,
) -> impl IntoView {
    match node.kind {
        NodeKind::FlowImage => view! {
            <FlowImageBody node=node store=store app_state=app_state on_run_node=on_run_node />
        }
        .into_any(),
        NodeKind::FlowVideo => view! {
            <FlowVideoBody node=node store=store app_state=app_state on_run_node=on_run_node />
        }
        .into_any(),
        _ => view! {
            <div style="font-size:11px;color:#94949E;">"Unsupported Flow generator node."</div>
        }
        .into_any(),
    }
}

#[component]
fn FlowImageBody(
    node: CanvasNode,
    store: GraphStore,
    app_state: AppState,
    on_run_node: Callback<String>,
) -> impl IntoView {
    let node_id = node.id.clone();
    let fallback = node.clone();
    let inspector_open = RwSignal::new(false);
    let ref_file_input = NodeRef::<leptos::html::Input>::new();

    let current_node = {
        let nid = node_id.clone();
        let fb = fallback.clone();
        Memo::new(move |_| live_node(&store, &nid, &fb))
    };

    let model_label = Memo::new(move |_| {
        let raw = current_node
            .get()
            .data
            .get("model")
            .and_then(|v| v.as_str())
            .unwrap_or("Nano Banana 2")
            .to_string();
        normalize_image_model_label(&raw)
    });

    let aspect_label = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("aspectRatio")
            .and_then(|v| v.as_str())
            .unwrap_or("4:5")
            .to_string()
    });

    let resolution_label = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("resolution")
            .and_then(|v| v.as_str())
            .unwrap_or("2K")
            .to_string()
    });

    let batch_count = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("batchSize")
            .and_then(|v| v.as_u64())
            .unwrap_or(4)
            .clamp(1, 4)
    });

    let generated_images = Memo::new(move |_| {
        let n = current_node.get();
        collect_json_strings(n.outputs.as_ref().and_then(|o| o.get("out_image")))
    });

    let primary_index = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("primaryIndex")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize
    });

    let ref_images = {
        let nid = node_id.clone();
        Memo::new(move |_| {
            let mut refs = collect_json_strings(current_node.get().data.get("referenceImages"));
            for up in collect_upstream_strings(&store, &nid, "in_image") {
                if !refs.contains(&up) {
                    refs.push(up);
                }
            }
            refs
        })
    };

    let prompt_text = {
        let nid = node_id.clone();
        Memo::new(move |_| {
            let local = current_node
                .get()
                .data
                .get("prompt")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if !local.trim().is_empty() {
                local
            } else {
                first_upstream_string(&store, &nid, "in_text")
                    .or_else(|| first_upstream_string(&store, &nid, "in_list"))
                    .unwrap_or_default()
            }
        })
    };

    let is_running = Memo::new(move |_| current_node.get().status == NodeStatus::Running);

    let status_msg = Memo::new(move |_| current_node.get().status_message.unwrap_or_default());

    let error_msg = Memo::new(move |_| {
        let n = current_node.get();
        if n.status == NodeStatus::Error {
            n.status_message
        } else {
            None
        }
    });

    let nid_batch = node_id.clone();
    let nid_ref = node_id.clone();
    let nid_prompt = node_id.clone();
    let nid_run = node_id.clone();
    let nid_retry = node_id.clone();
    let nid_select_img = node_id.clone();

    let on_ref_file_change = move |ev: web_sys::Event| {
        let Some(input) = ev
            .target()
            .and_then(|t| t.dyn_into::<HtmlInputElement>().ok())
        else {
            return;
        };
        let Some(files) = input.files() else {
            return;
        };
        let Some(file) = files.item(0) else {
            return;
        };
        let nid = nid_ref.clone();
        spawn_local(async move {
            match read_file_as_data_url(&file).await {
                Ok(data_url) => match resize_to_jpeg_base64(&data_url).await {
                    Ok(b64) => {
                        let preview = format!("data:image/jpeg;base64,{b64}");
                        let mut existing = live_node_untracked(&store, &nid)
                            .map(|n| collect_json_strings(n.data.get("referenceImages")))
                            .unwrap_or_default();
                        if !existing.contains(&preview) {
                            existing.push(preview);
                        }
                        existing.truncate(4);
                        store.update_node_data(
                            &nid,
                            serde_json::json!({ "referenceImages": existing }),
                        );
                        app_state.notify("Reference added to Flow Image", false);
                    }
                    Err(e) => app_state.notify(e, true),
                },
                Err(e) => app_state.notify(e, true),
            }
        });
    };

    view! {
        <div
            style="position:relative;width:100%;display:flex;flex-direction:column;gap:10px;"
            on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            // Single-line header pills
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;padding-bottom:8px;border-bottom:1px solid #2A2A2E;white-space:nowrap;">
                <div style="display:flex;align-items:center;gap:5px;min-width:0;">
                    <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="#60A5FA" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" style="flex-shrink:0;">
                        <rect width="18" height="18" x="3" y="3" rx="2" ry="2"></rect>
                        <circle cx="9" cy="9" r="2"></circle>
                        <path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"></path>
                    </svg>
                    <span style="font-size:11px;font-weight:600;color:#F4F4F5;overflow:hidden;text-overflow:ellipsis;">
                        {move || current_node.get().title}
                    </span>
                </div>

                <div style="display:flex;align-items:center;gap:4px;flex-shrink:0;">
                    <button
                        type="button"
                        title="Open Generator Inspector"
                        style="padding:2px 6px;border-radius:5px;background-color:#25252B;border:1px solid #34343B;font-size:10px;font-weight:500;color:#E4E4E7;cursor:pointer;white-space:nowrap;"
                        on:click=move |_| inspector_open.update(|v| *v = !*v)
                    >
                        {move || format!("{} ▾", model_label.get())}
                    </button>
                    <span style="padding:2px 6px;border-radius:5px;background-color:#25252B;font-family:var(--font-mono);font-size:10px;color:#D4D4D8;">
                        {move || aspect_label.get()}
                    </span>
                    <span style="padding:2px 6px;border-radius:5px;background-color:#25252B;font-family:var(--font-mono);font-size:10px;color:#D4D4D8;">
                        {move || resolution_label.get()}
                    </span>
                    <button
                        type="button"
                        title="Cycle Batch Count (1..4)"
                        style="padding:2px 6px;border-radius:5px;border:none;background-color:#1E2538;font-family:var(--font-mono);font-size:10px;font-weight:600;color:#60A5FA;cursor:pointer;"
                        on:click=move |_| {
                            let cur = live_node_untracked(&store, &nid_batch)
                                .and_then(|n| n.data.get("batchSize").and_then(|v| v.as_u64()))
                                .unwrap_or(4);
                            let next = if cur >= 4 { 1 } else { cur + 1 };
                            store.update_node_data(&nid_batch, serde_json::json!({ "batchSize": next }));
                        }
                    >
                        {move || format!("x{}", batch_count.get())}
                    </button>
                    <button
                        type="button"
                        title="Generator Inspector"
                        style=move || if inspector_open.get() {
                            "width:22px;height:22px;border-radius:5px;border:1px solid #3B82F6;background-color:#1E2538;color:#F4F4F5;display:inline-flex;align-items:center;justify-content:center;cursor:pointer;"
                        } else {
                            "width:22px;height:22px;border-radius:5px;border:1px solid #34343B;background-color:#2C2C34;color:#F4F4F5;display:inline-flex;align-items:center;justify-content:center;cursor:pointer;"
                        }
                        on:click=move |_| inspector_open.update(|v| *v = !*v)
                    >
                        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M20 7h-9"></path>
                            <path d="M14 17H5"></path>
                            <circle cx="17" cy="17" r="3"></circle>
                            <circle cx="7" cy="7" r="3"></circle>
                        </svg>
                    </button>
                </div>
            </div>

            // 2x2 generated output grid (#1..#4)
            <div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px;">
                {(0..4usize).map(|idx| {
                    let nid_sel = nid_select_img.clone();
                    view! {
                        {move || {
                            let imgs = generated_images.get();
                            let prim = primary_index.get();
                            if let Some(url) = imgs.get(idx).cloned() {
                                let is_prim = prim == idx;
                                let border = if is_prim {
                                    "border:1.5px solid #3B82F6;"
                                } else {
                                    "border:1px solid #34343B;"
                                };
                                let nid_click = nid_sel.clone();
                                view! {
                                    <button
                                        type="button"
                                        title=format!("Select output #{}", idx + 1)
                                        style=format!(
                                            "position:relative;height:88px;width:100%;padding:0;border-radius:9px;overflow:hidden;background-color:#141416;cursor:pointer;{}",
                                            border
                                        )
                                        on:click=move |_| {
                                            let mut reordered = live_node_untracked(&store, &nid_click)
                                                .map(|n| collect_json_strings(n.outputs.as_ref().and_then(|o| o.get("out_image"))))
                                                .unwrap_or_default();
                                            if idx < reordered.len() {
                                                let chosen = reordered.remove(idx);
                                                reordered.insert(0, chosen);
                                                store.update_node_data(
                                                    &nid_click,
                                                    serde_json::json!({ "primaryIndex": 0 }),
                                                );
                                                store.set_node_status(
                                                    &nid_click,
                                                    NodeStatus::Success,
                                                    Some(format!("Primary image #{} selected", idx + 1)),
                                                    Some(serde_json::json!({ "out_image": reordered })),
                                                );
                                            } else {
                                                store.update_node_data(
                                                    &nid_click,
                                                    serde_json::json!({ "primaryIndex": idx }),
                                                );
                                            }
                                        }
                                    >
                                        <img
                                            src=url
                                            alt=format!("Gen {}", idx + 1)
                                            style="width:100%;height:100%;object-fit:cover;display:block;"
                                        />
                                        <span style="position:absolute;left:6px;bottom:6px;padding:2px 6px;border-radius:4px;background-color:rgba(20,20,20,0.88);font-family:var(--font-mono);font-size:9px;color:#F4F4F5;">
                                            {format!("#{}", idx + 1)}
                                        </span>
                                    </button>
                                }
                                .into_any()
                            } else {
                                view! {
                                    <div style="position:relative;height:88px;border-radius:9px;border:1px dashed #2E2E34;background-color:#161618;display:flex;align-items:center;justify-content:center;">
                                        <span style="font-family:var(--font-mono);font-size:10px;color:#52525B;">
                                            {format!("#{}", idx + 1)}
                                        </span>
                                    </div>
                                }
                                .into_any()
                            }
                        }}
                    }
                }).collect_view()}
            </div>

            // Multi-reference thumbnail strip + inline prompt bar + #FF7A1A Run button
            <div style="display:flex;align-items:center;gap:6px;padding-top:2px;">
                <input
                    node_ref=ref_file_input
                    type="file"
                    accept="image/*"
                    style="display:none;"
                    on:change=on_ref_file_change
                />

                <div style="display:flex;align-items:center;gap:4px;flex-shrink:0;">
                    {move || {
                        ref_images
                            .get()
                            .into_iter()
                            .take(3)
                            .map(|url| {
                                view! {
                                    <img
                                        src=url
                                        alt="Ref"
                                        style="width:30px;height:30px;border-radius:6px;object-fit:cover;border:1px solid #3B82F6;display:block;"
                                    />
                                }
                            })
                            .collect_view()
                    }}
                    <button
                        type="button"
                        title="Attach Reference Image"
                        style="width:30px;height:30px;border-radius:6px;background-color:#25252A;border:1px dashed #3D3D44;color:#94949E;font-size:12px;display:inline-flex;align-items:center;justify-content:center;cursor:pointer;"
                        on:click=move |_| {
                            if let Some(el) = ref_file_input.get_untracked() {
                                el.click();
                            }
                        }
                    >
                        "+"
                    </button>
                </div>

                <input
                    type="text"
                    class="node-input-field"
                    style="flex:1;min-width:0;height:30px;padding:0 9px;font-size:10px;background-color:#161618;border:1px solid #2C2C32;border-radius:8px;color:#D4D4D8;"
                    placeholder="Macro editorial prompt or connect T port..."
                    prop:value=move || prompt_text.get()
                    on:input=move |ev| {
                        let val = event_target_value(&ev);
                        store.update_node_data(&nid_prompt, serde_json::json!({ "prompt": val }));
                    }
                />

                <button
                    type="button"
                    disabled=move || is_running.get()
                    style="height:30px;padding:0 10px;border-radius:8px;border:none;background-color:#FF7A1A;color:#0A0809;font-size:11px;font-weight:600;display:inline-flex;align-items:center;gap:4px;flex-shrink:0;cursor:pointer;"
                    on:click=move |_| on_run_node.run(nid_run.clone())
                >
                    <svg width="11" height="11" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <polygon points="6 3 20 12 6 21 6 3"></polygon>
                    </svg>
                    <span>{move || if is_running.get() { "Running" } else { "Run" }}</span>
                </button>
            </div>

            // Running progress footer
            <Show when=move || is_running.get()>
                <div style="display:flex;flex-direction:column;gap:4px;">
                    <div style="height:3px;width:100%;border-radius:9999px;background-color:#25252B;overflow:hidden;">
                        <div style="height:100%;width:60%;background-color:#FF7A1A;border-radius:9999px;"></div>
                    </div>
                    <div style="font-family:var(--font-mono);font-size:10px;color:#FF7A1A;">
                        {move || {
                            let m = status_msg.get();
                            if m.is_empty() { "Rendering...".to_string() } else { m }
                        }}
                    </div>
                </div>
            </Show>

            // Error retry strip
            {move || {
                error_msg.get().map(|err| {
                    let nid_r = nid_retry.clone();
                    view! {
                        <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;padding:6px 8px;border-radius:7px;background-color:#2D1A1E;border:1px solid #522932;font-size:10px;color:#FB7185;">
                            <span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">{err}</span>
                            <button
                                type="button"
                                style="padding:2px 7px;border-radius:5px;border:1px solid #FB7185;background-color:#1E1215;color:#F4F4F5;font-size:10px;font-weight:600;flex-shrink:0;cursor:pointer;"
                                on:click=move |_| on_run_node.run(nid_r.clone())
                            >
                                "Retry"
                            </button>
                        </div>
                    }
                })
            }}

            // Docked 276px Generator Inspector Popover
            <Show when=move || inspector_open.get()>
                <div style="position:absolute;left:calc(100% + 14px);top:-10px;z-index:45;">
                    <GeneratorInspectorPopover
                        node=current_node.get()
                        store=store
                        on_close=Callback::new(move |_| inspector_open.set(false))
                    />
                </div>
            </Show>
        </div>
    }
}

#[component]
fn FlowVideoBody(
    node: CanvasNode,
    store: GraphStore,
    #[allow(unused_variables)] app_state: AppState,
    on_run_node: Callback<String>,
) -> impl IntoView {
    let node_id = node.id.clone();
    let fallback = node.clone();
    let inspector_open = RwSignal::new(false);

    let current_node = {
        let nid = node_id.clone();
        let fb = fallback.clone();
        Memo::new(move |_| live_node(&store, &nid, &fb))
    };

    let model_label = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("model")
            .and_then(|v| v.as_str())
            .unwrap_or("Veo 3.1")
            .to_string()
    });

    let aspect_label = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("aspectRatio")
            .and_then(|v| v.as_str())
            .unwrap_or("16:9")
            .to_string()
    });

    let duration_label = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("duration")
            .and_then(|v| v.as_str())
            .unwrap_or("10s")
            .to_string()
    });

    let resolution_label = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("resolution")
            .and_then(|v| v.as_str())
            .unwrap_or("1080p")
            .to_string()
    });

    let sound_on = Memo::new(move |_| {
        current_node
            .get()
            .data
            .get("sound")
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    });

    let video_url = Memo::new(move |_| {
        current_node
            .get()
            .outputs
            .as_ref()
            .and_then(|o| o.get("out_video"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string()
    });

    let start_frame_preview = {
        let nid = node_id.clone();
        Memo::new(move |_| first_upstream_string(&store, &nid, "in_start"))
    };

    let prompt_text = {
        let nid = node_id.clone();
        Memo::new(move |_| {
            let local = current_node
                .get()
                .data
                .get("prompt")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if !local.trim().is_empty() {
                local
            } else {
                first_upstream_string(&store, &nid, "in_text").unwrap_or_default()
            }
        })
    };

    let is_running = Memo::new(move |_| current_node.get().status == NodeStatus::Running);

    let error_msg = Memo::new(move |_| {
        let n = current_node.get();
        if n.status == NodeStatus::Error {
            n.status_message
        } else {
            None
        }
    });

    let nid_sound = node_id.clone();
    let nid_prompt = node_id.clone();
    let nid_run = node_id.clone();
    let nid_retry = node_id.clone();

    view! {
        <div
            style="position:relative;width:100%;display:flex;flex-direction:column;gap:10px;"
            on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            // Header pills (Veo 3.1, 16:9, 10s, Sound On/Off)
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;padding-bottom:8px;border-bottom:1px solid #2A2A2E;white-space:nowrap;">
                <div style="display:flex;align-items:center;gap:5px;min-width:0;">
                    <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="#34D399" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" style="flex-shrink:0;">
                        <path d="m16 13 5.223 3.482a.5.5 0 0 0 .777-.416V7.87a.5.5 0 0 0-.752-.432L16 10.5"></path>
                        <rect x="2" y="6" width="14" height="12" rx="2"></rect>
                    </svg>
                    <span style="font-size:11px;font-weight:600;color:#F4F4F5;overflow:hidden;text-overflow:ellipsis;">
                        {move || current_node.get().title}
                    </span>
                </div>

                <div style="display:flex;align-items:center;gap:4px;flex-shrink:0;">
                    <button
                        type="button"
                        title="Open Video Inspector"
                        style="padding:2px 6px;border-radius:5px;border:none;background-color:#152B23;font-size:10px;font-weight:600;color:#34D399;cursor:pointer;"
                        on:click=move |_| inspector_open.update(|v| *v = !*v)
                    >
                        {move || format!("{} ▾", model_label.get())}
                    </button>
                    <span style="padding:2px 6px;border-radius:5px;background-color:#25252B;font-family:var(--font-mono);font-size:10px;color:#D4D4D8;">
                        {move || aspect_label.get()}
                    </span>
                    <span style="padding:2px 6px;border-radius:5px;background-color:#25252B;font-family:var(--font-mono);font-size:10px;color:#D4D4D8;">
                        {move || duration_label.get()}
                    </span>
                    <button
                        type="button"
                        title="Toggle Sound"
                        style=move || if sound_on.get() {
                            "padding:2px 6px;border-radius:5px;border:none;background-color:#25252B;font-size:10px;color:#34D399;display:inline-flex;align-items:center;gap:3px;cursor:pointer;"
                        } else {
                            "padding:2px 6px;border-radius:5px;border:none;background-color:#25252B;font-size:10px;color:#94949E;display:inline-flex;align-items:center;gap:3px;cursor:pointer;"
                        }
                        on:click=move |_| {
                            let cur = live_node_untracked(&store, &nid_sound)
                                .and_then(|n| n.data.get("sound").and_then(|v| v.as_bool()))
                                .unwrap_or(true);
                            store.update_node_data(&nid_sound, serde_json::json!({ "sound": !cur }));
                        }
                    >
                        <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"></polygon>
                            <Show when=move || sound_on.get()>
                                <path d="M15.54 8.46a5 5 0 0 1 0 7.07"></path>
                            </Show>
                        </svg>
                        <span>{move || if sound_on.get() { "On" } else { "Off" }}</span>
                    </button>
                </div>
            </div>

            // 16:9 preview player + timecode overlay
            <div style="position:relative;width:100%;aspect-ratio:16 / 9;border-radius:10px;overflow:hidden;border:1px solid #2E2E34;background-color:#141416;">
                {move || {
                    let vurl = video_url.get();
                    let dur = duration_label.get();
                    let res = resolution_label.get();
                    if !vurl.is_empty() && (vurl.ends_with(".mp4") || vurl.contains("video")) {
                        view! {
                            <video
                                src=vurl
                                controls=true
                                style="width:100%;height:100%;object-fit:cover;display:block;background-color:#141416;"
                            ></video>
                        }
                        .into_any()
                    } else if !vurl.is_empty() {
                        view! {
                            <img
                                src=vurl
                                alt="Veo 3.1 Video Preview"
                                style="width:100%;height:100%;object-fit:cover;display:block;"
                            />
                        }
                        .into_any()
                    } else if let Some(start_img) = start_frame_preview.get() {
                        view! {
                            <img
                                src=start_img
                                alt="Start Frame Preview"
                                style="width:100%;height:100%;object-fit:cover;display:block;opacity:0.85;"
                            />
                        }
                        .into_any()
                    } else {
                        view! {
                            <div style="width:100%;height:100%;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:8px;background-color:#141416;">
                                <div style="width:38px;height:38px;border-radius:9999px;background-color:#F4F4F5;color:#141414;display:flex;align-items:center;justify-content:center;">
                                    <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" style="margin-left:2px;">
                                        <polygon points="6 3 20 12 6 21 6 3"></polygon>
                                    </svg>
                                </div>
                                <span style="font-size:10px;color:#94949E;">{format!("Veo 3.1 · {dur} · {res}")}</span>
                            </div>
                        }
                        .into_any()
                    }
                }}

                <div style="position:absolute;left:8px;right:8px;bottom:8px;display:flex;align-items:center;justify-content:space-between;padding:4px 8px;border-radius:6px;background-color:rgba(20,20,20,0.88);font-family:var(--font-mono);font-size:10px;color:#F4F4F5;pointer-events:none;">
                    <span>
                        {move || {
                            let d_secs = duration_label.get().trim_end_matches('s').parse::<u32>().unwrap_or(10);
                            format!("00:00 / 00:{:02}", d_secs)
                        }}
                    </span>
                    <span>{move || format!("{} · 24fps", resolution_label.get())}</span>
                </div>
            </div>

            // Inline prompt bar + Render button
            <div style="display:flex;align-items:center;gap:6px;">
                <input
                    type="text"
                    class="node-input-field"
                    style="flex:1;min-width:0;height:30px;padding:0 9px;font-size:10px;background-color:#161618;border:1px solid #2C2C32;border-radius:8px;color:#D4D4D8;"
                    placeholder="Slow dolly push-in, rain reflections, ambient street audio..."
                    prop:value=move || prompt_text.get()
                    on:input=move |ev| {
                        let val = event_target_value(&ev);
                        store.update_node_data(&nid_prompt, serde_json::json!({ "prompt": val }));
                    }
                />
                <button
                    type="button"
                    disabled=move || is_running.get()
                    style="height:30px;padding:0 11px;border-radius:8px;border:none;background-color:#27272D;color:#F4F4F5;font-size:11px;font-weight:500;flex-shrink:0;cursor:pointer;"
                    on:click=move |_| on_run_node.run(nid_run.clone())
                >
                    {move || if is_running.get() { "Rendering..." } else { "Render" }}
                </button>
            </div>

            // Error retry strip
            {move || {
                error_msg.get().map(|err| {
                    let nid_r = nid_retry.clone();
                    view! {
                        <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;padding:6px 8px;border-radius:7px;background-color:#2D1A1E;border:1px solid #522932;font-size:10px;color:#FB7185;">
                            <span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">{err}</span>
                            <button
                                type="button"
                                style="padding:2px 7px;border-radius:5px;border:1px solid #FB7185;background-color:#1E1215;color:#F4F4F5;font-size:10px;font-weight:600;flex-shrink:0;cursor:pointer;"
                                on:click=move |_| on_run_node.run(nid_r.clone())
                            >
                                "Retry"
                            </button>
                        </div>
                    }
                })
            }}

            // Docked 276px Generator Inspector Popover
            <Show when=move || inspector_open.get()>
                <div style="position:absolute;left:calc(100% + 14px);top:-10px;z-index:45;">
                    <GeneratorInspectorPopover
                        node=current_node.get()
                        store=store
                        on_close=Callback::new(move |_| inspector_open.set(false))
                    />
                </div>
            </Show>
        </div>
    }
}

#[component]
pub fn GeneratorInspectorPopover(
    node: CanvasNode,
    store: GraphStore,
    on_close: Callback<()>,
) -> impl IntoView {
    let node_id = node.id.clone();
    let kind = node.kind;
    let fallback = node.clone();

    let current_node = {
        let nid = node_id.clone();
        let fb = fallback.clone();
        move || live_node(&store, &nid, &fb)
    };

    let current_model = {
        let cn = current_node.clone();
        move || {
            let def = if kind == NodeKind::FlowVideo {
                "Veo 3.1"
            } else {
                "Nano Banana 2"
            };
            let raw = cn()
                .data
                .get("model")
                .and_then(|v| v.as_str())
                .unwrap_or(def)
                .to_string();
            if kind == NodeKind::FlowVideo {
                raw
            } else {
                normalize_image_model_label(&raw)
            }
        }
    };

    let current_style = {
        let cn = current_node.clone();
        move || {
            cn().data
                .get("stylePreset")
                .and_then(|v| v.as_str())
                .unwrap_or("Editorial")
                .to_string()
        }
    };

    let current_ref_token = {
        let cn = current_node.clone();
        move || {
            cn().data
                .get("refToken")
                .and_then(|v| v.as_str())
                .unwrap_or("@watch_01")
                .to_string()
        }
    };

    let current_aspect = {
        let cn = current_node.clone();
        move || {
            cn().data
                .get("aspectRatio")
                .and_then(|v| v.as_str())
                .unwrap_or(if kind == NodeKind::FlowVideo {
                    "16:9"
                } else {
                    "4:5"
                })
                .to_string()
        }
    };

    let current_res = {
        let cn = current_node.clone();
        move || {
            cn().data
                .get("resolution")
                .and_then(|v| v.as_str())
                .unwrap_or(if kind == NodeKind::FlowVideo {
                    "1080p"
                } else {
                    "2K"
                })
                .to_string()
        }
    };

    let current_duration = {
        let cn = current_node.clone();
        move || {
            cn().data
                .get("duration")
                .and_then(|v| v.as_str())
                .unwrap_or("10s")
                .to_string()
        }
    };

    let nid_style = node_id.clone();
    let nid_ref = node_id.clone();

    view! {
        <section
            aria-label="Generator Inspector Popover"
            class="surface-panel"
            style="width:276px;padding:14px;display:flex;flex-direction:column;gap:12px;"
            on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            // Header
            <div style="display:flex;align-items:center;justify-content:space-between;padding-bottom:8px;border-bottom:1px solid #27272B;">
                <div style="display:flex;align-items:center;gap:7px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#60A5FA" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M20 7h-9"></path>
                        <path d="M14 17H5"></path>
                        <circle cx="17" cy="17" r="3"></circle>
                        <circle cx="7" cy="7" r="3"></circle>
                    </svg>
                    <span style="font-size:12px;font-weight:600;color:#F4F4F5;">"Generator Inspector"</span>
                </div>
                <div style="display:flex;align-items:center;gap:6px;">
                    <span style="font-family:var(--font-mono);font-size:10px;color:#94949E;">{node.title}</span>
                    <button
                        type="button"
                        title="Close Inspector"
                        style="width:20px;height:20px;border-radius:6px;border:1px solid #2D2D31;background-color:#242428;color:#A1A1AA;font-size:11px;display:inline-flex;align-items:center;justify-content:center;cursor:pointer;"
                        on:click=move |_| on_close.run(())
                    >
                        "×"
                    </button>
                </div>
            </div>

            // Model Picker
            <div style="display:flex;flex-direction:column;gap:4px;">
                <div style="font-size:10px;font-weight:600;text-transform:uppercase;letter-spacing:0.06em;color:#94949E;">
                    "Model"
                </div>
                <div style="display:flex;flex-direction:column;gap:4px;">
                    {(if kind == NodeKind::FlowVideo { VIDEO_MODELS } else { IMAGE_MODELS })
                        .iter()
                        .map(|(m_name, badge)| {
                            let m_val = (*m_name).to_string();
                            let m_click = m_val.clone();
                            let nid_m = node_id.clone();
                            let cm = current_model.clone();
                            view! {
                                <button
                                    type="button"
                                    style=move || {
                                        if cm() == m_val {
                                            "width:100%;display:flex;align-items:center;justify-content:space-between;padding:6px 10px;border-radius:8px;background-color:#26262C;border:1px solid #3B82F6;font-size:11px;font-weight:500;color:#F4F4F5;cursor:pointer;"
                                        } else {
                                            "width:100%;display:flex;align-items:center;justify-content:space-between;padding:6px 10px;border-radius:8px;background-color:#161618;border:1px solid #2C2C32;font-size:11px;color:#D4D4D8;cursor:pointer;"
                                        }
                                    }
                                    on:click=move |_| {
                                        let next_model = m_click.clone();
                                        store.update_node_data(&nid_m, serde_json::json!({ "model": next_model }));
                                    }
                                >
                                    <span>{*m_name}</span>
                                    <span style="font-family:var(--font-mono);font-size:9px;color:#60A5FA;">{*badge}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </div>

            // Style & @Reference slot (hidden for FlowVideo)
            {(kind != NodeKind::FlowVideo).then(|| {
                view! {
                    <div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px;">
                        <div>
                            <div style="font-size:10px;color:#94949E;margin-bottom:4px;">"Style"</div>
                            <select
                                class="node-input-field"
                                style="height:28px;padding:0 6px;font-size:11px;background-color:#242428;border:1px solid #323237;border-radius:8px;color:#F4F4F5;"
                                prop:value=current_style.clone()
                                on:change=move |ev| {
                                    let val = event_target_value(&ev);
                                    store.update_node_data(&nid_style, serde_json::json!({ "stylePreset": val }));
                                }
                            >
                                {STYLE_OPTIONS.iter().map(|s| view! { <option value=*s>{*s}</option> }).collect_view()}
                            </select>
                        </div>

                        <div>
                            <div style="font-size:10px;color:#94949E;margin-bottom:4px;">"@Reference"</div>
                            <input
                                type="text"
                                class="node-input-field"
                                style="height:28px;padding:0 8px;font-family:var(--font-mono);font-size:11px;background-color:#242428;border:1px solid #323237;border-radius:8px;color:#60A5FA;"
                                prop:value=current_ref_token.clone()
                                on:input=move |ev| {
                                    let val = event_target_value(&ev);
                                    store.update_node_data(&nid_ref, serde_json::json!({ "refToken": val }));
                                }
                            />
                        </div>
                    </div>
                }
            })}

            // Aspect Ratio Grid
            <div style="display:flex;flex-direction:column;gap:4px;">
                <div style="font-size:10px;font-weight:600;text-transform:uppercase;letter-spacing:0.06em;color:#94949E;">
                    "Aspect Ratio"
                </div>
                <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:6px;">
                    {ASPECT_RATIOS.iter().map(|ratio| {
                        let r_val = (*ratio).to_string();
                        let r_click = r_val.clone();
                        let nid_r = node_id.clone();
                        let ca = current_aspect.clone();
                        view! {
                            <button
                                type="button"
                                style=move || {
                                    if ca() == r_val {
                                        "padding:6px 0;border-radius:7px;background-color:#1E2538;border:1px solid #3B82F6;font-family:var(--font-mono);font-size:10px;font-weight:600;color:#F4F4F5;cursor:pointer;"
                                    } else {
                                        "padding:6px 0;border-radius:7px;background-color:#242428;border:1px solid #323237;font-family:var(--font-mono);font-size:10px;color:#D4D4D8;cursor:pointer;"
                                    }
                                }
                                on:click=move |_| {
                                    store.update_node_data(&nid_r, serde_json::json!({ "aspectRatio": r_click.clone() }));
                                }
                            >
                                {*ratio}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </div>

            // Resolution Pills (+ Duration for Video)
            <div style="display:flex;flex-direction:column;gap:4px;">
                <div style="font-size:10px;font-weight:600;text-transform:uppercase;letter-spacing:0.06em;color:#94949E;">
                    "Resolution"
                </div>
                {if kind == NodeKind::FlowVideo {
                    view! {
                        <div style="display:flex;flex-direction:column;gap:8px;">
                            <div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:6px;">
                                {VIDEO_RESOLUTIONS.iter().map(|res| {
                                    let r_val = (*res).to_string();
                                    let r_click = r_val.clone();
                                    let nid_res = node_id.clone();
                                    let cr = current_res.clone();
                                    view! {
                                        <button
                                            type="button"
                                            style=move || {
                                                if cr() == r_val {
                                                    "padding:6px 0;border-radius:7px;background-color:#1E2538;border:1px solid #3B82F6;font-family:var(--font-mono);font-size:10px;font-weight:600;color:#F4F4F5;cursor:pointer;"
                                                } else {
                                                    "padding:6px 0;border-radius:7px;background-color:#242428;border:1px solid #323237;font-family:var(--font-mono);font-size:10px;color:#D4D4D8;cursor:pointer;"
                                                }
                                            }
                                            on:click=move |_| {
                                                store.update_node_data(&nid_res, serde_json::json!({ "resolution": r_click.clone() }));
                                            }
                                        >
                                            {*res}
                                        </button>
                                    }
                                }).collect_view()}
                            </div>

                            <div style="font-size:10px;font-weight:600;text-transform:uppercase;letter-spacing:0.06em;color:#94949E;">
                                "Duration"
                            </div>
                            <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:6px;">
                                {VIDEO_DURATIONS.iter().map(|dur| {
                                    let d_val = (*dur).to_string();
                                    let d_click = d_val.clone();
                                    let nid_dur = node_id.clone();
                                    let cd = current_duration.clone();
                                    view! {
                                        <button
                                            type="button"
                                            style=move || {
                                                if cd() == d_val {
                                                    "padding:6px 0;border-radius:7px;background-color:#152B23;border:1px solid #34D399;font-family:var(--font-mono);font-size:10px;font-weight:600;color:#34D399;cursor:pointer;"
                                                } else {
                                                    "padding:6px 0;border-radius:7px;background-color:#242428;border:1px solid #323237;font-family:var(--font-mono);font-size:10px;color:#D4D4D8;cursor:pointer;"
                                                }
                                            }
                                            on:click=move |_| {
                                                store.update_node_data(&nid_dur, serde_json::json!({ "duration": d_click.clone() }));
                                            }
                                        >
                                            {*dur}
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:6px;">
                            {IMAGE_RESOLUTIONS.iter().map(|res| {
                                let r_val = (*res).to_string();
                                let r_click = r_val.clone();
                                let nid_res = node_id.clone();
                                let cr = current_res.clone();
                                view! {
                                    <button
                                        type="button"
                                        style=move || {
                                            if cr() == r_val {
                                                "padding:6px 0;border-radius:7px;background-color:#1E2538;border:1px solid #3B82F6;font-family:var(--font-mono);font-size:10px;font-weight:600;color:#F4F4F5;cursor:pointer;"
                                            } else {
                                                "padding:6px 0;border-radius:7px;background-color:#242428;border:1px solid #323237;font-family:var(--font-mono);font-size:10px;color:#D4D4D8;cursor:pointer;"
                                            }
                                        }
                                        on:click=move |_| {
                                            store.update_node_data(&nid_res, serde_json::json!({ "resolution": r_click.clone() }));
                                        }
                                    >
                                        {*res}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    }.into_any()
                }}
            </div>
        </section>
    }
}

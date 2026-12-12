use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::api::{generate_for_image, generate_magic_batch};
use crate::bridge::fetch_image_base64;
use crate::nodes::dag_runner::resolve_node_inputs;
use crate::nodes::graph_state::{CanvasNode, GraphStore, NodeKind, NodeStatus};
use crate::state::{AppState, EnhanceOptions, GenMode, PromptResult};

const STYLE_PRESET_OPTIONS: &[(&str, &str)] = &[
    ("Auto", "Auto / Match Reference"),
    ("Editorial", "Editorial"),
    ("Product Macro", "Product Macro"),
    ("Architectural", "Architectural"),
];

const ACCENT_COLORS: &[(&str, &str)] = &[
    ("#3B82F6", "Cobalt"),
    ("#8B5CF6", "Violet"),
    ("#FF7A1A", "Caelum Orange"),
    ("#34D399", "Emerald"),
    ("#FBBF24", "Amber"),
];

#[derive(Clone)]
struct MagicVariationItem {
    title: String,
    prompt: String,
}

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

fn extract_magic_variations(node: &CanvasNode) -> Vec<MagicVariationItem> {
    let Some(arr) = node.data.get("variations").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    arr.iter()
        .enumerate()
        .filter_map(|(idx, item)| {
            if let Some(s) = item.as_str() {
                let clean = s.trim();
                if clean.is_empty() {
                    return None;
                }
                return Some(MagicVariationItem {
                    title: format!("Variation {}", idx + 1),
                    prompt: clean.to_string(),
                });
            }
            let prompt = item
                .get("prompt")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let title = item
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if prompt.is_empty() && title.is_empty() {
                return None;
            }
            Some(MagicVariationItem {
                title: if title.is_empty() {
                    format!("Variation {}", idx + 1)
                } else {
                    title
                },
                prompt,
            })
        })
        .collect()
}

fn first_connected_input_text(store: &GraphStore, node_id: &str, port_id: &str) -> Option<String> {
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

#[component]
pub fn FloatingNodeToolbar(
    node_id: String,
    store: GraphStore,
    on_run: Callback<String>,
) -> impl IntoView {
    let show_color_menu = RwSignal::new(false);

    let nid_accent = node_id.clone();
    let current_accent = move || {
        store
            .pages
            .get()
            .into_iter()
            .find(|p| p.id == store.active_page_id.get())
            .and_then(|p| p.nodes.into_iter().find(|n| n.id == nid_accent))
            .and_then(|n| {
                n.data
                    .get("accentColor")
                    .and_then(|v| v.as_str())
                    .map(str::to_string)
            })
            .unwrap_or_else(|| "#8B5CF6".to_string())
    };

    let nid_edit = node_id.clone();
    let nid_color = node_id.clone();
    let nid_run = node_id.clone();
    let nid_dup = node_id.clone();
    let nid_del = node_id.clone();

    view! {
        <div
            class="surface-toolbar"
            style="position:absolute;left:50%;top:-40px;transform:translateX(-50%);padding:4px 8px;border-radius:9999px;display:inline-flex;align-items:center;gap:4px;z-index:30;white-space:nowrap;"
            on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            <button
                type="button"
                title="Prompt Editor"
                style="padding:4px 8px;border-radius:9999px;border:none;background:transparent;color:#F4F4F5;font-size:10px;font-weight:500;display:inline-flex;align-items:center;gap:4px;cursor:pointer;"
                on:click=move |_| {
                    let editing = live_node_untracked(&store, &nid_edit)
                        .and_then(|n| n.data.get("editing").and_then(|v| v.as_bool()))
                        .unwrap_or(false);
                    store.update_node_data(&nid_edit, serde_json::json!({ "editing": !editing }));
                }
            >
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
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
                <span>"Edit"</span>
            </button>

            <div style="position:relative;display:inline-flex;align-items:center;">
                <button
                    type="button"
                    title="Node Color"
                    style="width:24px;height:24px;border-radius:9999px;border:none;background:transparent;display:flex;align-items:center;justify-content:center;cursor:pointer;"
                    on:click=move |_| show_color_menu.update(|v| *v = !*v)
                >
                    <span
                        style=move || {
                            format!(
                                "width:12px;height:12px;border-radius:9999px;background-color:{};border:1px solid rgba(244,244,245,0.45);",
                                current_accent()
                            )
                        }
                    ></span>
                </button>
                <Show when=move || show_color_menu.get()>
                    <div
                        class="surface-toolbar"
                        style="position:absolute;top:30px;left:50%;transform:translateX(-50%);padding:4px 6px;border-radius:9999px;display:inline-flex;align-items:center;gap:5px;z-index:40;"
                    >
                        {ACCENT_COLORS.iter().map(|(hex, label)| {
                            let hex_str = (*hex).to_string();
                            let nid_c = nid_color.clone();
                            view! {
                                <button
                                    type="button"
                                    title=*label
                                    style=format!(
                                        "width:14px;height:14px;border-radius:9999px;background-color:{};border:1px solid #3D3D42;cursor:pointer;padding:0;",
                                        hex
                                    )
                                    on:click=move |_| {
                                        store.update_node_data(&nid_c, serde_json::json!({ "accentColor": hex_str }));
                                        show_color_menu.set(false);
                                    }
                                ></button>
                            }
                        }).collect_view()}
                    </div>
                </Show>
            </div>

            <button
                type="button"
                title="Run Node"
                style="width:24px;height:24px;border-radius:9999px;border:none;background:transparent;color:#FF7A1A;display:flex;align-items:center;justify-content:center;cursor:pointer;"
                on:click=move |_| on_run.run(nid_run.clone())
            >
                <svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <polygon points="6 3 20 12 6 21 6 3"></polygon>
                </svg>
            </button>

            <button
                type="button"
                title="Duplicate"
                style="width:24px;height:24px;border-radius:9999px;border:none;background:transparent;color:#A1A1AA;display:flex;align-items:center;justify-content:center;cursor:pointer;"
                on:click=move |_| {
                    if let Some(copy) = store.duplicate_node(&nid_dup) {
                        let mut next_sel = std::collections::HashSet::new();
                        next_sel.insert(copy.id);
                        store.selected_node_ids.set(next_sel);
                    }
                }
            >
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <rect width="14" height="14" x="8" y="8" rx="2" ry="2"></rect>
                    <path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"></path>
                </svg>
            </button>

            <button
                type="button"
                title="Delete"
                style="width:24px;height:24px;border-radius:9999px;border:none;background:transparent;color:#A1A1AA;display:flex;align-items:center;justify-content:center;cursor:pointer;"
                on:click=move |_| {
                    store.remove_node(&nid_del);
                }
            >
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M3 6h18"></path>
                    <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"></path>
                    <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"></path>
                </svg>
            </button>
        </div>
    }
}

#[component]
pub fn PromptNodeBody(node: CanvasNode, store: GraphStore, app_state: AppState) -> impl IntoView {
    match node.kind {
        NodeKind::PromptStudio => view! {
            <PromptStudioBody node=node store=store app_state=app_state />
        }
        .into_any(),
        NodeKind::MagicExpander => view! {
            <MagicExpanderBody node=node store=store app_state=app_state />
        }
        .into_any(),
        _ => view! { <div></div> }.into_any(),
    }
}

#[component]
fn PromptStudioBody(node: CanvasNode, store: GraphStore, app_state: AppState) -> impl IntoView {
    let node_id = node.id.clone();
    let fallback = node.clone();
    let enhancing = RwSignal::new(false);

    let current_node = {
        let nid = node_id.clone();
        let fb = fallback.clone();
        move || live_node(&store, &nid, &fb)
    };

    let style_val = {
        let cn = current_node.clone();
        move || {
            cn().data
                .get("stylePreset")
                .and_then(|v| v.as_str())
                .unwrap_or("Auto")
                .to_string()
        }
    };

    let pos_val = {
        let cn = current_node.clone();
        move || {
            cn().data
                .get("positive")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        }
    };

    let neg_val = {
        let cn = current_node.clone();
        move || {
            cn().data
                .get("negative")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        }
    };

    let nid_style = node_id.clone();
    let nid_pos = node_id.clone();
    let nid_neg = node_id.clone();
    let nid_enh = node_id.clone();

    let on_enhance = move |_| {
        if enhancing.get_untracked() {
            return;
        }
        let Some(live) = live_node_untracked(&store, &nid_enh) else {
            return;
        };

        let in_text = first_connected_input_text(&store, &nid_enh, "in_text");
        let in_image = first_connected_input_text(&store, &nid_enh, "in_image");
        let local_pos = live
            .data
            .get("positive")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let local_neg = live
            .data
            .get("negative")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let style = live
            .data
            .get("stylePreset")
            .and_then(|v| v.as_str())
            .unwrap_or("Auto")
            .to_string();

        if in_image.is_none() && local_pos.is_empty() && in_text.is_none() {
            app_state.notify("Enter a prompt or connect text/image input first", true);
            return;
        }

        enhancing.set(true);
        store.set_node_status(
            &nid_enh,
            NodeStatus::Running,
            Some("Enhancing...".to_string()),
            None,
        );

        let nid_task = nid_enh.clone();
        spawn_local(async move {
            let provider = app_state.provider.get_untracked();
            let model = app_state.active_model();
            let keys = app_state.active_keys();

            let res: Result<(String, String), String> = if let Some(img_url) = in_image {
                let raw_b64_res = if let Some(stripped) = img_url.strip_prefix("data:image/") {
                    Ok(stripped
                        .split_once("base64,")
                        .map(|(_, b)| b.to_string())
                        .unwrap_or_default())
                } else {
                    fetch_image_base64(&img_url).await.map(|fetched| {
                        fetched
                            .split_once("base64,")
                            .map(|(_, b)| b.to_string())
                            .unwrap_or(fetched)
                    })
                };

                match raw_b64_res {
                    Ok(raw_b64) if !raw_b64.is_empty() => {
                        let enhance_opts = EnhanceOptions {
                            custom_negative: local_neg.clone(),
                            ..EnhanceOptions::default()
                        };
                        generate_for_image(
                            provider,
                            &model,
                            &keys,
                            &raw_b64,
                            GenMode::Image,
                            &style,
                            &enhance_opts,
                        )
                        .await
                        .map(|(p, n)| {
                            let merged = match in_text {
                                Some(t) => format!("{t}, {p}"),
                                None => p,
                            };
                            (merged, n)
                        })
                    }
                    Ok(_) => Err("Failed to prepare reference image base64".to_string()),
                    Err(e) => Err(e),
                }
            } else {
                let base_seed = match (in_text, local_pos.is_empty()) {
                    (Some(t), false) => format!("{t}, {local_pos}"),
                    (Some(t), true) => t,
                    (None, false) => local_pos,
                    (None, true) => String::new(),
                };
                generate_magic_batch(provider, &model, &keys, &base_seed, 1, &style)
                    .await
                    .map(|items| {
                        if let Some(first) = items.into_iter().next() {
                            let neg = if local_neg.is_empty() {
                                first.negative_prompt
                            } else {
                                local_neg
                            };
                            (first.prompt, neg)
                        } else {
                            (base_seed, local_neg)
                        }
                    })
            };

            match res {
                Ok((pos, neg)) => {
                    store.update_node_data(
                        &nid_task,
                        serde_json::json!({
                            "positive": pos,
                            "negative": neg,
                        }),
                    );
                    store.set_node_status(
                        &nid_task,
                        NodeStatus::Success,
                        Some("8-Layer prompt enhanced".to_string()),
                        Some(serde_json::json!({
                            "out_text": pos,
                            "negative": neg,
                        })),
                    );
                    app_state.notify("8-Layer prompt enhanced", false);
                }
                Err(err) => {
                    store.set_node_status(&nid_task, NodeStatus::Error, Some(err.clone()), None);
                    app_state.notify(err, true);
                }
            }
            enhancing.set(false);
        });
    };

    view! {
        <div
            style="width:100%;display:flex;flex-direction:column;gap:10px;"
            on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;padding-bottom:8px;border-bottom:1px solid #2A2A2E;">
                <div style="display:flex;align-items:center;gap:6px;">
                    <span style="padding:2px 6px;border-radius:4px;background-color:#252035;color:#C084FC;font-family:var(--font-mono);font-size:9px;font-weight:600;">
                        "Forensic"
                    </span>
                    <span style="font-size:10px;font-family:var(--font-mono);color:#94949E;">
                        "584px · 8-Layer"
                    </span>
                </div>

                <div style="display:flex;align-items:center;gap:6px;">
                    <select
                        aria-label="Style Preset"
                        style="height:24px;padding:0 8px;border-radius:6px;background-color:#26262C;border:1px solid #34343B;color:#D4D4D8;font-size:10px;font-family:var(--font-sans);outline:none;cursor:pointer;"
                        prop:value=style_val
                        on:change=move |ev| {
                            let val = event_target_value(&ev);
                            store.update_node_data(&nid_style, serde_json::json!({ "stylePreset": val }));
                        }
                    >
                        {STYLE_PRESET_OPTIONS.iter().map(|(val, lbl)| {
                            view! {
                                <option value=*val>{*lbl}</option>
                            }
                        }).collect_view()}
                    </select>

                    <button
                        type="button"
                        disabled=move || enhancing.get()
                        style="height:24px;padding:0 9px;border-radius:6px;border:none;background-color:#FF7A1A;color:#0A0809;font-size:10px;font-weight:600;display:inline-flex;align-items:center;gap:4px;cursor:pointer;white-space:nowrap;"
                        on:click=on_enhance
                    >
                        <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="m21.64 3.64-1.28-1.28a1.21 1.21 0 0 0-1.72 0L2.36 18.64a1.21 1.21 0 0 0 0 1.72l1.28 1.28a1.2 1.2 0 0 0 1.72 0L21.64 5.36a1.2 1.2 0 0 0 0-1.72"></path>
                            <path d="m14 7 3 3"></path>
                            <path d="M5 6v4"></path>
                            <path d="M19 14v4"></path>
                            <path d="M10 2v2"></path>
                            <path d="M7 8H3"></path>
                            <path d="M21 16h-4"></path>
                            <path d="M11 3H9"></path>
                        </svg>
                        <span>{move || if enhancing.get() { "Enhancing..." } else { "Enhance" }}</span>
                    </button>
                </div>
            </div>

            <div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px;">
                <div class="surface-well" style="padding:10px;display:flex;flex-direction:column;gap:6px;">
                    <label style="font-family:var(--font-mono);font-size:9px;text-transform:uppercase;letter-spacing:0.06em;color:#60A5FA;">
                        "POS · 8-LAYER FORENSIC"
                    </label>
                    <textarea
                        rows="5"
                        class="node-textarea-field"
                        style="background-color:#141416;border-color:#2A2A30;font-size:11px;line-height:1.5;color:#E4E4E7;padding:7px 8px;"
                        placeholder="Subject, lens, lighting physics, materials, composition, color, atmosphere, quality..."
                        prop:value=pos_val
                        on:input=move |ev| {
                            let val = event_target_value(&ev);
                            store.update_node_data(&nid_pos, serde_json::json!({ "positive": val }));
                        }
                    ></textarea>
                </div>

                <div class="surface-well" style="padding:10px;display:flex;flex-direction:column;gap:6px;">
                    <label style="font-family:var(--font-mono);font-size:9px;text-transform:uppercase;letter-spacing:0.06em;color:#FB7185;">
                        "NEG · EXCLUSIONS"
                    </label>
                    <textarea
                        rows="5"
                        class="node-textarea-field"
                        style="background-color:#141416;border-color:#2A2A30;font-size:11px;line-height:1.5;color:#A1A1AA;padding:7px 8px;"
                        placeholder="neon glow, plastic reflections, watermark, distorted anatomy, blurry..."
                        prop:value=neg_val
                        on:input=move |ev| {
                            let val = event_target_value(&ev);
                            store.update_node_data(&nid_neg, serde_json::json!({ "negative": val }));
                        }
                    ></textarea>
                </div>
            </div>
        </div>
    }
}

#[component]
fn MagicExpanderBody(node: CanvasNode, store: GraphStore, app_state: AppState) -> impl IntoView {
    let node_id = node.id.clone();
    let fallback = node.clone();
    let expanding = RwSignal::new(false);

    let current_node = {
        let nid = node_id.clone();
        let fb = fallback.clone();
        move || live_node(&store, &nid, &fb)
    };

    let count_val = {
        let cn = current_node.clone();
        move || {
            cn().data
                .get("count")
                .and_then(|v| v.as_u64())
                .unwrap_or(6)
                .clamp(4, 10)
        }
    };

    let seed_val = {
        let cn = current_node.clone();
        move || {
            cn().data
                .get("seed")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        }
    };

    let variations_list = {
        let cn = current_node.clone();
        move || extract_magic_variations(&cn())
    };

    let nid_count = node_id.clone();
    let nid_seed = node_id.clone();
    let nid_expand = node_id.clone();

    let on_expand = move |_| {
        if expanding.get_untracked() {
            return;
        }
        let Some(live) = live_node_untracked(&store, &nid_expand) else {
            return;
        };

        let upstream = first_connected_input_text(&store, &nid_expand, "in_text");
        let local_seed = live
            .data
            .get("seed")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let idea = upstream.unwrap_or(local_seed);

        if idea.trim().is_empty() {
            app_state.notify("Enter a Seed concept or connect upstream text first", true);
            return;
        }

        let count = live
            .data
            .get("count")
            .and_then(|v| v.as_u64())
            .unwrap_or(6)
            .clamp(4, 10) as u8;
        let style = live
            .data
            .get("style")
            .and_then(|v| v.as_str())
            .unwrap_or("Photorealistic Editorial")
            .to_string();

        expanding.set(true);
        store.set_node_status(
            &nid_expand,
            NodeStatus::Running,
            Some("Expanding...".to_string()),
            None,
        );

        let nid_task = nid_expand.clone();
        spawn_local(async move {
            let provider = app_state.provider.get_untracked();
            let model = app_state.active_model();
            let keys = app_state.active_keys();

            match generate_magic_batch(provider, &model, &keys, &idea, count, &style).await {
                Ok(results) => {
                    let prompts: Vec<String> = results.iter().map(|r| r.prompt.clone()).collect();
                    let n = prompts.len();
                    let saved_vars: Vec<PromptResult> = results;
                    store.update_node_data(
                        &nid_task,
                        serde_json::json!({ "variations": saved_vars }),
                    );
                    store.set_node_status(
                        &nid_task,
                        NodeStatus::Success,
                        Some(format!("{n} variations")),
                        Some(serde_json::json!({ "out_list": prompts })),
                    );
                    app_state.notify(format!("Expanded {n} variations"), false);
                }
                Err(err) => {
                    store.set_node_status(&nid_task, NodeStatus::Error, Some(err.clone()), None);
                    app_state.notify(err, true);
                }
            }
            expanding.set(false);
        });
    };

    view! {
        <div
            style="width:100%;display:flex;flex-direction:column;gap:8px;"
            on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;">
                <button
                    type="button"
                    title="Cycle Variation Count (x4..x10)"
                    style="padding:2px 7px;border-radius:6px;border:1px solid #3B2E58;background-color:#252035;color:#C084FC;font-family:var(--font-mono);font-size:10px;font-weight:600;cursor:pointer;"
                    on:click=move |_| {
                        let cur = live_node_untracked(&store, &nid_count)
                            .and_then(|n| n.data.get("count").and_then(|v| v.as_u64()))
                            .unwrap_or(6)
                            .clamp(4, 10);
                        let next = if cur >= 10 { 4 } else { cur + 1 };
                        store.update_node_data(&nid_count, serde_json::json!({ "count": next }));
                    }
                >
                    {move || format!("x{}", count_val())}
                </button>

                <button
                    type="button"
                    disabled=move || expanding.get()
                    style="height:24px;padding:0 10px;border-radius:6px;border:none;background-color:#FF7A1A;color:#0A0809;font-size:10px;font-weight:600;display:inline-flex;align-items:center;gap:4px;cursor:pointer;"
                    on:click=on_expand
                >
                    <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="m21.64 3.64-1.28-1.28a1.21 1.21 0 0 0-1.72 0L2.36 18.64a1.21 1.21 0 0 0 0 1.72l1.28 1.28a1.2 1.2 0 0 0 1.72 0L21.64 5.36a1.2 1.2 0 0 0 0-1.72"></path>
                        <path d="m14 7 3 3"></path>
                    </svg>
                    <span>{move || if expanding.get() { "Expanding..." } else { "Expand" }}</span>
                </button>
            </div>

            <div class="surface-well" style="padding:6px 8px;display:flex;align-items:center;gap:6px;">
                <span style="font-family:var(--font-mono);font-size:10px;color:#94949E;flex-shrink:0;">
                    "Seed:"
                </span>
                <input
                    type="text"
                    style="width:100%;border:none;background:transparent;color:#F4F4F5;font-size:11px;font-family:var(--font-sans);outline:none;"
                    placeholder="Luxury matte watch macro"
                    prop:value=seed_val
                    on:input=move |ev| {
                        let val = event_target_value(&ev);
                        store.update_node_data(&nid_seed, serde_json::json!({ "seed": val }));
                    }
                />
            </div>

            <div style="display:flex;flex-direction:column;gap:4px;max-height:132px;overflow-y:auto;">
                {move || {
                    let vars = variations_list();
                    if vars.is_empty() {
                        view! {
                            <div style="padding:8px;border-radius:6px;background-color:#161618;border:1px solid #26262C;font-size:10px;color:#94949E;text-align:center;">
                                "Click Expand or run DAG to generate variations."
                            </div>
                        }.into_any()
                    } else {
                        vars.into_iter().enumerate().map(|(idx, item)| {
                            let label = if item.prompt.is_empty() {
                                item.title
                            } else {
                                format!("{} · {}", item.title, item.prompt)
                            };
                            view! {
                                <div
                                    title=label.clone()
                                    style="padding:5px 8px;border-radius:6px;background-color:#242428;color:#D4D4D8;font-size:10px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;"
                                >
                                    {format!("{}. {}", idx + 1, label)}
                                </div>
                            }
                        }).collect_view().into_any()
                    }
                }}
            </div>
        </div>
    }
}

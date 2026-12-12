use leptos::prelude::*;

use crate::nodes::dag_runner::resolve_node_inputs;
use crate::nodes::graph_state::{CanvasNode, GraphStore, NodeKind, NodeStatus};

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

fn extract_list_items(store: &GraphStore, node: &CanvasNode) -> Vec<String> {
    let local_items: Vec<String> = node
        .data
        .get("items")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    if !local_items.is_empty() {
        return local_items;
    }

    let page = store.active_page();
    let inputs = resolve_node_inputs(&node.id, &page.nodes, &page.edges);
    let Some(vals) = inputs.get("in_list") else {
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

#[component]
pub fn UtilityNodeBody(node: CanvasNode, store: GraphStore) -> impl IntoView {
    match node.kind {
        NodeKind::ListSplitter => view! {
            <ListSplitterBody node=node store=store />
        }
        .into_any(),
        NodeKind::TextNote => view! {
            <TextNoteBody node=node store=store />
        }
        .into_any(),
        NodeKind::FrameGroup => view! {
            <FrameGroupBody node=node store=store />
        }
        .into_any(),
        NodeKind::CommentPin => view! {
            <CommentPinBody node=node store=store />
        }
        .into_any(),
        _ => view! { <div></div> }.into_any(),
    }
}

#[component]
fn ListSplitterBody(node: CanvasNode, store: GraphStore) -> impl IntoView {
    let node_id = node.id.clone();
    let fallback = node.clone();

    let current_node = {
        let nid = node_id.clone();
        let fb = fallback.clone();
        move || live_node(&store, &nid, &fb)
    };

    let fan_out_mode = {
        let cn = current_node.clone();
        move || {
            cn().data
                .get("fanOutMode")
                .and_then(|v| v.as_str())
                .unwrap_or("parallel")
                .to_string()
        }
    };

    let queued_items = {
        let cn = current_node.clone();
        Memo::new(move |_| extract_list_items(&store, &cn()))
    };

    let nid_mode = node_id.clone();

    view! {
        <div
            style="width:100%;display:flex;flex-direction:column;gap:8px;"
            on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;">
                <span style="padding:2px 7px;border-radius:9999px;background-color:#292212;border:1px solid #4B3D1A;color:#FBBF24;font-family:var(--font-mono);font-size:10px;font-weight:600;">
                    {move || format!("{} Queued", queued_items.get().len())}
                </span>

                <button
                    type="button"
                    title="Toggle Fan-Out Mode"
                    style="padding:2px 7px;border-radius:6px;border:1px solid #2C2C32;background-color:#161618;color:#E4E4E7;font-family:var(--font-mono);font-size:10px;cursor:pointer;"
                    on:click=move |_| {
                        let cur = live_node_untracked(&store, &nid_mode)
                            .and_then(|n| {
                                n.data
                                    .get("fanOutMode")
                                    .and_then(|v| v.as_str())
                                    .map(str::to_string)
                            })
                            .unwrap_or_else(|| "parallel".to_string());
                        let next = if cur == "parallel" { "sequential" } else { "parallel" };
                        store.update_node_data(&nid_mode, serde_json::json!({ "fanOutMode": next }));
                    }
                >
                    {move || {
                        let label = if fan_out_mode() == "sequential" {
                            "Sequential -> Flow"
                        } else {
                            "Parallel -> Flow"
                        };
                        format!("Fan-Out Mode: {label}")
                    }}
                </button>
            </div>

            <div style="display:flex;flex-direction:column;gap:4px;max-height:132px;overflow-y:auto;">
                {move || {
                    let items = queued_items.get();
                    if items.is_empty() {
                        view! {
                            <div style="padding:8px;border-radius:6px;background-color:#161618;border:1px solid #2C2C32;font-size:10px;color:#94949E;text-align:center;">
                                "Connect Magic Batch Expander (List) to queue items."
                            </div>
                        }.into_any()
                    } else {
                        items.into_iter().enumerate().map(|(idx, item)| {
                            let short: String = item.chars().take(26).collect();
                            let suffix = if item.chars().count() > 26 { "..." } else { "" };
                            view! {
                                <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;padding:5px 8px;border-radius:6px;background-color:#161618;border:1px solid #2C2C32;font-family:var(--font-mono);font-size:10px;">
                                    <span style="color:#D4D4D8;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                                        {format!("[{}] {}{} · Ready", idx, short, suffix)}
                                    </span>
                                    <span style="color:#34D399;flex-shrink:0;">
                                        "Ready"
                                    </span>
                                </div>
                            }
                        }).collect_view().into_any()
                    }
                }}
            </div>
        </div>
    }
}

#[component]
fn TextNoteBody(node: CanvasNode, store: GraphStore) -> impl IntoView {
    let node_id = node.id.clone();
    let fallback = node.clone();

    let note_text = {
        let nid = node_id.clone();
        let fb = fallback.clone();
        Memo::new(move |_| {
            live_node(&store, &nid, &fb)
                .data
                .get("text")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        })
    };

    view! {
        <div
            style="width:100%;display:flex;flex-direction:column;gap:6px;"
            on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            <div style="display:flex;align-items:center;justify-content:space-between;">
                <span style="font-family:var(--font-mono);font-size:9px;text-transform:uppercase;letter-spacing:0.06em;color:#A78BFA;">
                    "Prompt Snippet / Brief"
                </span>
                <span style="font-family:var(--font-mono);font-size:9px;color:#94949E;">
                    {move || format!("{} chars", note_text.get().chars().count())}
                </span>
            </div>
            <textarea
                rows="4"
                class="node-textarea-field"
                style="font-size:11px;line-height:1.5;color:#D4D4D8;padding:8px;"
                placeholder="Write a prompt snippet, lighting note, or client brief..."
                prop:value=note_text
                on:input=move |ev| {
                    let val = event_target_value(&ev);
                    store.update_node_data(&node_id, serde_json::json!({ "text": val.clone() }));
                    store.set_node_status(
                        &node_id,
                        if val.trim().is_empty() { NodeStatus::Idle } else { NodeStatus::Success },
                        None,
                        Some(serde_json::json!({ "out_text": val })),
                    );
                }
            ></textarea>
        </div>
    }
}

#[component]
fn FrameGroupBody(node: CanvasNode, store: GraphStore) -> impl IntoView {
    let node_id = node.id.clone();
    let fallback = node.clone();

    let current_node = {
        let nid = node_id.clone();
        let fb = fallback.clone();
        move || live_node(&store, &nid, &fb)
    };

    let stage_label = {
        let cn = current_node.clone();
        move || {
            cn().data
                .get("label")
                .and_then(|v| v.as_str())
                .unwrap_or("1. CAPTURE & INPUT")
                .to_string()
        }
    };

    let frame_height = {
        let cn = current_node.clone();
        move || {
            cn().data
                .get("height")
                .and_then(|v| v.as_f64())
                .unwrap_or(360.0)
                .max(180.0)
        }
    };

    let enclosed_count = {
        let nid = node_id.clone();
        let cn = current_node.clone();
        move || {
            let frame = cn();
            let fh = frame
                .data
                .get("height")
                .and_then(|v| v.as_f64())
                .unwrap_or(360.0)
                .max(180.0);
            let pid = store.active_page_id.get();
            store
                .pages
                .get()
                .into_iter()
                .find(|p| p.id == pid)
                .map(|p| {
                    p.nodes
                        .iter()
                        .filter(|other| {
                            other.id != nid
                                && other.kind != NodeKind::FrameGroup
                                && other.x >= frame.x
                                && other.x <= frame.x + frame.width
                                && other.y >= frame.y
                                && other.y <= frame.y + fh
                        })
                        .count()
                })
                .unwrap_or(0)
        }
    };

    let nid_label = node_id.clone();
    let nid_tidy = node_id.clone();

    view! {
        <div
            style=move || {
                format!(
                    "width:100%;min-height:{:.0}px;background-color:rgba(24,24,27,0.72);border:1px dashed #34343A;border-radius:18px;display:flex;flex-direction:column;",
                    frame_height()
                )
            }
        >
            <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;padding:8px 14px;border-bottom:1px solid #2A2A30;">
                <div style="display:flex;align-items:center;gap:8px;flex:1;min-width:0;">
                    <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="#94949E" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <line x1="22" x2="2" y1="6" y2="6"></line>
                        <line x1="22" x2="2" y1="18" y2="18"></line>
                        <line x1="6" x2="6" y1="2" y2="22"></line>
                        <line x1="18" x2="18" y1="2" y2="22"></line>
                    </svg>
                    <input
                        type="text"
                        aria-label="Stage title"
                        style="width:100%;border:none;background:transparent;color:#D4D4D8;font-size:11px;font-weight:600;letter-spacing:0.04em;text-transform:uppercase;outline:none;"
                        prop:value=stage_label
                        on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
                        on:input=move |ev| {
                            let val = event_target_value(&ev);
                            store.update_node_data(&nid_label, serde_json::json!({ "label": val }));
                        }
                    />
                </div>
                <div style="display:flex;align-items:center;gap:6px;flex-shrink:0;">
                    <button
                        type="button"
                        title="Tidy enclosed nodes inside this frame"
                        style="padding:2px 7px;border-radius:5px;background-color:#26262C;border:1px solid #34343B;color:#D4D4D8;font-size:10px;font-weight:500;cursor:pointer;"
                        on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
                        on:click=move |ev| {
                            ev.stop_propagation();
                            store.tidy_frame_children(&nid_tidy);
                        }
                    >
                        "Tidy"
                    </button>
                    <span style="font-family:var(--font-mono);font-size:10px;color:#94949E;flex-shrink:0;">
                        {move || {
                            let count = enclosed_count();
                            if count == 1 {
                                "1 Node".to_string()
                            } else {
                                format!("{count} Nodes")
                            }
                        }}
                    </span>
                </div>
            </div>
        </div>
    }
}

#[component]
fn CommentPinBody(node: CanvasNode, store: GraphStore) -> impl IntoView {
    let node_id = node.id.clone();
    let fallback = node.clone();

    let current_node = {
        let nid = node_id.clone();
        let fb = fallback.clone();
        move || live_node(&store, &nid, &fb)
    };

    let author_name = {
        let cn = current_node.clone();
        Memo::new(move |_| {
            let raw = cn()
                .data
                .get("author")
                .and_then(|v| v.as_str())
                .unwrap_or("Caelum")
                .trim()
                .to_string();
            if raw.is_empty() {
                "Caelum".to_string()
            } else {
                raw
            }
        })
    };

    let timestamp_text = {
        let cn = current_node.clone();
        move || {
            let raw = cn()
                .data
                .get("timestamp")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if raw.is_empty() {
                "Just now".to_string()
            } else {
                raw
            }
        }
    };

    let body_text = {
        let cn = current_node.clone();
        move || {
            cn().data
                .get("body")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        }
    };

    let is_resolved = {
        let cn = current_node.clone();
        Memo::new(move |_| {
            cn().data
                .get("resolved")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
        })
    };

    let nid_resolve = node_id.clone();
    let nid_body = node_id.clone();

    view! {
        <div
            class="node-comment-box"
            style=move || {
                if is_resolved.get() {
                    "opacity:0.65;display:flex;flex-direction:column;gap:8px;"
                } else {
                    "display:flex;flex-direction:column;gap:8px;"
                }
            }
            on:mousedown=|ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                <div style="display:flex;align-items:center;gap:6px;min-width:0;">
                    <span style="width:20px;height:20px;border-radius:9999px;background-color:#FF7A1A;color:#0A0809;font-size:10px;font-weight:700;display:inline-flex;align-items:center;justify-content:center;flex-shrink:0;">
                        {move || {
                            author_name.get()
                                .chars()
                                .next()
                                .unwrap_or('C')
                                .to_ascii_uppercase()
                                .to_string()
                        }}
                    </span>
                    <div style="display:flex;flex-direction:column;min-width:0;">
                        <span style="font-size:11px;font-weight:600;color:#F4F4F5;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                            {author_name}
                        </span>
                        <span style="font-family:var(--font-mono);font-size:9px;color:#94949E;">
                            {timestamp_text}
                        </span>
                    </div>
                </div>

                <button
                    type="button"
                    style=move || {
                        if is_resolved.get() {
                            "padding:2px 8px;border-radius:9999px;background-color:#152B23;border:1px solid #224739;color:#34D399;font-size:10px;font-weight:600;cursor:pointer;flex-shrink:0;"
                        } else {
                            "padding:2px 8px;border-radius:9999px;background-color:#242428;border:1px solid #323237;color:#D4D4D8;font-size:10px;font-weight:500;cursor:pointer;flex-shrink:0;"
                        }
                    }
                    on:click=move |_| {
                        let cur = live_node_untracked(&store, &nid_resolve)
                            .and_then(|n| n.data.get("resolved").and_then(|v| v.as_bool()))
                            .unwrap_or(false);
                        store.update_node_data(&nid_resolve, serde_json::json!({ "resolved": !cur }));
                    }
                >
                    {move || if is_resolved.get() { "Resolved" } else { "Resolve" }}
                </button>
            </div>

            <textarea
                rows="3"
                class="node-textarea-field"
                style="font-size:11px;line-height:1.45;color:#D4D4D8;padding:7px 8px;"
                placeholder="Add collaboration note..."
                prop:value=body_text
                on:input=move |ev| {
                    let val = event_target_value(&ev);
                    store.update_node_data(&nid_body, serde_json::json!({ "body": val }));
                }
            ></textarea>
        </div>
    }
}

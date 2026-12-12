#![allow(dead_code)]

use std::collections::HashSet;

use leptos::prelude::*;

use crate::nodes::graph_state::{
    CanvasEdge, CanvasNode, GraphStore, NodeStatus, PortDirection, SavedFlowTemplate,
};
use crate::state::AppState;

/// Clamps floating context menu coordinates within viewport bounds so menus never clip offscreen.
pub fn clamp_menu_position(
    x: f64,
    y: f64,
    menu_w: f64,
    menu_h: f64,
    viewport_w: f64,
    viewport_h: f64,
) -> (f64, f64) {
    let max_x = (viewport_w - menu_w - 8.0).max(8.0);
    let max_y = (viewport_h - menu_h - 8.0).max(8.0);
    (x.clamp(8.0, max_x), y.clamp(8.0, max_y))
}

fn viewport_dimensions() -> (f64, f64) {
    let Some(win) = web_sys::window() else {
        return (1280.0, 800.0);
    };
    let vw = win
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1280.0);
    let vh = win
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(800.0);
    (vw, vh)
}

fn now_hh_mm() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        let d = js_sys::Date::new_0();
        format!("{:02}:{:02}", d.get_hours(), d.get_minutes())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        "Just now".to_string()
    }
}

/// Collects the selected nodes (or the right-clicked node if not part of a multi-selection)
/// and all edges connecting them into a reusable `SavedFlowTemplate`.
pub fn build_subgraph_template(
    store: &GraphStore,
    anchor_node_id: &str,
) -> Option<SavedFlowTemplate> {
    let page = store.active_page();
    let sel = store.selected_node_ids.get_untracked();

    let target_ids: HashSet<String> = if sel.contains(anchor_node_id) && sel.len() > 1 {
        sel
    } else {
        let mut single = HashSet::new();
        single.insert(anchor_node_id.to_string());
        single
    };

    let nodes: Vec<CanvasNode> = page
        .nodes
        .into_iter()
        .filter(|n| target_ids.contains(&n.id))
        .map(|mut n| {
            n.status = NodeStatus::Idle;
            n.status_message = None;
            n
        })
        .collect();

    if nodes.is_empty() {
        return None;
    }

    let edges: Vec<CanvasEdge> = page
        .edges
        .into_iter()
        .filter(|e| {
            target_ids.contains(&e.source_node_id) && target_ids.contains(&e.target_node_id)
        })
        .collect();

    let anchor_title = nodes
        .iter()
        .find(|n| n.id == anchor_node_id)
        .map(|n| n.title.clone())
        .unwrap_or_else(|| "Subgraph".to_string());

    let name = if nodes.len() == 1 {
        anchor_title
    } else {
        format!("{anchor_title} + {} more", nodes.len() - 1)
    };

    Some(SavedFlowTemplate {
        id: store.next_id("flow"),
        name,
        nodes,
        edges,
        updated_at: now_hh_mm(),
    })
}

/// Canvas Right-Click Context Menu (`224px`, `#1A1A1C`, `border: 1px solid #2D2D31`, ZERO `backdrop-blur`).
#[component]
pub fn CanvasContextMenu(
    store: GraphStore,
    state: AppState,
    screen_x: f64,
    screen_y: f64,
    world_x: f64,
    world_y: f64,
    on_add_node: Callback<(f64, f64)>,
    on_paste: Callback<(f64, f64)>,
    on_zoom_to_fit: Callback<()>,
    on_reset_view: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let (vw, vh) = viewport_dimensions();
    let (left, top) = clamp_menu_position(screen_x, screen_y, 224.0, 248.0, vw, vh);

    view! {
        <section
            role="menu"
            aria-label="Canvas Context Menu"
            style=format!(
                "position:fixed;left:{left:.1}px;top:{top:.1}px;width:224px;background-color:#1A1A1C;border:1px solid #2D2D31;border-radius:14px;padding:8px;z-index:55;display:flex;flex-direction:column;gap:2px;"
            )
            on:mousedown=move |ev: web_sys::MouseEvent| ev.stop_propagation()
            on:contextmenu=move |ev: web_sys::MouseEvent| {
                ev.prevent_default();
                ev.stop_propagation();
            }
        >
            <div style="padding:4px 10px 6px 10px;font-size:10px;font-weight:600;text-transform:uppercase;letter-spacing:0.06em;color:#94949E;">
                "Canvas Menu"
            </div>

            <button
                type="button"
                role="menuitem"
                class="popover-row-btn"
                on:click=move |_| {
                    on_add_node.run((world_x, world_y));
                    on_close.run(());
                }
            >
                <span style="display:inline-flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#A1A1AA" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M5 12h14"></path>
                        <path d="M12 5v14"></path>
                    </svg>
                    <span>"Add node"</span>
                </span>
                <kbd class="popover-kbd">"N"</kbd>
            </button>

            <button
                type="button"
                role="menuitem"
                class="popover-row-btn"
                on:click=move |_| {
                    on_paste.run((world_x, world_y));
                    on_close.run(());
                }
            >
                <span style="display:inline-flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#A1A1AA" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <rect width="8" height="4" x="8" y="2" rx="1" ry="1"></rect>
                        <path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"></path>
                    </svg>
                    <span>"Paste"</span>
                </span>
                <kbd class="popover-kbd">"⌘V"</kbd>
            </button>

            <button
                type="button"
                role="menuitem"
                class="popover-row-btn"
                on:click=move |_| {
                    let all_ids: HashSet<String> =
                        store.active_nodes().into_iter().map(|n| n.id).collect();
                    let count = all_ids.len();
                    store.selected_node_ids.set(all_ids);
                    state.notify(format!("Selected {count} node(s)"), false);
                    on_close.run(());
                }
            >
                <span style="display:inline-flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#A1A1AA" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M5 3a2 2 0 0 0-2 2"></path>
                        <path d="M19 3a2 2 0 0 1 2 2"></path>
                        <path d="M21 19a2 2 0 0 1-2 2"></path>
                        <path d="M5 21a2 2 0 0 1-2-2"></path>
                        <path d="M9 3h1"></path>
                        <path d="M9 21h1"></path>
                        <path d="M14 3h1"></path>
                        <path d="M14 21h1"></path>
                        <path d="M3 9v1"></path>
                        <path d="M21 9v1"></path>
                        <path d="M3 14v1"></path>
                        <path d="M21 14v1"></path>
                    </svg>
                    <span>"Select all"</span>
                </span>
                <kbd class="popover-kbd">"⌘A"</kbd>
            </button>

            <div class="popover-divider"></div>

            <button
                type="button"
                role="menuitem"
                class="popover-row-btn"
                on:click=move |_| {
                    store.auto_layout_active_page();
                    store.persist_to_storage();
                    state.notify("Auto-layout applied (24px grid)", false);
                    on_close.run(());
                }
            >
                <span style="display:inline-flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#FF7A1A" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"></path>
                    </svg>
                    <span>"Tidy up / Auto-layout"</span>
                </span>
            </button>

            <button
                type="button"
                role="menuitem"
                class="popover-row-btn"
                on:click=move |_| {
                    on_zoom_to_fit.run(());
                    on_close.run(());
                }
            >
                <span style="display:inline-flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#A1A1AA" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M8 3H5a2 2 0 0 0-2 2v3"></path>
                        <path d="M21 8V5a2 2 0 0 0-2-2h-3"></path>
                        <path d="M3 16v3a2 2 0 0 0 2 2h3"></path>
                        <path d="M16 21h3a2 2 0 0 0 2-2v-3"></path>
                    </svg>
                    <span>"Zoom to fit"</span>
                </span>
                <kbd class="popover-kbd">"⇧1"</kbd>
            </button>

            <button
                type="button"
                role="menuitem"
                class="popover-row-btn"
                on:click=move |_| {
                    on_reset_view.run(());
                    on_close.run(());
                }
            >
                <span style="display:inline-flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#A1A1AA" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"></path>
                        <path d="M3 3v5h5"></path>
                    </svg>
                    <span>"Reset view"</span>
                </span>
                <kbd class="popover-kbd">"⌘0"</kbd>
            </button>
        </section>
    }
}

/// Node Right-Click Context Menu (`236px`, `#1A1A1C`, `border: 1px solid #2D2D31`, ZERO `backdrop-blur`).
#[component]
pub fn NodeContextMenu(
    store: GraphStore,
    state: AppState,
    node_id: String,
    screen_x: f64,
    screen_y: f64,
    on_run_node: Callback<String>,
    on_add_connected: Callback<String>,
    #[prop(optional)] on_prompt_editor: Option<Callback<String>>,
    on_close: Callback<()>,
) -> impl IntoView {
    let (vw, vh) = viewport_dimensions();
    let (left, top) = clamp_menu_position(screen_x, screen_y, 236.0, 296.0, vw, vh);

    let target_node = store
        .active_nodes()
        .into_iter()
        .find(|n| n.id == node_id);
    let node_title = target_node
        .as_ref()
        .map(|n| n.title.clone())
        .unwrap_or_else(|| "Node".to_string());
    let has_output_port = target_node
        .as_ref()
        .map(|n| {
            n.ports()
                .into_iter()
                .any(|p| p.direction == PortDirection::Out)
        })
        .unwrap_or(false);

    let nid_run = node_id.clone();
    let nid_prompt = node_id.clone();
    let nid_conn = node_id.clone();
    let nid_disc = node_id.clone();
    let nid_dup = node_id.clone();
    let nid_save = node_id.clone();
    let nid_del = node_id.clone();

    view! {
        <section
            role="menu"
            aria-label="Node Context Menu"
            style=format!(
                "position:fixed;left:{left:.1}px;top:{top:.1}px;width:236px;background-color:#1A1A1C;border:1px solid #2D2D31;border-radius:14px;padding:8px;z-index:55;display:flex;flex-direction:column;gap:2px;"
            )
            on:mousedown=move |ev: web_sys::MouseEvent| ev.stop_propagation()
            on:contextmenu=move |ev: web_sys::MouseEvent| {
                ev.prevent_default();
                ev.stop_propagation();
            }
        >
            <div style="padding:4px 10px 6px 10px;font-size:10px;font-weight:600;text-transform:uppercase;letter-spacing:0.06em;color:#94949E;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                {format!("Node Actions · {node_title}")}
            </div>

            // 1. Run node
            <button
                type="button"
                role="menuitem"
                class="popover-row-btn"
                on:click=move |_| {
                    on_run_node.run(nid_run.clone());
                    on_close.run(());
                }
            >
                <span style="display:inline-flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#FF7A1A" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <polygon points="6 3 20 12 6 21 6 3"></polygon>
                    </svg>
                    <span>"Run node"</span>
                </span>
                <kbd class="popover-kbd">"⌘↵"</kbd>
            </button>

            // 2. Prompt editor
            <button
                type="button"
                role="menuitem"
                class="popover-row-btn"
                on:click=move |_| {
                    let mut sel = HashSet::new();
                    sel.insert(nid_prompt.clone());
                    store.selected_node_ids.set(sel);
                    store.update_node_data(&nid_prompt, serde_json::json!({ "editing": true }));
                    if let Some(cb) = on_prompt_editor {
                        cb.run(nid_prompt.clone());
                    }
                    on_close.run(());
                }
            >
                <span style="display:inline-flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#A1A1AA" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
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
                    <span>"Prompt editor"</span>
                </span>
            </button>

            // 3. Add connected node
            <button
                type="button"
                role="menuitem"
                disabled=!has_output_port
                class="popover-row-btn"
                style=if has_output_port { "" } else { "opacity:0.45;cursor:not-allowed;" }
                on:click=move |_| {
                    if has_output_port {
                        on_add_connected.run(nid_conn.clone());
                        on_close.run(());
                    }
                }
            >
                <span style="display:inline-flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#A1A1AA" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M6 3v12"></path>
                        <path d="M18 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6z"></path>
                        <path d="M6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6z"></path>
                        <path d="M15 6a9 9 0 0 0-9 9"></path>
                        <path d="M18 15v6"></path>
                        <path d="M21 18h-6"></path>
                    </svg>
                    <span>"Add connected node"</span>
                </span>
            </button>

            // 4. Disconnect all wires
            <button
                type="button"
                role="menuitem"
                class="popover-row-btn"
                on:click=move |_| {
                    let removed = store.disconnect_node_wires(&nid_disc);
                    if removed > 0 {
                        store.persist_to_storage();
                        state.notify(format!("Disconnected {removed} wire(s)"), false);
                    } else {
                        state.notify("No wires attached", false);
                    }
                    on_close.run(());
                }
            >
                <span style="display:inline-flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#A1A1AA" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="m18.84 12.25 1.72-1.71h-.02a5.004 5.004 0 0 0-.12-7.07 5.006 5.006 0 0 0-6.95 0l-1.72 1.71"></path>
                        <path d="m5.17 11.75-1.71 1.71a5.004 5.004 0 0 0 .12 7.07 5.006 5.006 0 0 0 6.95 0l1.71-1.71"></path>
                        <line x1="8" x2="8" y1="2" y2="5"></line>
                        <line x1="2" x2="5" y1="8" y2="8"></line>
                        <line x1="16" x2="16" y1="19" y2="22"></line>
                        <line x1="19" x2="22" y1="16" y2="16"></line>
                    </svg>
                    <span>"Disconnect all wires"</span>
                </span>
            </button>

            <div class="popover-divider"></div>

            // 5. Duplicate
            <button
                type="button"
                role="menuitem"
                class="popover-row-btn"
                on:click=move |_| {
                    if let Some(copy) = store.duplicate_node(&nid_dup) {
                        let mut sel = HashSet::new();
                        sel.insert(copy.id);
                        store.selected_node_ids.set(sel);
                        store.persist_to_storage();
                    }
                    on_close.run(());
                }
            >
                <span style="display:inline-flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#A1A1AA" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <rect width="14" height="14" x="8" y="8" rx="2" ry="2"></rect>
                        <path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"></path>
                    </svg>
                    <span>"Duplicate"</span>
                </span>
                <kbd class="popover-kbd">"⌘D"</kbd>
            </button>

            // 6. Save to Flows
            <button
                type="button"
                role="menuitem"
                class="popover-row-btn"
                on:click=move |_| {
                    if let Some(tpl) = build_subgraph_template(&store, &nid_save) {
                        let name = tpl.name.clone();
                        store.saved_flows.update(|list| list.insert(0, tpl));
                        store.persist_to_storage();
                        state.notify(format!("Saved '{name}' to Flows"), false);
                    }
                    on_close.run(());
                }
            >
                <span style="display:inline-flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#A1A1AA" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"></path>
                        <line x1="12" x2="12" y1="7" y2="13"></line>
                        <line x1="9" x2="15" y1="10" y2="10"></line>
                    </svg>
                    <span>"Save to Flows"</span>
                </span>
            </button>

            // 7. Delete (#FB7185)
            <button
                type="button"
                role="menuitem"
                style="width:100%;padding:6px 10px;border-radius:8px;border:none;background-color:transparent;color:#FB7185;font-family:var(--font-sans);font-size:11px;font-weight:500;display:flex;align-items:center;justify-content:space-between;gap:8px;cursor:pointer;text-align:left;"
                on:click=move |_| {
                    if store.remove_node(&nid_del) {
                        store.persist_to_storage();
                    }
                    on_close.run(());
                }
            >
                <span style="display:inline-flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#FB7185" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M3 6h18"></path>
                        <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"></path>
                        <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"></path>
                    </svg>
                    <span>"Delete"</span>
                </span>
                <kbd style="font-family:var(--font-mono);font-size:10px;color:#FB7185;">"⌫"</kbd>
            </button>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nodes::graph_state::NodeKind;

    #[test]
    fn menu_position_clamps_within_viewport() {
        let (x, y) = clamp_menu_position(1250.0, 780.0, 224.0, 248.0, 1280.0, 800.0);
        assert!(x <= 1280.0 - 224.0 - 8.0);
        assert!(y <= 800.0 - 248.0 - 8.0);

        let (x2, y2) = clamp_menu_position(-20.0, -10.0, 224.0, 248.0, 1280.0, 800.0);
        assert_eq!((x2, y2), (8.0, 8.0));
    }

    #[test]
    fn build_subgraph_template_captures_selected_nodes_and_induced_edges() {
        let store = GraphStore::new();
        let n1 = store.add_node(NodeKind::TextNote, 48.0, 48.0);
        let n2 = store.add_node(NodeKind::PromptStudio, 360.0, 48.0);
        let n3 = store.add_node(NodeKind::FlowImage, 1000.0, 48.0);

        store
            .add_edge(&n1.id, "out_text", &n2.id, "in_text")
            .expect("e1");
        store
            .add_edge(&n2.id, "out_text", &n3.id, "in_text")
            .expect("e2");

        let mut sel = HashSet::new();
        sel.insert(n1.id.clone());
        sel.insert(n2.id.clone());
        store.selected_node_ids.set(sel);

        let tpl = build_subgraph_template(&store, &n1.id).expect("subgraph");
        assert_eq!(tpl.nodes.len(), 2);
        assert_eq!(tpl.edges.len(), 1);
        assert_eq!(tpl.edges[0].source_node_id, n1.id);
        assert_eq!(tpl.edges[0].target_node_id, n2.id);
    }
}

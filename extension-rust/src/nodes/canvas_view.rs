use std::collections::HashSet;

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::state::AppState;

use super::add_catalog::{AddNodePopover, FullCatalogModal, WireDropQuickAdd};
use super::context_menu::{CanvasContextMenu, NodeContextMenu};
use super::dag_runner::{run_dag_pipeline, RunLogEntry};
use super::graph_state::{
    is_port_compatible, snap_to_grid, CanvasNode, CanvasTool, GraphStore, NodeKind, NodePort,
    NodeStatus, PortDirection, PortType, Viewport, WireStyle,
};
use super::nodes_capture::CaptureNodeBody;
use super::nodes_export::ExportNodeBody;
use super::nodes_flow::FlowNodeBody;
use super::nodes_prompt::{FloatingNodeToolbar, PromptNodeBody};
use super::nodes_utility::UtilityNodeBody;
use super::overlays::{
    NodesSettingsModal, PipelineHistoryDrawer, SavedFlowsDrawer, ShareExportModal,
};
use super::wire_svg::{port_local_offset, port_world_position, DraftWire, WireLayer};

#[derive(Clone, Debug, PartialEq)]
enum DragAction {
    Pan {
        start_client_x: f64,
        start_client_y: f64,
        orig_vp_x: f64,
        orig_vp_y: f64,
    },
    NodeDrag {
        node_ids: HashSet<String>,
        start_world_x: f64,
        start_world_y: f64,
        origins: Vec<(String, f64, f64)>,
        snapshot_taken: bool,
    },
    WireDrag {
        source_node_id: String,
        source_port_id: String,
        source_port_type: PortType,
        start_x: f64,
        start_y: f64,
    },
    Marquee {
        start_world_x: f64,
        start_world_y: f64,
        curr_world_x: f64,
        curr_world_y: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
struct WireDropState {
    source_node_id: String,
    source_port_id: String,
    source_port_type: PortType,
    drop_x: f64,
    drop_y: f64,
    screen_left: f64,
    screen_top: f64,
}

#[derive(Clone, Debug, PartialEq)]
enum ActiveContextMenu {
    Canvas {
        screen_x: f64,
        screen_y: f64,
        world_x: f64,
        world_y: f64,
    },
    Node {
        node_id: String,
        screen_x: f64,
        screen_y: f64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActivePopover {
    AddNode,
    FullCatalog,
    PageSwitcher,
    ViewOptions,
    ZoomMenu,
}

pub fn snap_coord_opt(val: f64, snap_enabled: bool) -> f64 {
    if snap_enabled {
        snap_to_grid(val)
    } else {
        val
    }
}

pub fn clamp_zoom(zoom: f64) -> f64 {
    Viewport::clamped_zoom(zoom)
}

pub fn screen_to_world(
    client_x: f64,
    client_y: f64,
    canvas_left: f64,
    canvas_top: f64,
    vp: &Viewport,
) -> (f64, f64) {
    let local_x = client_x - canvas_left;
    let local_y = client_y - canvas_top;
    let z = clamp_zoom(vp.zoom);
    ((local_x - vp.x) / z, (local_y - vp.y) / z)
}

pub fn compute_zoom_at_point(
    vp: &Viewport,
    new_zoom: f64,
    local_x: f64,
    local_y: f64,
) -> Viewport {
    let old_z = clamp_zoom(vp.zoom);
    let next_z = clamp_zoom(new_zoom);
    let world_x = (local_x - vp.x) / old_z;
    let world_y = (local_y - vp.y) / old_z;
    Viewport {
        x: local_x - world_x * next_z,
        y: local_y - world_y * next_z,
        zoom: next_z,
    }
}

pub fn compute_zoom_to_fit(
    nodes: &[CanvasNode],
    viewport_w: f64,
    viewport_h: f64,
    padding: f64,
) -> Viewport {
    if nodes.is_empty() || viewport_w <= 0.0 || viewport_h <= 0.0 {
        return Viewport::default();
    }

    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for n in nodes {
        let est_h = if n.kind == NodeKind::FrameGroup {
            n.data
                .get("height")
                .and_then(|v| v.as_f64())
                .unwrap_or(360.0)
                .max(180.0)
        } else if matches!(n.kind, NodeKind::FlowImage | NodeKind::FlowVideo) {
            310.0
        } else {
            220.0
        };
        min_x = min_x.min(n.x);
        min_y = min_y.min(n.y);
        max_x = max_x.max(n.x + n.width);
        max_y = max_y.max(n.y + est_h);
    }

    let bounds_w = (max_x - min_x).max(120.0);
    let bounds_h = (max_y - min_y).max(120.0);
    let avail_w = (viewport_w - padding * 2.0).max(120.0);
    let avail_h = (viewport_h - padding * 2.0).max(120.0);
    let zoom = clamp_zoom((avail_w / bounds_w).min(avail_h / bounds_h));

    let center_x = (min_x + max_x) * 0.5;
    let center_y = (min_y + max_y) * 0.5;

    Viewport {
        x: viewport_w * 0.5 - center_x * zoom,
        y: viewport_h * 0.5 - center_y * zoom,
        zoom,
    }
}

fn port_badge_text(spec: &NodePort) -> &'static str {
    match spec.port_type {
        PortType::Text => "T",
        PortType::Image => "Img",
        PortType::Video => "Vid",
        PortType::Audio => "Aud",
        PortType::List => "Lst",
        PortType::Metadata => "CSV",
        PortType::Any => "*",
    }
}

fn node_badge_text(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::ImageUpload | NodeKind::TabScrape | NodeKind::AssetsLibrary => "IMG",
        NodeKind::TrendsRadar => "LIVE",
        NodeKind::PromptStudio => "8-Layer",
        NodeKind::MagicExpander => "LIST",
        NodeKind::TextNote => "TXT",
        NodeKind::ListSplitter => "FAN",
        NodeKind::FrameGroup => "GROUP",
        NodeKind::CommentPin => "PIN",
        NodeKind::FlowImage => "FLOW",
        NodeKind::FlowVideo => "VEO",
        NodeKind::ImageUpscaler => "4K",
        NodeKind::ImageVariations => "EDIT",
        NodeKind::StockMetadata => "CSV",
        NodeKind::AutoDownload => "SAVE",
    }
}

#[component]
pub fn NodesCanvasWorkspace(state: AppState, store: GraphStore) -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Div>::new();
    let minimap_ref = NodeRef::<leptos::html::Div>::new();

    let drag_action = RwSignal::new(Option::<DragAction>::None);
    let draft_wire = RwSignal::new(Option::<DraftWire>::None);
    let space_pan_held = RwSignal::new(false);
    let show_minimap = RwSignal::new(false);
    let active_popover = RwSignal::new(Option::<ActivePopover>::None);
    let wire_drop_state = RwSignal::new(Option::<WireDropState>::None);
    let context_menu = RwSignal::new(Option::<ActiveContextMenu>::None);
    let run_logs = RwSignal::new(Vec::<RunLogEntry>::new());
    let pending_spawn_pos = RwSignal::new(Option::<(f64, f64)>::None);
    let clipboard_nodes = RwSignal::new(Vec::<CanvasNode>::new());
    let last_seen_run_seq = RwSignal::new(state.nodes_run_seq.get_untracked());

    // Reactive helpers reading store.pages + store.active_page_id
    let current_page = move || {
        let pid = store.active_page_id.get();
        store
            .pages
            .get()
            .into_iter()
            .find(|p| p.id == pid)
            .unwrap_or_default()
    };

    let trigger_pipeline_run = move |target_node_id: Option<String>| {
        if state.nodes_running.get_untracked() {
            state.notify("Pipeline run already in progress", false);
            return;
        }
        if store.active_nodes().is_empty() {
            state.notify("Add at least one node before running", true);
            return;
        }
        state.nodes_running.set(true);
        spawn_local(async move {
            let res = run_dag_pipeline(store, state, target_node_id, run_logs).await;
            state.nodes_running.set(false);
            store.persist_to_storage();
            match res {
                Ok(n) => state.notify(format!("Pipeline complete ({n} node(s))"), false),
                Err(err) => state.notify(err, true),
            }
        });
    };

    let run_single_node = Callback::new(move |node_id: String| {
        trigger_pipeline_run(Some(node_id));
    });

    let run_full_pipeline = Callback::new(move |_: ()| {
        trigger_pipeline_run(None);
    });

    // Listen for TopNavbar "Run" button clicks
    Effect::new(move |_| {
        let seq = state.nodes_run_seq.get();
        if seq != last_seen_run_seq.get_untracked() {
            last_seen_run_seq.set(seq);
            trigger_pipeline_run(None);
        }
    });

    let canvas_client_origin = move || -> (f64, f64, f64, f64) {
        if let Some(el) = canvas_ref.get_untracked() {
            let rect = el.get_bounding_client_rect();
            (rect.left(), rect.top(), rect.width(), rect.height())
        } else {
            (0.0, 56.0, 1280.0, 740.0)
        }
    };

    let zoom_to_fit = move || {
        let (_, _, vw, vh) = canvas_client_origin();
        let nodes = store.active_nodes();
        let next = compute_zoom_to_fit(&nodes, vw, vh, 48.0);
        store.set_viewport(next.x, next.y, next.zoom);
    };

    let zoom_by_factor = move |factor: f64| {
        let (_, _, vw, vh) = canvas_client_origin();
        let vp = store.active_viewport();
        let next = compute_zoom_at_point(&vp, vp.zoom * factor, vw * 0.5, vh * 0.5);
        store.set_viewport(next.x, next.y, next.zoom);
    };

    let zoom_to_exact = move |target_zoom: f64| {
        let (_, _, vw, vh) = canvas_client_origin();
        let vp = store.active_viewport();
        let next = compute_zoom_at_point(&vp, target_zoom, vw * 0.5, vh * 0.5);
        store.set_viewport(next.x, next.y, next.zoom);
    };

    let spawn_node_at = move |kind: NodeKind| {
        let snap = store.settings.get_untracked().snap_to_grid;
        let (mut raw_wx, mut raw_wy) = if let Some((wx, wy)) = pending_spawn_pos.get_untracked() {
            pending_spawn_pos.set(None);
            (wx, wy)
        } else {
            let (_, _, vw, vh) = canvas_client_origin();
            let vp = store.active_viewport();
            (
                (vw * 0.5 - vp.x) / clamp_zoom(vp.zoom) - kind.default_width() * 0.5,
                (vh * 0.5 - vp.y) / clamp_zoom(vp.zoom) - 100.0,
            )
        };
        let existing = current_page().nodes;
        for _ in 0..8 {
            let overlaps = existing
                .iter()
                .any(|n| (n.x - raw_wx).abs() < 36.0 && (n.y - raw_wy).abs() < 36.0);
            if !overlaps {
                break;
            }
            raw_wx += 48.0;
            raw_wy += 48.0;
        }
        let created = store.add_node(kind, snap_coord_opt(raw_wx, snap), snap_coord_opt(raw_wy, snap));
        let mut sel = HashSet::new();
        sel.insert(created.id);
        store.selected_node_ids.set(sel);
        active_popover.set(None);
    };

    let toggle_popover = move |pop: ActivePopover| {
        context_menu.set(None);
        wire_drop_state.set(None);
        active_popover.update(|cur| {
            if *cur == Some(pop) {
                *cur = None;
            } else {
                *cur = Some(pop);
            }
        });
    };

    let on_keydown = move |ev: web_sys::KeyboardEvent| {
        if let Some(target) = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let tag = target.tag_name().to_ascii_uppercase();
            if tag == "INPUT" || tag == "TEXTAREA" || tag == "SELECT" || target.is_content_editable()
            {
                return;
            }
        }

        let key = ev.key();
        let meta = ev.meta_key() || ev.ctrl_key();

        if key == " " {
            ev.prevent_default();
            space_pan_held.set(true);
            return;
        }

        if meta && (key == "=" || key == "+") {
            ev.prevent_default();
            zoom_by_factor(1.15);
            return;
        }
        if meta && key == "-" {
            ev.prevent_default();
            zoom_by_factor(1.0 / 1.15);
            return;
        }
        if meta && key == "0" {
            ev.prevent_default();
            zoom_to_exact(1.0);
            return;
        }
        if ev.shift_key() && (key == "1" || key == "!") {
            ev.prevent_default();
            zoom_to_fit();
            return;
        }
        if meta && key.eq_ignore_ascii_case("z") {
            ev.prevent_default();
            if ev.shift_key() {
                store.redo();
            } else {
                store.undo();
            }
            return;
        }
        if meta && key == "Enter" {
            ev.prevent_default();
            let sel = store.selected_node_ids.get_untracked();
            if sel.len() == 1 {
                if let Some(id) = sel.into_iter().next() {
                    run_single_node.run(id);
                }
            } else {
                trigger_pipeline_run(None);
            }
            return;
        }
        if meta && key.eq_ignore_ascii_case("d") {
            ev.prevent_default();
            let sel = store.selected_node_ids.get_untracked();
            if let Some(id) = sel.into_iter().next() {
                if let Some(copy) = store.duplicate_node(&id) {
                    let mut next_sel = HashSet::new();
                    next_sel.insert(copy.id);
                    store.selected_node_ids.set(next_sel);
                }
            }
            return;
        }
        if meta && key.eq_ignore_ascii_case("c") {
            let sel = store.selected_node_ids.get_untracked();
            if !sel.is_empty() {
                ev.prevent_default();
                let copied: Vec<CanvasNode> = store
                    .active_nodes()
                    .into_iter()
                    .filter(|n| sel.contains(&n.id))
                    .collect();
                let count = copied.len();
                clipboard_nodes.set(copied);
                state.notify(format!("Copied {count} node(s)"), false);
            }
            return;
        }
        if meta && key.eq_ignore_ascii_case("v") {
            let clip = clipboard_nodes.get_untracked();
            if !clip.is_empty() {
                ev.prevent_default();
                let mut next_sel = HashSet::new();
                for n in clip {
                    let created = store.add_node(n.kind, n.x + 24.0, n.y + 24.0);
                    store.update_node_data(&created.id, n.data.clone());
                    next_sel.insert(created.id);
                }
                store.selected_node_ids.set(next_sel);
            }
            return;
        }
        if meta && key.eq_ignore_ascii_case("a") {
            ev.prevent_default();
            let all_ids: HashSet<String> = store.active_nodes().into_iter().map(|n| n.id).collect();
            store.selected_node_ids.set(all_ids);
            return;
        }

        match key.as_str() {
            "v" | "V" => store.active_tool.set(CanvasTool::Select),
            "h" | "H" => store.active_tool.set(CanvasTool::Pan),
            "x" | "X" => store.active_tool.set(CanvasTool::CutWire),
            "f" | "F" => store.active_tool.set(CanvasTool::Frame),
            "c" | "C" => store.active_tool.set(CanvasTool::Comment),
            "n" | "N" => toggle_popover(ActivePopover::AddNode),
            "Delete" | "Backspace" => {
                let sel = store.selected_node_ids.get_untracked();
                for id in sel {
                    store.remove_node(&id);
                }
            }
            "Escape" => {
                active_popover.set(None);
                wire_drop_state.set(None);
                context_menu.set(None);
                state.nodes_drawer.set(None);
                draft_wire.set(None);
                drag_action.set(None);
            }
            _ => {}
        }
    };

    let on_keyup = move |ev: web_sys::KeyboardEvent| {
        if ev.key() == " " {
            space_pan_held.set(false);
        }
    };

    let on_wheel = move |ev: web_sys::WheelEvent| {
        ev.prevent_default();
        let (cl, ct, _, _) = canvas_client_origin();
        let vp = store.active_viewport();

        if ev.ctrl_key() || ev.meta_key() || (ev.delta_mode() == 0 && !ev.shift_key() && ev.delta_x().abs() < 0.01) {
            let local_x = ev.client_x() as f64 - cl;
            let local_y = ev.client_y() as f64 - ct;
            let factor = if ev.delta_y() < 0.0 { 1.08 } else { 1.0 / 1.08 };
            let next = compute_zoom_at_point(&vp, vp.zoom * factor, local_x, local_y);
            store.set_viewport(next.x, next.y, next.zoom);
            return;
        }

        store.set_viewport(vp.x - ev.delta_x(), vp.y - ev.delta_y(), vp.zoom);
    };

    let on_canvas_mousedown = move |ev: web_sys::MouseEvent| {
        active_popover.set(None);
        wire_drop_state.set(None);
        context_menu.set(None);

        let btn = ev.button();
        let tool = store.active_tool.get_untracked();
        let is_pan = btn == 1 || tool == CanvasTool::Pan || space_pan_held.get_untracked();

        if is_pan {
            ev.prevent_default();
            let vp = store.active_viewport();
            drag_action.set(Some(DragAction::Pan {
                start_client_x: ev.client_x() as f64,
                start_client_y: ev.client_y() as f64,
                orig_vp_x: vp.x,
                orig_vp_y: vp.y,
            }));
            return;
        }

        if btn != 0 {
            return;
        }

        let (cl, ct, _, _) = canvas_client_origin();
        let vp = store.active_viewport();
        let (wx, wy) = screen_to_world(ev.client_x() as f64, ev.client_y() as f64, cl, ct, &vp);
        let snap = store.settings.get_untracked().snap_to_grid;

        match tool {
            CanvasTool::Frame => {
                store.add_node(
                    NodeKind::FrameGroup,
                    snap_coord_opt(wx, snap),
                    snap_coord_opt(wy, snap),
                );
                store.active_tool.set(CanvasTool::Select);
            }
            CanvasTool::Comment => {
                store.add_node(
                    NodeKind::CommentPin,
                    snap_coord_opt(wx, snap),
                    snap_coord_opt(wy, snap),
                );
                store.active_tool.set(CanvasTool::Select);
            }
            CanvasTool::Select => {
                if !ev.shift_key() {
                    store.selected_node_ids.set(HashSet::new());
                }
                drag_action.set(Some(DragAction::Marquee {
                    start_world_x: wx,
                    start_world_y: wy,
                    curr_world_x: wx,
                    curr_world_y: wy,
                }));
            }
            CanvasTool::CutWire | CanvasTool::Pan => {}
        }
    };

    let on_canvas_mousemove = move |ev: web_sys::MouseEvent| {
        let Some(action) = drag_action.get_untracked() else {
            return;
        };
        let (cl, ct, _, _) = canvas_client_origin();
        let vp = store.active_viewport();

        match action {
            DragAction::Pan {
                start_client_x,
                start_client_y,
                orig_vp_x,
                orig_vp_y,
            } => {
                let dx = ev.client_x() as f64 - start_client_x;
                let dy = ev.client_y() as f64 - start_client_y;
                store.set_viewport(orig_vp_x + dx, orig_vp_y + dy, vp.zoom);
            }
            DragAction::NodeDrag {
                node_ids,
                start_world_x,
                start_world_y,
                origins,
                snapshot_taken,
            } => {
                let (wx, wy) =
                    screen_to_world(ev.client_x() as f64, ev.client_y() as f64, cl, ct, &vp);
                let dx = wx - start_world_x;
                let dy = wy - start_world_y;
                let snap = store.settings.get_untracked().snap_to_grid;

                if !snapshot_taken && (dx.abs() > 1.5 || dy.abs() > 1.5) {
                    store.push_undo_snapshot();
                    drag_action.set(Some(DragAction::NodeDrag {
                        node_ids: node_ids.clone(),
                        start_world_x,
                        start_world_y,
                        origins: origins.clone(),
                        snapshot_taken: true,
                    }));
                }

                for (id, ox, oy) in origins {
                    store.move_node(
                        &id,
                        snap_coord_opt(ox + dx, snap),
                        snap_coord_opt(oy + dy, snap),
                        false,
                    );
                }
            }
            DragAction::WireDrag {
                start_x, start_y, ..
            } => {
                let (wx, wy) =
                    screen_to_world(ev.client_x() as f64, ev.client_y() as f64, cl, ct, &vp);
                draft_wire.set(Some(DraftWire {
                    start_x,
                    start_y,
                    end_x: wx,
                    end_y: wy,
                }));
            }
            DragAction::Marquee {
                start_world_x,
                start_world_y,
                ..
            } => {
                let (wx, wy) =
                    screen_to_world(ev.client_x() as f64, ev.client_y() as f64, cl, ct, &vp);
                drag_action.set(Some(DragAction::Marquee {
                    start_world_x,
                    start_world_y,
                    curr_world_x: wx,
                    curr_world_y: wy,
                }));
            }
        }
    };

    let on_canvas_mouseup = move |ev: web_sys::MouseEvent| {
        if let Some(action) = drag_action.get_untracked() {
            match action {
                DragAction::Marquee {
                    start_world_x,
                    start_world_y,
                    curr_world_x,
                    curr_world_y,
                } => {
                    let min_x = start_world_x.min(curr_world_x);
                    let max_x = start_world_x.max(curr_world_x);
                    let min_y = start_world_y.min(curr_world_y);
                    let max_y = start_world_y.max(curr_world_y);
                    if (max_x - min_x) > 6.0 && (max_y - min_y) > 6.0 {
                        let hits: HashSet<String> = store
                            .active_nodes()
                            .into_iter()
                            .filter(|n| {
                                let est_h = if n.kind == NodeKind::FrameGroup {
                                    n.data
                                        .get("height")
                                        .and_then(|v| v.as_f64())
                                        .unwrap_or(360.0)
                                        .max(180.0)
                                } else {
                                    180.0
                                };
                                n.x + n.width >= min_x
                                    && n.x <= max_x
                                    && n.y + est_h >= min_y
                                    && n.y <= max_y
                            })
                            .map(|n| n.id)
                            .collect();
                        store.selected_node_ids.set(hits);
                    }
                }
                DragAction::WireDrag {
                    source_node_id,
                    source_port_id,
                    source_port_type,
                    ..
                } => {
                    let (cl, ct, vw, vh) = canvas_client_origin();
                    let vp = store.active_viewport();
                    let (wx, wy) =
                        screen_to_world(ev.client_x() as f64, ev.client_y() as f64, cl, ct, &vp);
                    let screen_left = (ev.client_x() as f64 - cl).clamp(16.0, (vw - 260.0).max(16.0));
                    let screen_top = (ev.client_y() as f64 - ct).clamp(16.0, (vh - 300.0).max(16.0));
                    wire_drop_state.set(Some(WireDropState {
                        source_node_id,
                        source_port_id,
                        source_port_type,
                        drop_x: wx,
                        drop_y: wy,
                        screen_left,
                        screen_top,
                    }));
                    draft_wire.set(None);
                }
                _ => {}
            }
        }
        drag_action.set(None);
    };

    let on_canvas_contextmenu = move |ev: web_sys::MouseEvent| {
        ev.prevent_default();
        active_popover.set(None);
        wire_drop_state.set(None);
        let (cl, ct, _, _) = canvas_client_origin();
        let vp = store.active_viewport();
        let (wx, wy) = screen_to_world(ev.client_x() as f64, ev.client_y() as f64, cl, ct, &vp);
        context_menu.set(Some(ActiveContextMenu::Canvas {
            screen_x: ev.client_x() as f64,
            screen_y: ev.client_y() as f64,
            world_x: wx,
            world_y: wy,
        }));
    };

    let pan_from_minimap_event = move |ev: web_sys::MouseEvent| {
        let Some(mm_el) = minimap_ref.get_untracked() else {
            return;
        };
        let rect = mm_el.get_bounding_client_rect();
        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }
        let nodes = store.active_nodes();
        let (min_x, min_y, span_w, span_h) = minimap_world_bounds(&nodes);
        let rel_x = ((ev.client_x() as f64 - rect.left()) / rect.width()).clamp(0.0, 1.0);
        let rel_y = ((ev.client_y() as f64 - rect.top()) / rect.height()).clamp(0.0, 1.0);
        let target_wx = min_x + rel_x * span_w;
        let target_wy = min_y + rel_y * span_h;
        let (_, _, vw, vh) = canvas_client_origin();
        let vp = store.active_viewport();
        let z = clamp_zoom(vp.zoom);
        store.set_viewport(vw * 0.5 - target_wx * z, vh * 0.5 - target_wy * z, z);
    };

    let dot_canvas_class = move || {
        let tool = store.active_tool.get();
        let is_panning = matches!(drag_action.get(), Some(DragAction::Pan { .. }));
        let show_grid = store.settings.get().show_dot_grid;
        let tool_cls = if space_pan_held.get() || tool == CanvasTool::Pan {
            "tool-pan"
        } else {
            match tool {
                CanvasTool::Select => "tool-select",
                CanvasTool::Pan => "tool-pan",
                CanvasTool::CutWire => "tool-cut",
                CanvasTool::Frame => "tool-frame",
                CanvasTool::Comment => "tool-comment",
            }
        };
        let mut cls = format!("dot-grid-canvas {}", tool_cls);
        if is_panning {
            cls.push_str(" is-panning");
        }
        if !show_grid {
            cls.push_str(" grid-hidden");
        }
        cls
    };

    let dot_canvas_style = move || {
        let vp = current_page().viewport;
        let z = clamp_zoom(vp.zoom);
        let step = 24.0 * z;
        format!(
            "background-size: {:.2}px {:.2}px; background-position: {:.2}px {:.2}px;",
            step, step, vp.x, vp.y
        )
    };

    let world_transform_style = move || {
        let vp = current_page().viewport;
        let z = clamp_zoom(vp.zoom);
        format!("transform: translate({:.2}px, {:.2}px) scale({:.4});", vp.x, vp.y, z)
    };

    view! {
        <section
            class="nodes-workspace"
            tabindex="0"
            aria-label="Caelum Nodes Workspace"
            on:keydown=on_keydown
            on:keyup=on_keyup
        >
            <div
                node_ref=canvas_ref
                id="dot-grid-canvas"
                class=dot_canvas_class
                style=dot_canvas_style
                on:wheel=on_wheel
                on:mousedown=on_canvas_mousedown
                on:mousemove=on_canvas_mousemove
                on:mouseup=on_canvas_mouseup
                on:contextmenu=on_canvas_contextmenu
            >
                // ---- WORLD TRANSFORM LAYER ----
                <div id="nodes-world" style=world_transform_style>
                    <WireLayer
                        store=store
                        draft_wire=Signal::derive(move || draft_wire.get())
                    />

                    // ---- NODE CARDS ----
                    <For
                        each=move || current_page().nodes
                        key=|node: &CanvasNode| node.id.clone()
                        children=move |node: CanvasNode| {
                            let node_id = node.id.clone();
                            let node_id_sel = node.id.clone();
                            let node_id_drag = node.id.clone();
                            let node_id_pos = node.id.clone();
                            let node_id_status = node.id.clone();
                            let kind = node.kind;
                            let specs = kind.ports();

                            let wrap_class = move || {
                                let selected = store.selected_node_ids.get().contains(&node_id_sel);
                                let current_status = current_page()
                                    .nodes
                                    .into_iter()
                                    .find(|n| n.id == node_id_status)
                                    .map(|n| n.status)
                                    .unwrap_or(NodeStatus::Idle);
                                let mut cls = String::from("node-card-wrap");
                                if selected {
                                    cls.push_str(" is-selected");
                                }
                                if kind == NodeKind::FrameGroup {
                                    cls.push_str(" kind-frame");
                                }
                                if current_status == NodeStatus::Error {
                                    cls.push_str(" status-error");
                                }
                                cls
                            };

                            let node_for_body = node.clone();
                            let wrap_style = {
                                let node_fb = node.clone();
                                move || {
                                    let live = current_page()
                                        .nodes
                                        .into_iter()
                                        .find(|n| n.id == node_id_pos)
                                        .unwrap_or_else(|| node_fb.clone());
                                    format!(
                                        "left: {:.2}px; top: {:.2}px; width: {:.2}px;",
                                        live.x, live.y, live.width
                                    )
                                }
                            };

                            let on_node_mousedown = move |ev: web_sys::MouseEvent| {
                                if ev.button() != 0 {
                                    return;
                                }
                                if store.active_tool.get_untracked() != CanvasTool::Select {
                                    return;
                                }
                                if let Some(target) = ev
                                    .target()
                                    .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
                                {
                                    let tag = target.tag_name().to_ascii_uppercase();
                                    if tag == "INPUT" || tag == "TEXTAREA" || tag == "BUTTON" || tag == "SELECT" {
                                        return;
                                    }
                                }
                                ev.stop_propagation();

                                let mut sel = store.selected_node_ids.get_untracked();
                                if ev.shift_key() {
                                    if sel.contains(&node_id_drag) {
                                        sel.remove(&node_id_drag);
                                    } else {
                                        sel.insert(node_id_drag.clone());
                                    }
                                    store.selected_node_ids.set(sel.clone());
                                } else if !sel.contains(&node_id_drag) {
                                    sel.clear();
                                    sel.insert(node_id_drag.clone());
                                    store.selected_node_ids.set(sel.clone());
                                }

                                let (cl, ct, _, _) = canvas_client_origin();
                                let vp = store.active_viewport();
                                let (wx, wy) = screen_to_world(
                                    ev.client_x() as f64,
                                    ev.client_y() as f64,
                                    cl,
                                    ct,
                                    &vp,
                                );
                                let all_nodes = store.active_nodes();
                                let mut drag_ids: Vec<String> = sel.iter().cloned().collect();
                                if !ev.shift_key() {
                                    if let Some(dragged) = all_nodes.iter().find(|n| n.id == node_id_drag) {
                                        if dragged.kind == NodeKind::FrameGroup {
                                            let fx = dragged.x;
                                            let fy = dragged.y;
                                            let fw = dragged.width;
                                            let fh = dragged
                                                .data
                                                .get("height")
                                                .and_then(|v| v.as_f64())
                                                .unwrap_or(360.0)
                                                .max(180.0);
                                            for other in &all_nodes {
                                                if other.id == dragged.id {
                                                    continue;
                                                }
                                                let other_h = if other.kind == NodeKind::FrameGroup {
                                                    other
                                                        .data
                                                        .get("height")
                                                        .and_then(|v| v.as_f64())
                                                        .unwrap_or(360.0)
                                                        .max(180.0)
                                                } else if matches!(other.kind, NodeKind::FlowImage | NodeKind::FlowVideo) {
                                                    310.0
                                                } else {
                                                    220.0
                                                };
                                                let cx = other.x + other.width * 0.5;
                                                let cy = other.y + other_h * 0.5;
                                                let origin_inside = other.x >= fx
                                                    && other.x <= fx + fw
                                                    && other.y >= fy
                                                    && other.y <= fy + fh;
                                                let center_inside = cx >= fx
                                                    && cx <= fx + fw
                                                    && cy >= fy
                                                    && cy <= fy + fh;
                                                if (origin_inside || center_inside) && !drag_ids.contains(&other.id) {
                                                    drag_ids.push(other.id.clone());
                                                }
                                            }
                                        }
                                    }
                                }
                                let origins: Vec<(String, f64, f64)> = drag_ids
                                    .iter()
                                    .filter_map(|id| {
                                        all_nodes.iter().find(|n| &n.id == id).map(|n| (n.id.clone(), n.x, n.y))
                                    })
                                    .collect();

                                drag_action.set(Some(DragAction::NodeDrag {
                                    node_ids: sel,
                                    start_world_x: wx,
                                    start_world_y: wy,
                                    origins,
                                    snapshot_taken: false,
                                }));
                            };

                            let title_text = {
                                let nid = node_id.clone();
                                move || {
                                    current_page()
                                        .nodes
                                        .into_iter()
                                        .find(|n| n.id == nid)
                                        .map(|n| n.title)
                                        .unwrap_or_default()
                                }
                            };

                            let status_badge = {
                                let nid = node_id.clone();
                                move || {
                                    let st = current_page()
                                        .nodes
                                        .into_iter()
                                        .find(|n| n.id == nid)
                                        .map(|n| n.status)
                                        .unwrap_or(NodeStatus::Idle);
                                    match st {
                                        NodeStatus::Idle => None,
                                        NodeStatus::Running => Some(("node-status-pill running", "Running")),
                                        NodeStatus::Success => Some(("node-status-pill success", "Ready")),
                                        NodeStatus::Error => Some(("node-status-pill error", "Error")),
                                    }
                                }
                            };

                            let on_node_contextmenu = {
                                let nid = node_id.clone();
                                move |ev: web_sys::MouseEvent| {
                                    ev.prevent_default();
                                    ev.stop_propagation();
                                    active_popover.set(None);
                                    wire_drop_state.set(None);
                                    let mut sel = store.selected_node_ids.get_untracked();
                                    if !sel.contains(&nid) {
                                        sel.clear();
                                        sel.insert(nid.clone());
                                        store.selected_node_ids.set(sel);
                                    }
                                    context_menu.set(Some(ActiveContextMenu::Node {
                                        node_id: nid.clone(),
                                        screen_x: ev.client_x() as f64,
                                        screen_y: ev.client_y() as f64,
                                    }));
                                }
                            };

                            let is_single_selected = {
                                let nid = node_id.clone();
                                move || {
                                    let sel = store.selected_node_ids.get();
                                    sel.len() == 1 && sel.contains(&nid)
                                }
                            };

                            let nid_toolbar = node_id.clone();
                            let nid_ports = node_id.clone();

                            view! {
                                <div
                                    class=wrap_class
                                    style=wrap_style
                                    data-node-id=node_id
                                    on:mousedown=on_node_mousedown
                                    on:contextmenu=on_node_contextmenu
                                >
                                    <Show when=is_single_selected>
                                        <FloatingNodeToolbar
                                            node_id=nid_toolbar.clone()
                                            store=store
                                            on_run=run_single_node
                                        />
                                    </Show>

                                    <Show when=move || !matches!(kind, NodeKind::FrameGroup | NodeKind::CommentPin)>
                                        {
                                            let title_fn = title_text.clone();
                                            let status_fn = status_badge.clone();
                                            view! {
                                                <div class="node-ext-header">
                                                    <div class="node-ext-title-row">
                                                        <span class="node-ext-title">{title_fn}</span>
                                                    </div>
                                                    <div style="display:flex;align-items:center;gap:6px;">
                                                        {move || status_fn().map(|(cls, lbl)| view! {
                                                            <span class=cls>{lbl}</span>
                                                        })}
                                                        <span class="node-ext-badge">{node_badge_text(kind)}</span>
                                                    </div>
                                                </div>
                                            }
                                        }
                                    </Show>

                                    {match kind {
                                        NodeKind::FrameGroup | NodeKind::CommentPin => {
                                            view! {
                                                <UtilityNodeBody node=node_for_body store=store />
                                            }.into_any()
                                        }
                                        _ => {
                                            view! {
                                                <div class="node-card-body">
                                                    {specs.into_iter().map(|spec| {
                                                        let pid = spec.id.clone();
                                                        let pid_check = spec.id.clone();
                                                        let pid_down = spec.id.clone();
                                                        let pid_up = spec.id.clone();
                                                        let pdir = spec.direction;
                                                        let ptype = spec.port_type;
                                                        let nid_p = nid_ports.clone();
                                                        let nid_m = nid_ports.clone();
                                                        let nid_conn = nid_ports.clone();

                                                        let (_, dy) = port_local_offset(kind, pdir, &pid);
                                                        let top_px = (dy - 22.0 - 14.0).max(8.0);
                                                        let dir_cls = match pdir {
                                                            PortDirection::In => "port-in",
                                                            PortDirection::Out => "port-out",
                                                        };

                                                        let port_cls = move || {
                                                            let connected = current_page().edges.iter().any(|e| match pdir {
                                                                PortDirection::Out => e.source_node_id == nid_conn && e.source_port_id == pid_check,
                                                                PortDirection::In => e.target_node_id == nid_conn && e.target_port_id == pid_check,
                                                            });
                                                            let compat = matches!(
                                                                drag_action.get(),
                                                                Some(DragAction::WireDrag { source_port_type, .. })
                                                                if pdir == PortDirection::In && is_port_compatible(source_port_type, ptype)
                                                            );
                                                            let mut c = format!("node-port-dot {}", dir_cls);
                                                            if connected {
                                                                c.push_str(" is-connected");
                                                            }
                                                            if compat {
                                                                c.push_str(" is-compatible");
                                                            }
                                                            c
                                                        };

                                                        let badge = port_badge_text(&spec);
                                                        let label = spec.label.clone();

                                                        view! {
                                                            <div
                                                                class=port_cls
                                                                style=format!("top: {:.1}px;", top_px)
                                                                title=label
                                                                data-port-id=pid.clone()
                                                                data-port-dir=match pdir { PortDirection::In => "in", PortDirection::Out => "out" }
                                                                on:mousedown=move |ev: web_sys::MouseEvent| {
                                                                    if pdir != PortDirection::Out || ev.button() != 0 {
                                                                        return;
                                                                    }
                                                                    ev.stop_propagation();
                                                                    if let Some(n) = store.active_nodes().into_iter().find(|n| n.id == nid_p) {
                                                                        let p = port_world_position(&n, PortDirection::Out, &pid_down);
                                                                        drag_action.set(Some(DragAction::WireDrag {
                                                                            source_node_id: nid_p.clone(),
                                                                            source_port_id: pid_down.clone(),
                                                                            source_port_type: ptype,
                                                                            start_x: p.x,
                                                                            start_y: p.y,
                                                                        }));
                                                                        draft_wire.set(Some(DraftWire {
                                                                            start_x: p.x,
                                                                            start_y: p.y,
                                                                            end_x: p.x,
                                                                            end_y: p.y,
                                                                        }));
                                                                    }
                                                                }
                                                                on:mouseup=move |ev: web_sys::MouseEvent| {
                                                                    if pdir != PortDirection::In {
                                                                        return;
                                                                    }
                                                                    if let Some(DragAction::WireDrag {
                                                                        source_node_id,
                                                                        source_port_id,
                                                                        source_port_type,
                                                                        ..
                                                                    }) = drag_action.get_untracked()
                                                                    {
                                                                        ev.stop_propagation();
                                                                        if source_node_id != nid_m && is_port_compatible(source_port_type, ptype) {
                                                                            if let Err(err) = store.add_edge(
                                                                                &source_node_id,
                                                                                &source_port_id,
                                                                                &nid_m,
                                                                                &pid_up,
                                                                            ) {
                                                                                state.notify(err, true);
                                                                            }
                                                                        }
                                                                        draft_wire.set(None);
                                                                        drag_action.set(None);
                                                                    }
                                                                }
                                                            >
                                                                <span>{badge}</span>
                                                            </div>
                                                        }
                                                    }).collect_view()}

                                                    {match kind {
                                                        NodeKind::ImageUpload
                                                        | NodeKind::TabScrape
                                                        | NodeKind::TrendsRadar
                                                        | NodeKind::AssetsLibrary => view! {
                                                            <CaptureNodeBody node=node_for_body store=store state=state />
                                                        }.into_any(),
                                                        NodeKind::PromptStudio | NodeKind::MagicExpander => view! {
                                                            <PromptNodeBody node=node_for_body store=store app_state=state />
                                                        }.into_any(),
                                                        NodeKind::ListSplitter | NodeKind::TextNote => view! {
                                                            <UtilityNodeBody node=node_for_body store=store />
                                                        }.into_any(),
                                                        NodeKind::FlowImage | NodeKind::FlowVideo => view! {
                                                            <FlowNodeBody
                                                                node=node_for_body
                                                                store=store
                                                                app_state=state
                                                                on_run_node=run_single_node
                                                            />
                                                        }.into_any(),
                                                        NodeKind::ImageUpscaler
                                                        | NodeKind::ImageVariations
                                                        | NodeKind::StockMetadata
                                                        | NodeKind::AutoDownload => view! {
                                                            <ExportNodeBody node=node_for_body store=store />
                                                        }.into_any(),
                                                        NodeKind::FrameGroup | NodeKind::CommentPin => unreachable!(),
                                                    }}
                                                </div>
                                            }.into_any()
                                        }
                                    }}
                                </div>
                            }
                        }
                    />

                    // ---- MARQUEE SELECTION BOX ----
                    {move || {
                        if let Some(DragAction::Marquee {
                            start_world_x,
                            start_world_y,
                            curr_world_x,
                            curr_world_y,
                        }) = drag_action.get()
                        {
                            let left = start_world_x.min(curr_world_x);
                            let top = start_world_y.min(curr_world_y);
                            let w = (curr_world_x - start_world_x).abs();
                            let h = (curr_world_y - start_world_y).abs();
                            if w > 2.0 || h > 2.0 {
                                return Some(view! {
                                    <div
                                        class="canvas-marquee-box"
                                        style=format!(
                                            "left:{:.2}px;top:{:.2}px;width:{:.2}px;height:{:.2}px;",
                                            left, top, w, h
                                        )
                                    ></div>
                                });
                            }
                        }
                        None
                    }}
                </div>
            </div>

            // ---- LEFT FLOATING VERTICAL TOOL RAIL ----
            <aside class="nodes-tool-rail" aria-label="Canvas Tools">
                <button
                    type="button"
                    title="Add Node (N)"
                    class=move || if active_popover.get() == Some(ActivePopover::AddNode) { "rail-tool-btn active" } else { "rail-tool-btn" }
                    on:click=move |ev| {
                        ev.stop_propagation();
                        toggle_popover(ActivePopover::AddNode);
                    }
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <Show
                            when=move || active_popover.get() == Some(ActivePopover::AddNode)
                            fallback=|| view! { <path d="M5 12h14"></path><path d="M12 5v14"></path> }
                        >
                            <path d="M18 6 6 18"></path><path d="m6 6 12 12"></path>
                        </Show>
                    </svg>
                </button>

                <button
                    type="button"
                    title="Select (V)"
                    class=move || if store.active_tool.get() == CanvasTool::Select { "rail-tool-btn active" } else { "rail-tool-btn" }
                    on:click=move |_| store.active_tool.set(CanvasTool::Select)
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="m4 4 7.07 17 2.51-7.39L21 11.07z"></path>
                    </svg>
                </button>

                <button
                    type="button"
                    title="Pan (H / Space)"
                    class=move || if store.active_tool.get() == CanvasTool::Pan { "rail-tool-btn active" } else { "rail-tool-btn" }
                    on:click=move |_| store.active_tool.set(CanvasTool::Pan)
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M18 11V6a2 2 0 0 0-2-2a2 2 0 0 0-2 2"></path>
                        <path d="M14 10V4a2 2 0 0 0-2-2a2 2 0 0 0-2 2v2"></path>
                        <path d="M10 10.5V6a2 2 0 0 0-2-2a2 2 0 0 0-2 2v8"></path>
                        <path d="M18 8a2 2 0 1 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.86-5.99-2.34l-3.6-3.6a2 2 0 0 1 2.83-2.82L7 15"></path>
                    </svg>
                </button>

                <button
                    type="button"
                    title="Cut Wire (X)"
                    class=move || if store.active_tool.get() == CanvasTool::CutWire { "rail-tool-btn cut-active" } else { "rail-tool-btn" }
                    on:click=move |_| store.active_tool.set(CanvasTool::CutWire)
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <circle cx="6" cy="6" r="3"></circle>
                        <path d="M8.12 8.12 12 12"></path>
                        <path d="M20 4 8.12 15.88"></path>
                        <circle cx="6" cy="18" r="3"></circle>
                        <path d="M14.8 14.8 20 20"></path>
                    </svg>
                </button>

                <button
                    type="button"
                    title="Frame (F)"
                    class=move || if store.active_tool.get() == CanvasTool::Frame { "rail-tool-btn active" } else { "rail-tool-btn" }
                    on:click=move |_| store.active_tool.set(CanvasTool::Frame)
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <line x1="22" x2="2" y1="6" y2="6"></line>
                        <line x1="22" x2="2" y1="18" y2="18"></line>
                        <line x1="6" x2="6" y1="2" y2="22"></line>
                        <line x1="18" x2="18" y1="2" y2="22"></line>
                    </svg>
                </button>

                <button
                    type="button"
                    title="Comment (C)"
                    class=move || if store.active_tool.get() == CanvasTool::Comment { "rail-tool-btn active" } else { "rail-tool-btn" }
                    on:click=move |_| store.active_tool.set(CanvasTool::Comment)
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"></path>
                    </svg>
                </button>

                <div class="rail-divider"></div>

                <button
                    type="button"
                    title="Undo (Cmd+Z)"
                    class="rail-tool-btn"
                    disabled=move || store.undo_stack.get().is_empty()
                    on:click=move |_| {
                        store.undo();
                    }
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M9 14 4 9l5-5"></path>
                        <path d="M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5a5.5 5.5 0 0 1-5.5 5.5H11"></path>
                    </svg>
                </button>

                <button
                    type="button"
                    title="Redo (Cmd+Shift+Z)"
                    class="rail-tool-btn"
                    disabled=move || store.redo_stack.get().is_empty()
                    on:click=move |_| {
                        store.redo();
                    }
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="m15 14 5-5-5-5"></path>
                        <path d="M20 9H9.5A5.5 5.5 0 0 0 4 14.5A5.5 5.5 0 0 0 9.5 20H13"></path>
                    </svg>
                </button>

                <button
                    type="button"
                    title="Nodes Settings"
                    class=move || if state.nodes_drawer.get().as_deref() == Some("settings") { "rail-tool-btn active" } else { "rail-tool-btn" }
                    on:click=move |ev| {
                        ev.stop_propagation();
                        active_popover.set(None);
                        wire_drop_state.set(None);
                        context_menu.set(None);
                        state.nodes_drawer.update(|cur| {
                            if cur.as_deref() == Some("settings") {
                                *cur = None;
                            } else {
                                *cur = Some("settings".to_string());
                            }
                        });
                    }
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"></path>
                        <circle cx="12" cy="12" r="3"></circle>
                    </svg>
                </button>
            </aside>

            // ---- POPOVER: ADD NODE (308px + 236px Description Card) ----
            <Show when=move || active_popover.get() == Some(ActivePopover::AddNode)>
                <AddNodePopover
                    on_insert=Callback::new(move |kind| spawn_node_at(kind))
                    on_see_all=Callback::new(move |_| active_popover.set(Some(ActivePopover::FullCatalog)))
                    on_close=Callback::new(move |_| {
                        pending_spawn_pos.set(None);
                        active_popover.set(None);
                    })
                />
            </Show>

            // ---- MODAL: FULL 16-NODE CATALOG ----
            <Show when=move || active_popover.get() == Some(ActivePopover::FullCatalog)>
                <FullCatalogModal
                    on_insert=Callback::new(move |kind| spawn_node_at(kind))
                    on_close=Callback::new(move |_| {
                        pending_spawn_pos.set(None);
                        active_popover.set(None);
                    })
                />
            </Show>

            // ---- POPOVER: WIRE-DROP QUICK ADD ----
            {move || {
                wire_drop_state.get().map(|wd| {
                    view! {
                        <WireDropQuickAdd
                            store=store
                            source_node_id=wd.source_node_id
                            source_port_id=wd.source_port_id
                            source_port_type=wd.source_port_type
                            drop_x=wd.drop_x
                            drop_y=wd.drop_y
                            screen_left=wd.screen_left
                            screen_top=wd.screen_top
                            on_done=Callback::new(move |res: Result<String, String>| {
                                match res {
                                    Ok(new_id) => {
                                        let mut sel = HashSet::new();
                                        sel.insert(new_id);
                                        store.selected_node_ids.set(sel);
                                        store.persist_to_storage();
                                    }
                                    Err(err) => state.notify(err, true),
                                }
                                wire_drop_state.set(None);
                            })
                            on_cancel=Callback::new(move |_| wire_drop_state.set(None))
                        />
                    }
                })
            }}

            // ---- CONTEXT MENUS (Canvas / Node) ----
            {move || {
                context_menu.get().map(|menu| match menu {
                    ActiveContextMenu::Canvas {
                        screen_x,
                        screen_y,
                        world_x,
                        world_y,
                    } => view! {
                        <CanvasContextMenu
                            store=store
                            state=state
                            screen_x=screen_x
                            screen_y=screen_y
                            world_x=world_x
                            world_y=world_y
                            on_add_node=Callback::new(move |(wx, wy): (f64, f64)| {
                                pending_spawn_pos.set(Some((wx, wy)));
                                active_popover.set(Some(ActivePopover::AddNode));
                            })
                            on_paste=Callback::new(move |(wx, wy): (f64, f64)| {
                                let clip = clipboard_nodes.get_untracked();
                                if clip.is_empty() {
                                    state.notify("Clipboard empty — select node & press Cmd/Ctrl+C", true);
                                    return;
                                }
                                let base_x = clip.iter().map(|n| n.x).fold(f64::INFINITY, f64::min);
                                let base_y = clip.iter().map(|n| n.y).fold(f64::INFINITY, f64::min);
                                let mut next_sel = HashSet::new();
                                for n in clip {
                                    let created = store.add_node(
                                        n.kind,
                                        wx + (n.x - base_x),
                                        wy + (n.y - base_y),
                                    );
                                    store.update_node_data(&created.id, n.data.clone());
                                    next_sel.insert(created.id);
                                }
                                store.selected_node_ids.set(next_sel);
                                store.persist_to_storage();
                            })
                            on_zoom_to_fit=Callback::new(move |_| zoom_to_fit())
                            on_reset_view=Callback::new(move |_| zoom_to_exact(1.0))
                            on_close=Callback::new(move |_| context_menu.set(None))
                        />
                    }.into_any(),
                    ActiveContextMenu::Node {
                        node_id,
                        screen_x,
                        screen_y,
                    } => view! {
                        <NodeContextMenu
                            store=store
                            state=state
                            node_id=node_id
                            screen_x=screen_x
                            screen_y=screen_y
                            on_run_node=run_single_node
                            on_add_connected=Callback::new(move |src_id: String| {
                                let Some(src_node) = store.active_nodes().into_iter().find(|n| n.id == src_id) else {
                                    return;
                                };
                                let Some(out_port) = src_node.ports().into_iter().find(|p| p.direction == PortDirection::Out) else {
                                    return;
                                };
                                let p = port_world_position(&src_node, PortDirection::Out, &out_port.id);
                                let vp = store.active_viewport();
                                let z = clamp_zoom(vp.zoom);
                                let (_, _, vw, vh) = canvas_client_origin();
                                let drop_x = src_node.x + src_node.width + 96.0;
                                let drop_y = src_node.y + 42.0;
                                let screen_left = (p.x * z + vp.x + 24.0).clamp(16.0, (vw - 260.0).max(16.0));
                                let screen_top = (p.y * z + vp.y - 24.0).clamp(16.0, (vh - 300.0).max(16.0));
                                wire_drop_state.set(Some(WireDropState {
                                    source_node_id: src_node.id,
                                    source_port_id: out_port.id,
                                    source_port_type: out_port.port_type,
                                    drop_x,
                                    drop_y,
                                    screen_left,
                                    screen_top,
                                }));
                            })
                            on_close=Callback::new(move |_| context_menu.set(None))
                        />
                    }.into_any(),
                })
            }}

            // ---- RIGHT DRAWERS & MODALS (Flows, Runs, Share, Settings) ----
            <Show when=move || state.nodes_drawer.get().as_deref() == Some("flows")>
                <SavedFlowsDrawer
                    store=store
                    state=state
                    on_close=Callback::new(move |_| state.nodes_drawer.set(None))
                />
            </Show>

            <Show when=move || state.nodes_drawer.get().as_deref() == Some("runs")>
                <PipelineHistoryDrawer
                    store=store
                    state=state
                    run_logs=run_logs
                    on_rerun_pipeline=run_full_pipeline
                    on_close=Callback::new(move |_| state.nodes_drawer.set(None))
                />
            </Show>

            <Show when=move || state.nodes_drawer.get().as_deref() == Some("share")>
                <ShareExportModal
                    store=store
                    state=state
                    on_close=Callback::new(move |_| state.nodes_drawer.set(None))
                />
            </Show>

            <Show when=move || state.nodes_drawer.get().as_deref() == Some("settings")>
                <NodesSettingsModal
                    store=store
                    state=state
                    on_close=Callback::new(move |_| state.nodes_drawer.set(None))
                />
            </Show>

            // ---- BOTTOM-LEFT PAGE SWITCHER ----
            <div class="nodes-bottom-left" on:mousedown=move |ev| ev.stop_propagation()>
                <button
                    type="button"
                    class=move || if active_popover.get() == Some(ActivePopover::PageSwitcher) { "bottom-pill-btn active" } else { "bottom-pill-btn" }
                    on:click=move |_| toggle_popover(ActivePopover::PageSwitcher)
                >
                    <span>{move || current_page().name}</span>
                    <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="#94949E" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="m18 15-6-6-6 6"></path>
                    </svg>
                </button>

                <Show when=move || active_popover.get() == Some(ActivePopover::PageSwitcher)>
                    <section class="canvas-popover popover-page-switcher" aria-label="Page Switcher">
                        <div class="popover-section-label">"Pages"</div>
                        {move || {
                            let active_id = store.active_page_id.get();
                            store.pages.get().into_iter().map(|page| {
                                let pid = page.id.clone();
                                let pid_click = page.id.clone();
                                let is_active = pid == active_id;
                                let node_count = page.nodes.len();
                                view! {
                                    <button
                                        type="button"
                                        class=if is_active { "popover-row-btn active" } else { "popover-row-btn" }
                                        on:click=move |_| {
                                            store.switch_page(&pid_click);
                                            active_popover.set(None);
                                        }
                                    >
                                        <span>{page.name}</span>
                                        {if is_active {
                                            view! {
                                                <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="#FF7A1A" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                    <path d="M20 6 9 17l-5-5"></path>
                                                </svg>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <span class="popover-kbd">{format!("{} nodes", node_count)}</span>
                                            }.into_any()
                                        }}
                                    </button>
                                }
                            }).collect_view()
                        }}
                        <div class="popover-divider"></div>
                        <button
                            type="button"
                            class="popover-row-btn accent-action"
                            on:click=move |_| {
                                store.add_page(None);
                                active_popover.set(None);
                                state.notify("Created new canvas page", false);
                            }
                        >
                            <span>"+ New Page"</span>
                        </button>
                    </section>
                </Show>
            </div>

            // ---- BOTTOM-RIGHT CONTROLS (View Options, MiniMap, Zoom) ----
            <div class="nodes-bottom-right" on:mousedown=move |ev| ev.stop_propagation()>
                <div class="bottom-control-group">
                    <button
                        type="button"
                        title="View Options"
                        class=move || if active_popover.get() == Some(ActivePopover::ViewOptions) { "bottom-icon-btn active" } else { "bottom-icon-btn" }
                        on:click=move |_| toggle_popover(ActivePopover::ViewOptions)
                    >
                        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"></path>
                            <circle cx="12" cy="12" r="3"></circle>
                        </svg>
                    </button>

                    <button
                        type="button"
                        title="Toggle MiniMap"
                        class=move || if show_minimap.get() { "bottom-icon-btn active" } else { "bottom-icon-btn" }
                        on:click=move |_| show_minimap.update(|v| *v = !*v)
                    >
                        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M14.106 5.553a2 2 0 0 0 1.788 0l3.659-1.83A1 1 0 0 1 21 4.619v12.764a1 1 0 0 1-.553.894l-4.553 2.277a2 2 0 0 1-1.788 0l-4.212-2.106a2 2 0 0 0-1.788 0l-3.659 1.83A1 1 0 0 1 3 19.381V6.618a1 1 0 0 1 .553-.894l4.553-2.277a2 2 0 0 1 1.788 0z"></path>
                            <path d="M15 5.764v15"></path>
                            <path d="M9 3.236v15"></path>
                        </svg>
                    </button>

                    <div class="bottom-sep"></div>

                    <button
                        type="button"
                        title="Zoom Menu"
                        class=move || if active_popover.get() == Some(ActivePopover::ZoomMenu) { "bottom-zoom-trigger active" } else { "bottom-zoom-trigger" }
                        on:click=move |_| toggle_popover(ActivePopover::ZoomMenu)
                    >
                        <span>{move || format!("{}%", (clamp_zoom(current_page().viewport.zoom) * 100.0).round() as i32)}</span>
                        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="#94949E" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="m18 15-6-6-6 6"></path>
                        </svg>
                    </button>
                </div>
            </div>

            // ---- POPOVER: VIEW OPTIONS ----
            <Show when=move || active_popover.get() == Some(ActivePopover::ViewOptions)>
                <section
                    class="canvas-popover popover-view-options"
                    aria-label="View Options"
                    on:mousedown=move |ev| ev.stop_propagation()
                >
                    <div class="popover-section-label" style="padding:0;">"View Options"</div>

                    <div class="popover-toggle-row">
                        <span>"Show connections"</span>
                        <button
                            type="button"
                            class=move || if store.settings.get().show_connections { "mono-toggle-switch on" } else { "mono-toggle-switch" }
                            on:click=move |_| store.settings.update(|s| s.show_connections = !s.show_connections)
                        >
                            <span class="mono-toggle-knob"></span>
                        </button>
                    </div>

                    <div style="display:flex;flex-direction:column;gap:5px;">
                        <span style="font-size:10px;color:#94949E;">"Connection Style"</span>
                        <div class="wire-style-segmented">
                            <button
                                type="button"
                                class=move || if store.settings.get().wire_style == WireStyle::Bezier { "wire-style-seg-btn active" } else { "wire-style-seg-btn" }
                                on:click=move |_| store.settings.update(|s| s.wire_style = WireStyle::Bezier)
                            >
                                "Bezier"
                            </button>
                            <button
                                type="button"
                                class=move || if store.settings.get().wire_style == WireStyle::Palma { "wire-style-seg-btn active" } else { "wire-style-seg-btn" }
                                on:click=move |_| store.settings.update(|s| s.wire_style = WireStyle::Palma)
                            >
                                "Palma"
                            </button>
                        </div>
                    </div>

                    <div class="popover-toggle-row">
                        <span>"Show dot-grid"</span>
                        <button
                            type="button"
                            class=move || if store.settings.get().show_dot_grid { "mono-toggle-switch on" } else { "mono-toggle-switch" }
                            on:click=move |_| store.settings.update(|s| s.show_dot_grid = !s.show_dot_grid)
                        >
                            <span class="mono-toggle-knob"></span>
                        </button>
                    </div>

                    <div class="popover-toggle-row">
                        <span>"Snap to 24px grid"</span>
                        <button
                            type="button"
                            class=move || if store.settings.get().snap_to_grid { "mono-toggle-switch on" } else { "mono-toggle-switch" }
                            on:click=move |_| store.settings.update(|s| s.snap_to_grid = !s.snap_to_grid)
                        >
                            <span class="mono-toggle-knob"></span>
                        </button>
                    </div>

                    <div class="popover-divider"></div>
                    <button
                        type="button"
                        class="popover-row-btn accent-action"
                        on:click=move |_| {
                            store.auto_layout_active_page();
                            active_popover.set(None);
                            state.notify("Auto-layout applied (24px grid)", false);
                        }
                    >
                        <span>"Auto-layout"</span>
                        <kbd class="popover-kbd">"Tidy"</kbd>
                    </button>
                </section>
            </Show>

            // ---- POPOVER: ZOOM MENU ----
            <Show when=move || active_popover.get() == Some(ActivePopover::ZoomMenu)>
                <section
                    class="canvas-popover popover-zoom-menu"
                    aria-label="Zoom Menu"
                    on:mousedown=move |ev| ev.stop_propagation()
                >
                    <button
                        type="button"
                        class="popover-row-btn"
                        on:click=move |_| {
                            zoom_by_factor(1.15);
                        }
                    >
                        <span>"Zoom in"</span>
                        <kbd class="popover-kbd">"⌘+"</kbd>
                    </button>
                    <button
                        type="button"
                        class="popover-row-btn"
                        on:click=move |_| {
                            zoom_by_factor(1.0 / 1.15);
                        }
                    >
                        <span>"Zoom out"</span>
                        <kbd class="popover-kbd">"⌘-"</kbd>
                    </button>
                    <button
                        type="button"
                        class="popover-row-btn"
                        on:click=move |_| {
                            zoom_to_fit();
                            active_popover.set(None);
                        }
                    >
                        <span>"Zoom to fit"</span>
                        <kbd class="popover-kbd">"⇧1"</kbd>
                    </button>
                    <div class="popover-divider"></div>
                    <button
                        type="button"
                        class=move || if (current_page().viewport.zoom - 1.5).abs() < 0.02 { "popover-row-btn active" } else { "popover-row-btn" }
                        on:click=move |_| {
                            zoom_to_exact(1.5);
                            active_popover.set(None);
                        }
                    >
                        <span class="popover-kbd" style="color:#F4F4F5;">"150%"</span>
                    </button>
                    <button
                        type="button"
                        class=move || if (current_page().viewport.zoom - 1.0).abs() < 0.02 { "popover-row-btn active" } else { "popover-row-btn" }
                        on:click=move |_| {
                            zoom_to_exact(1.0);
                            active_popover.set(None);
                        }
                    >
                        <span class="popover-kbd" style="color:#F4F4F5;">"100%"</span>
                        <kbd class="popover-kbd">"⌘0"</kbd>
                    </button>
                    <button
                        type="button"
                        class=move || if (current_page().viewport.zoom - 0.5).abs() < 0.02 { "popover-row-btn active" } else { "popover-row-btn" }
                        on:click=move |_| {
                            zoom_to_exact(0.5);
                            active_popover.set(None);
                        }
                    >
                        <span class="popover-kbd" style="color:#F4F4F5;">"50%"</span>
                    </button>
                </section>
            </Show>

            // ---- MINIMAP (220x142px) ----
            <Show when=move || show_minimap.get()>
                <section
                    class="canvas-minimap-panel"
                    style=move || if active_popover.get().is_some() { "bottom: 224px;" } else { "" }
                    aria-label="Canvas MiniMap"
                    on:mousedown=move |ev| ev.stop_propagation()
                >
                    <div class="minimap-header">
                        <span class="minimap-title">"MiniMap"</span>
                        <span class="minimap-count">{move || format!("{} Nodes", current_page().nodes.len())}</span>
                    </div>
                    <div
                        node_ref=minimap_ref
                        class="minimap-viewport-well"
                        on:mousedown=move |ev| {
                            ev.stop_propagation();
                            pan_from_minimap_event(ev);
                        }
                    >
                        {move || {
                            let page = current_page();
                            let nodes = page.nodes;
                            let sel = store.selected_node_ids.get();
                            let (min_x, min_y, span_w, span_h) = minimap_world_bounds(&nodes);
                            let mm_w = 198.0;
                            let mm_h = 98.0;

                            let blocks = nodes.into_iter().map(|n| {
                                let left = ((n.x - min_x) / span_w) * mm_w;
                                let top = ((n.y - min_y) / span_h) * mm_h;
                                let w = ((n.width / span_w) * mm_w).max(6.0);
                                let h = ((200.0 / span_h) * mm_h).max(5.0);
                                let is_sel = sel.contains(&n.id);
                                let mut cls = String::from("minimap-node-block");
                                if is_sel {
                                    cls.push_str(" selected");
                                }
                                if n.status == NodeStatus::Running {
                                    cls.push_str(" running");
                                }
                                view! {
                                    <div
                                        class=cls
                                        style=format!("left:{:.1}px;top:{:.1}px;width:{:.1}px;height:{:.1}px;", left, top, w, h)
                                    ></div>
                                }
                            }).collect_view();

                            let vp = page.viewport;
                            let (_, _, vw, vh) = canvas_client_origin();
                            let z = clamp_zoom(vp.zoom);
                            let view_wx = -vp.x / z;
                            let view_wy = -vp.y / z;
                            let view_ww = vw / z;
                            let view_wh = vh / z;
                            let r_left = (((view_wx - min_x) / span_w) * mm_w).clamp(0.0, mm_w - 10.0);
                            let r_top = (((view_wy - min_y) / span_h) * mm_h).clamp(0.0, mm_h - 10.0);
                            let r_w = ((view_ww / span_w) * mm_w).clamp(12.0, mm_w);
                            let r_h = ((view_wh / span_h) * mm_h).clamp(10.0, mm_h);

                            view! {
                                {blocks}
                                <div
                                    class="minimap-viewport-rect"
                                    style=format!("left:{:.1}px;top:{:.1}px;width:{:.1}px;height:{:.1}px;", r_left, r_top, r_w, r_h)
                                ></div>
                            }
                        }}
                    </div>
                </section>
            </Show>
        </section>
    }
}

fn minimap_world_bounds(nodes: &[CanvasNode]) -> (f64, f64, f64, f64) {
    if nodes.is_empty() {
        return (0.0, 0.0, 1600.0, 900.0);
    }
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for n in nodes {
        min_x = min_x.min(n.x);
        min_y = min_y.min(n.y);
        max_x = max_x.max(n.x + n.width);
        max_y = max_y.max(n.y + 300.0);
    }
    let pad = 160.0;
    let x0 = min_x - pad;
    let y0 = min_y - pad;
    let w = (max_x - min_x + pad * 2.0).max(800.0);
    let h = (max_y - min_y + pad * 2.0).max(500.0);
    (x0, y0, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_coord_rounds_to_24px_grid() {
        assert_eq!(snap_coord_opt(13.0, true), 24.0);
        assert_eq!(snap_coord_opt(11.0, true), 0.0);
        assert_eq!(snap_coord_opt(37.0, true), 48.0);
        assert_eq!(snap_coord_opt(13.5, false), 13.5);
    }

    #[test]
    fn zoom_clamps_between_025_and_20() {
        assert_eq!(clamp_zoom(0.1), 0.25);
        assert_eq!(clamp_zoom(3.5), 2.0);
        assert_eq!(clamp_zoom(1.25), 1.25);
    }

    #[test]
    fn screen_to_world_inverts_viewport_transform() {
        let vp = Viewport {
            x: 100.0,
            y: 50.0,
            zoom: 0.5,
        };
        let (wx, wy) = screen_to_world(300.0, 250.0, 0.0, 50.0, &vp);
        assert_eq!((wx, wy), (400.0, 300.0));
    }

    #[test]
    fn zoom_to_fit_centers_nodes_within_bounds() {
        let nodes = vec![CanvasNode {
            id: "a".into(),
            kind: NodeKind::ImageUpload,
            title: "A".into(),
            x: 100.0,
            y: 100.0,
            width: 200.0,
            status: NodeStatus::Idle,
            data: serde_json::json!({}),
            outputs: None,
            status_message: None,
        }];
        let vp = compute_zoom_to_fit(&nodes, 1000.0, 800.0, 48.0);
        assert!(vp.zoom >= 0.25 && vp.zoom <= 2.0);
    }

    #[test]
    fn zoom_to_fit_respects_frame_group_custom_height() {
        let tall = vec![CanvasNode {
            id: "fg".into(),
            kind: NodeKind::FrameGroup,
            title: "Group".into(),
            x: 0.0,
            y: 0.0,
            width: 520.0,
            status: NodeStatus::Idle,
            data: serde_json::json!({ "height": 1200.0 }),
            outputs: None,
            status_message: None,
        }];
        let short = vec![CanvasNode {
            id: "fg2".into(),
            kind: NodeKind::FrameGroup,
            title: "Group".into(),
            x: 0.0,
            y: 0.0,
            width: 520.0,
            status: NodeStatus::Idle,
            data: serde_json::json!({ "height": 360.0 }),
            outputs: None,
            status_message: None,
        }];
        let vp_tall = compute_zoom_to_fit(&tall, 1000.0, 800.0, 48.0);
        let vp_short = compute_zoom_to_fit(&short, 1000.0, 800.0, 48.0);
        assert!(vp_tall.zoom < vp_short.zoom);
    }
}

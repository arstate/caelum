#![allow(dead_code)]

use std::collections::{HashMap, HashSet};

use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlAnchorElement, HtmlInputElement};

use crate::bridge::{
    apply_native_update, check_native_updater, check_updates, copy_text, download_file,
    get_app_version, get_extension_id, get_platform_os, open_extensions_page, open_external_url,
    set_velaris_bg_enabled, storage_set,
};
use crate::components::settings_tab::is_newer_version;
use crate::nodes::dag_runner::RunLogEntry;
use crate::nodes::graph_state::{
    snap_to_grid, CanvasEdge, CanvasNode, GraphStore, NodeKind, NodeStatus, SavedFlowTemplate,
    WireStyle,
};
use crate::state::{is_valid_flow_project_url, AppState, Provider, FLOW_PROJECT_URL_KEY};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavedFlowsTab {
    MyFlows,
    Explore,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PipelineHistoryTab {
    Credits,
    Assets,
    Nodes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShareAccessLevel {
    Private,
    TeamView,
    CanEdit,
}

impl ShareAccessLevel {
    pub fn as_param(self) -> &'static str {
        match self {
            ShareAccessLevel::Private => "private",
            ShareAccessLevel::TeamView => "view",
            ShareAccessLevel::CanEdit => "edit",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ShareAccessLevel::Private => "Private",
            ShareAccessLevel::TeamView => "Team View",
            ShareAccessLevel::CanEdit => "Can Edit",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTabKind {
    General,
    Canvas,
    ApiModels,
    ScraperUi,
    Updates,
    Shortcuts,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunGroupSummary {
    pub run_id: String,
    pub total_nodes: usize,
    pub completed_nodes: usize,
    pub failed_nodes: usize,
    pub total_duration_ms: u64,
    pub timestamp: String,
    pub entries: Vec<RunLogEntry>,
}

#[derive(Clone, Debug, PartialEq)]
struct HistoryAssetItem {
    url: String,
    is_video: bool,
    label: String,
    meta: String,
}

pub fn flow_slug(name: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    let trimmed = slug.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "caelum-flow".to_string()
    } else {
        trimmed
    }
}

fn now_timestamp_label() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        let d = js_sys::Date::new_0();
        format!(
            "{:02}:{:02}:{:02}",
            d.get_hours(),
            d.get_minutes(),
            d.get_seconds()
        )
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        "Just now".to_string()
    }
}

fn read_text_file(file: web_sys::File, on_done: impl FnOnce(Result<String, String>) + 'static) {
    use std::cell::RefCell;
    use std::rc::Rc;
    use wasm_bindgen::closure::Closure;

    let Ok(reader) = web_sys::FileReader::new() else {
        on_done(Err("FileReader unavailable".to_string()));
        return;
    };

    let cb_cell = Rc::new(RefCell::new(Some(Box::new(on_done) as Box<dyn FnOnce(Result<String, String>)>)));
    let reader_ok = reader.clone();
    let cb_ok = cb_cell.clone();
    let onload = Closure::once(move || {
        if let Some(cb) = cb_ok.borrow_mut().take() {
            let res = reader_ok
                .result()
                .ok()
                .and_then(|v| v.as_string())
                .ok_or_else(|| "Empty JSON file".to_string());
            cb(res);
        }
    });

    let cb_err = cb_cell.clone();
    let onerror = Closure::once(move || {
        if let Some(cb) = cb_err.borrow_mut().take() {
            cb(Err("Failed to read file".to_string()));
        }
    });

    reader.set_onloadend(Some(onload.as_ref().unchecked_ref()));
    reader.set_onerror(Some(onerror.as_ref().unchecked_ref()));
    if reader.read_as_text(&file).is_err() {
        if let Some(cb) = cb_cell.borrow_mut().take() {
            cb(Err("read_as_text failed".to_string()));
        }
        return;
    }
    onload.forget();
    onerror.forget();
}

fn trigger_json_download(json_doc: &str, filename: &str) {
    let Some(win) = web_sys::window() else {
        return;
    };
    let Some(doc) = win.document() else {
        return;
    };
    let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(json_doc));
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

pub fn starter_flow_templates() -> Vec<SavedFlowTemplate> {
    // Template 1: Trends -> Magic -> Flow Image -> Stock CSV
    let t1_nodes = vec![
        CanvasNode::new("tpl1-n1", NodeKind::TrendsRadar, 48.0, 96.0),
        CanvasNode::new("tpl1-n2", NodeKind::MagicExpander, 384.0, 96.0),
        CanvasNode::new("tpl1-n3", NodeKind::ListSplitter, 744.0, 96.0),
        CanvasNode::new("tpl1-n4", NodeKind::FlowImage, 1104.0, 72.0),
        CanvasNode::new("tpl1-n5", NodeKind::StockMetadata, 1536.0, 72.0),
        CanvasNode::new("tpl1-n6", NodeKind::AutoDownload, 2088.0, 96.0),
    ];
    let t1_edges = vec![
        CanvasEdge {
            id: "tpl1-e1".to_string(),
            source_node_id: "tpl1-n1".to_string(),
            source_port_id: "out_text".to_string(),
            target_node_id: "tpl1-n2".to_string(),
            target_port_id: "in_text".to_string(),
        },
        CanvasEdge {
            id: "tpl1-e2".to_string(),
            source_node_id: "tpl1-n2".to_string(),
            source_port_id: "out_list".to_string(),
            target_node_id: "tpl1-n3".to_string(),
            target_port_id: "in_list".to_string(),
        },
        CanvasEdge {
            id: "tpl1-e3".to_string(),
            source_node_id: "tpl1-n3".to_string(),
            source_port_id: "out_text".to_string(),
            target_node_id: "tpl1-n4".to_string(),
            target_port_id: "in_text".to_string(),
        },
        CanvasEdge {
            id: "tpl1-e4".to_string(),
            source_node_id: "tpl1-n4".to_string(),
            source_port_id: "out_image".to_string(),
            target_node_id: "tpl1-n5".to_string(),
            target_port_id: "in_image".to_string(),
        },
        CanvasEdge {
            id: "tpl1-e5".to_string(),
            source_node_id: "tpl1-n5".to_string(),
            source_port_id: "out_metadata".to_string(),
            target_node_id: "tpl1-n6".to_string(),
            target_port_id: "in_any".to_string(),
        },
    ];

    // Template 2: Product Photo -> Veo 3.1 Promo Video
    let t2_nodes = vec![
        CanvasNode::new("tpl2-n1", NodeKind::ImageUpload, 48.0, 96.0),
        CanvasNode::new("tpl2-n2", NodeKind::PromptStudio, 384.0, 72.0),
        CanvasNode::new("tpl2-n3", NodeKind::FlowVideo, 1056.0, 72.0),
        CanvasNode::new("tpl2-n4", NodeKind::AutoDownload, 1512.0, 96.0),
    ];
    let t2_edges = vec![
        CanvasEdge {
            id: "tpl2-e1".to_string(),
            source_node_id: "tpl2-n1".to_string(),
            source_port_id: "out_image".to_string(),
            target_node_id: "tpl2-n2".to_string(),
            target_port_id: "in_image".to_string(),
        },
        CanvasEdge {
            id: "tpl2-e2".to_string(),
            source_node_id: "tpl2-n1".to_string(),
            source_port_id: "out_image".to_string(),
            target_node_id: "tpl2-n3".to_string(),
            target_port_id: "in_start".to_string(),
        },
        CanvasEdge {
            id: "tpl2-e3".to_string(),
            source_node_id: "tpl2-n2".to_string(),
            source_port_id: "out_text".to_string(),
            target_node_id: "tpl2-n3".to_string(),
            target_port_id: "in_text".to_string(),
        },
        CanvasEdge {
            id: "tpl2-e4".to_string(),
            source_node_id: "tpl2-n3".to_string(),
            source_port_id: "out_video".to_string(),
            target_node_id: "tpl2-n4".to_string(),
            target_port_id: "in_any".to_string(),
        },
    ];

    // Template 3: Tab Scrape -> 8-Layer Studio -> 4K Upscaler
    let t3_nodes = vec![
        CanvasNode::new("tpl3-n1", NodeKind::TabScrape, 48.0, 96.0),
        CanvasNode::new("tpl3-n2", NodeKind::PromptStudio, 384.0, 72.0),
        CanvasNode::new("tpl3-n3", NodeKind::FlowImage, 1056.0, 72.0),
        CanvasNode::new("tpl3-n4", NodeKind::ImageUpscaler, 1488.0, 72.0),
        CanvasNode::new("tpl3-n5", NodeKind::StockMetadata, 2040.0, 72.0),
    ];
    let t3_edges = vec![
        CanvasEdge {
            id: "tpl3-e1".to_string(),
            source_node_id: "tpl3-n1".to_string(),
            source_port_id: "out_image".to_string(),
            target_node_id: "tpl3-n2".to_string(),
            target_port_id: "in_image".to_string(),
        },
        CanvasEdge {
            id: "tpl3-e2".to_string(),
            source_node_id: "tpl3-n2".to_string(),
            source_port_id: "out_text".to_string(),
            target_node_id: "tpl3-n3".to_string(),
            target_port_id: "in_text".to_string(),
        },
        CanvasEdge {
            id: "tpl3-e3".to_string(),
            source_node_id: "tpl3-n3".to_string(),
            source_port_id: "out_image".to_string(),
            target_node_id: "tpl3-n4".to_string(),
            target_port_id: "in_image".to_string(),
        },
        CanvasEdge {
            id: "tpl3-e4".to_string(),
            source_node_id: "tpl3-n4".to_string(),
            source_port_id: "out_image".to_string(),
            target_node_id: "tpl3-n5".to_string(),
            target_port_id: "in_image".to_string(),
        },
    ];

    vec![
        SavedFlowTemplate {
            id: "starter-trends-magic-stock".to_string(),
            name: "Trends -> Magic -> Flow Image -> Stock CSV".to_string(),
            nodes: t1_nodes,
            edges: t1_edges,
            updated_at: "Starter Template".to_string(),
        },
        SavedFlowTemplate {
            id: "starter-product-veo-promo".to_string(),
            name: "Product Photo -> Veo 3.1 Promo Video".to_string(),
            nodes: t2_nodes,
            edges: t2_edges,
            updated_at: "Starter Template".to_string(),
        },
        SavedFlowTemplate {
            id: "starter-scrape-upscale-stock".to_string(),
            name: "Tab Scrape -> 8-Layer Studio -> 4K Upscaler".to_string(),
            nodes: t3_nodes,
            edges: t3_edges,
            updated_at: "Starter Template".to_string(),
        },
    ]
}

pub fn load_template_into_active_page(store: &GraphStore, tpl: &SavedFlowTemplate) {
    store.push_undo_snapshot();

    let mut id_map: HashMap<String, String> = HashMap::with_capacity(tpl.nodes.len());
    let mut new_nodes = Vec::with_capacity(tpl.nodes.len());
    for orig in &tpl.nodes {
        let new_id = store.next_id("node");
        id_map.insert(orig.id.clone(), new_id.clone());
        let mut cloned = orig.clone();
        cloned.id = new_id;
        cloned.status = NodeStatus::Idle;
        cloned.status_message = None;
        new_nodes.push(cloned);
    }

    let mut new_edges = Vec::with_capacity(tpl.edges.len());
    for edge in &tpl.edges {
        if let (Some(src), Some(dst)) = (
            id_map.get(&edge.source_node_id),
            id_map.get(&edge.target_node_id),
        ) {
            new_edges.push(CanvasEdge {
                id: store.next_id("edge"),
                source_node_id: src.clone(),
                source_port_id: edge.source_port_id.clone(),
                target_node_id: dst.clone(),
                target_port_id: edge.target_port_id.clone(),
            });
        }
    }

    let pid = store.active_page_id.get_untracked();
    store.pages.update(|pages| {
        if let Some(page) = pages.iter_mut().find(|p| p.id == pid) {
            page.nodes = new_nodes;
            page.edges = new_edges;
        } else if let Some(first) = pages.first_mut() {
            first.nodes = new_nodes;
            first.edges = new_edges;
        }
    });
    store.selected_node_ids.set(HashSet::new());
}

pub fn save_active_page_as_flow(
    store: &GraphStore,
    custom_name: Option<String>,
) -> SavedFlowTemplate {
    let page = store.active_page();
    let title = custom_name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if page.name.trim().is_empty() {
                "Watch Commercial Stock Pipeline".to_string()
            } else {
                page.name.clone()
            }
        });

    let clean_nodes: Vec<CanvasNode> = page
        .nodes
        .into_iter()
        .map(|mut n| {
            n.status = NodeStatus::Idle;
            n.status_message = None;
            n
        })
        .collect();

    let tpl = SavedFlowTemplate {
        id: store.next_id("flow"),
        name: title,
        nodes: clean_nodes,
        edges: page.edges,
        updated_at: now_timestamp_label(),
    };

    let ret = tpl.clone();
    store.saved_flows.update(|list| {
        list.insert(0, tpl);
    });
    ret
}

pub fn group_run_logs(entries: &[RunLogEntry]) -> Vec<RunGroupSummary> {
    let mut order: Vec<String> = Vec::new();
    let mut buckets: HashMap<String, Vec<RunLogEntry>> = HashMap::new();

    for entry in entries {
        if !buckets.contains_key(&entry.run_id) {
            order.push(entry.run_id.clone());
        }
        buckets
            .entry(entry.run_id.clone())
            .or_default()
            .push(entry.clone());
    }

    order
        .into_iter()
        .filter_map(|run_id| {
            let mut list = buckets.remove(&run_id)?;
            list.reverse();
            let total_nodes = list.len();
            let completed_nodes = list
                .iter()
                .filter(|e| e.status == NodeStatus::Success)
                .count();
            let failed_nodes = list.iter().filter(|e| e.status == NodeStatus::Error).count();
            let total_duration_ms: u64 = list.iter().map(|e| e.duration_ms).sum();
            let timestamp = list
                .last()
                .map(|e| e.timestamp.clone())
                .unwrap_or_default();
            Some(RunGroupSummary {
                run_id,
                total_nodes,
                completed_nodes,
                failed_nodes,
                total_duration_ms,
                timestamp,
                entries: list,
            })
        })
        .collect()
}

fn format_duration_ms(ms: u64) -> String {
    if ms >= 1000 {
        format!("{:.1}s", (ms as f64) / 1000.0)
    } else {
        format!("{ms}ms")
    }
}

fn summarize_flow_pipeline(nodes: &[CanvasNode]) -> String {
    if nodes.is_empty() {
        return "Empty workflow canvas".to_string();
    }
    let titles: Vec<&str> = nodes.iter().take(4).map(|n| n.kind.title()).collect();
    let mut joined = titles.join(" -> ");
    if nodes.len() > 4 {
        joined.push_str(&format!(" (+{})", nodes.len() - 4));
    }
    joined
}

#[component]
fn FlowSchematicPreview(nodes: Vec<CanvasNode>, edges: Vec<CanvasEdge>) -> impl IntoView {
    if nodes.is_empty() {
        return view! {
            <div style="height:54px;border-radius:8px;background-color:#131315;border:1px solid #27272B;display:flex;align-items:center;justify-content:center;font-family:var(--font-mono);font-size:10px;color:#71717A;">
                "Empty Graph"
            </div>
        }
        .into_any();
    }

    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for n in &nodes {
        min_x = min_x.min(n.x);
        min_y = min_y.min(n.y);
        max_x = max_x.max(n.x + n.width);
        max_y = max_y.max(n.y + 180.0);
    }
    let span_w = (max_x - min_x).max(320.0);
    let span_h = (max_y - min_y).max(200.0);
    let box_w = 264.0_f64;
    let box_h = 54.0_f64;
    let pad = 8.0_f64;

    let mut pos_map: HashMap<String, (f64, f64, f64, f64)> = HashMap::with_capacity(nodes.len());
    for n in &nodes {
        let sx = pad + ((n.x - min_x) / span_w) * (box_w - pad * 2.0);
        let sy = pad + ((n.y - min_y) / span_h) * (box_h - pad * 2.0);
        let sw = ((n.width / span_w) * (box_w - pad * 2.0)).clamp(12.0, 44.0);
        let sh = ((160.0 / span_h) * (box_h - pad * 2.0)).clamp(8.0, 20.0);
        pos_map.insert(n.id.clone(), (sx, sy, sw, sh));
    }

    let edge_paths: Vec<String> = edges
        .iter()
        .filter_map(|e| {
            let (sx, sy, sw, sh) = pos_map.get(&e.source_node_id)?;
            let (tx, ty, _, th) = pos_map.get(&e.target_node_id)?;
            let x1 = sx + sw;
            let y1 = sy + sh * 0.5;
            let x2 = *tx;
            let y2 = ty + th * 0.5;
            let mid = (x1 + x2) * 0.5;
            Some(format!(
                "M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
                x1, y1, mid, y1, mid, y2, x2, y2
            ))
        })
        .collect();

    view! {
        <div style="position:relative;width:100%;height:54px;border-radius:8px;background-color:#131315;border:1px solid #27272B;overflow:hidden;">
            <svg
                viewBox="0 0 264 54"
                preserveAspectRatio="none"
                style="position:absolute;inset:0;width:100%;height:100%;pointer-events:none;"
                aria-hidden="true"
            >
                {edge_paths
                    .into_iter()
                    .map(|d| {
                        view! {
                            <path d=d fill="none" stroke="#3B82F6" stroke-width="1.25" stroke-opacity="0.7"></path>
                        }
                    })
                    .collect_view()}
            </svg>
            {nodes
                .into_iter()
                .filter_map(|n| {
                    let (sx, sy, sw, sh) = pos_map.get(&n.id).copied()?;
                    let (bg, border) = match n.kind {
                        NodeKind::FlowImage | NodeKind::FlowVideo => ("#1E2538", "#3B82F6"),
                        NodeKind::TrendsRadar | NodeKind::StockMetadata | NodeKind::AutoDownload => {
                            ("#2A1D12", "#FF7A1A")
                        }
                        _ => ("#262629", "#3D3D42"),
                    };
                    Some(view! {
                        <div
                            style=format!(
                                "position:absolute;left:{:.1}px;top:{:.1}px;width:{:.1}px;height:{:.1}px;border-radius:3px;background-color:{};border:1px solid {};",
                                sx, sy, sw, sh, bg, border
                            )
                        ></div>
                    })
                })
                .collect_view()}
        </div>
    }
    .into_any()
}

/// Right-docked 320px Saved Flows Drawer (`#1A1A1C`, `border-left: 1px solid #2D2D31`).
#[component]
pub fn SavedFlowsDrawer(
    store: GraphStore,
    state: AppState,
    on_close: Callback<()>,
) -> impl IntoView {
    let active_tab = RwSignal::new(SavedFlowsTab::MyFlows);
    let search_query = RwSignal::new(String::new());
    let new_flow_name = RwSignal::new(String::new());

    let filtered_saved = Memo::new(move |_| {
        let q = search_query.get().trim().to_ascii_lowercase();
        store
            .saved_flows
            .get()
            .into_iter()
            .filter(|f| q.is_empty() || f.name.to_ascii_lowercase().contains(&q))
            .collect::<Vec<_>>()
    });

    let filtered_explore = Memo::new(move |_| {
        let q = search_query.get().trim().to_ascii_lowercase();
        starter_flow_templates()
            .into_iter()
            .filter(|f| q.is_empty() || f.name.to_ascii_lowercase().contains(&q))
            .collect::<Vec<_>>()
    });

    let saved_count = Memo::new(move |_| store.saved_flows.get().len());

    view! {
        <aside
            aria-label="Saved Flows Drawer"
            style="position:absolute;right:0;top:0;bottom:0;width:320px;background-color:#1A1A1C;border-left:1px solid #2D2D31;z-index:42;display:flex;flex-direction:column;overflow:hidden;"
            on:mousedown=move |ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            // Drawer Header
            <div style="padding:12px 14px;border-bottom:1px solid #27272B;display:flex;align-items:center;justify-content:space-between;gap:8px;flex-shrink:0;">
                <div style="display:flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#FF7A1A" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="m12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z"></path>
                        <path d="m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65"></path>
                        <path d="m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65"></path>
                    </svg>
                    <span style="font-size:12px;font-weight:600;color:#F4F4F5;">"Saved Flows"</span>
                </div>
                <button
                    type="button"
                    title="Close Saved Flows"
                    style="width:26px;height:26px;border-radius:7px;border:none;background-color:transparent;color:#94949E;display:flex;align-items:center;justify-content:center;cursor:pointer;"
                    on:click=move |_| on_close.run(())
                >
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M18 6 6 18"></path>
                        <path d="m6 6 12 12"></path>
                    </svg>
                </button>
            </div>

            // Save Current Flow CTA + Name Input
            <div style="padding:12px 14px;border-bottom:1px solid #27272B;display:flex;flex-direction:column;gap:8px;flex-shrink:0;">
                <input
                    type="text"
                    placeholder="Flow name (optional)..."
                    style="width:100%;height:30px;padding:0 10px;border-radius:8px;background-color:#161618;border:1px solid #2C2C32;color:#F4F4F5;font-size:11.5px;outline:none;"
                    prop:value=move || new_flow_name.get()
                    on:input=move |ev| new_flow_name.set(event_target_value(&ev))
                />
                <button
                    type="button"
                    style="width:100%;height:32px;border-radius:9px;border:none;background-color:#FF7A1A;color:#0A0809;font-size:12px;font-weight:600;display:flex;align-items:center;justify-content:center;gap:6px;cursor:pointer;"
                    on:click=move |_| {
                        let custom = new_flow_name.get_untracked();
                        let saved = save_active_page_as_flow(&store, Some(custom));
                        store.persist_to_storage();
                        new_flow_name.set(String::new());
                        active_tab.set(SavedFlowsTab::MyFlows);
                        state.notify(format!("Saved flow '{}'", saved.name), false);
                    }
                >
                    <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2z"></path>
                        <polyline points="17 21 17 13 7 13 7 21"></polyline>
                        <polyline points="7 3 7 8 15 8"></polyline>
                    </svg>
                    <span>"Save Current Flow"</span>
                </button>

                // Tabs: My flows | Explore
                <div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:4px;padding:3px;border-radius:9px;background-color:#141416;border:1px solid #2A2A2D;">
                    <button
                        type="button"
                        style=move || {
                            if active_tab.get() == SavedFlowsTab::MyFlows {
                                "height:26px;border-radius:6px;border:none;background-color:#26262C;color:#F4F4F5;font-size:11px;font-weight:600;cursor:pointer;"
                            } else {
                                "height:26px;border-radius:6px;border:none;background-color:transparent;color:#94949E;font-size:11px;font-weight:500;cursor:pointer;"
                            }
                        }
                        on:click=move |_| active_tab.set(SavedFlowsTab::MyFlows)
                    >
                        {move || format!("My flows ({})", saved_count.get())}
                    </button>
                    <button
                        type="button"
                        style=move || {
                            if active_tab.get() == SavedFlowsTab::Explore {
                                "height:26px;border-radius:6px;border:none;background-color:#26262C;color:#F4F4F5;font-size:11px;font-weight:600;cursor:pointer;"
                            } else {
                                "height:26px;border-radius:6px;border:none;background-color:transparent;color:#94949E;font-size:11px;font-weight:500;cursor:pointer;"
                            }
                        }
                        on:click=move |_| active_tab.set(SavedFlowsTab::Explore)
                    >
                        "Explore"
                    </button>
                </div>

                // Search filter
                <div style="height:30px;padding:0 10px;border-radius:8px;background-color:#242428;border:1px solid #323237;display:flex;align-items:center;gap:7px;">
                    <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="#94949E" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <circle cx="11" cy="11" r="8"></circle>
                        <path d="m21 21-4.3-4.3"></path>
                    </svg>
                    <input
                        type="text"
                        placeholder="Filter workflows..."
                        style="width:100%;border:none;background:transparent;color:#F4F4F5;font-size:11.5px;outline:none;"
                        prop:value=move || search_query.get()
                        on:input=move |ev| search_query.set(event_target_value(&ev))
                    />
                </div>
            </div>

            // Flow Cards List
            <div style="flex:1;overflow-y:auto;padding:12px 14px;display:flex;flex-direction:column;gap:10px;">
                <Show when=move || active_tab.get() == SavedFlowsTab::MyFlows>
                    {move || {
                        let flows = filtered_saved.get();
                        if flows.is_empty() {
                            return view! {
                                <div style="padding:20px 14px;border-radius:10px;background-color:#161618;border:1px solid #27272B;text-align:center;display:flex;flex-direction:column;gap:8px;align-items:center;">
                                    <span style="font-size:12px;font-weight:600;color:#F4F4F5;">"No Saved Flows Yet"</span>
                                    <span style="font-size:11px;color:#94949E;line-height:1.4;">"Save your current node graph above or load a starter pipeline from Explore."</span>
                                    <button
                                        type="button"
                                        style="margin-top:4px;height:26px;padding:0 10px;border-radius:7px;border:1px solid #343438;background-color:#262629;color:#F4F4F5;font-size:11px;font-weight:500;cursor:pointer;"
                                        on:click=move |_| active_tab.set(SavedFlowsTab::Explore)
                                    >
                                        "Browse Explore Templates"
                                    </button>
                                </div>
                            }
                            .into_any();
                        }

                        flows
                            .into_iter()
                            .map(|flow| {
                                let flow_load = flow.clone();
                                let flow_dup = flow.clone();
                                let flow_del_id = flow.id.clone();
                                let flow_del_name = flow.name.clone();
                                let node_count = flow.nodes.len();
                                let edge_count = flow.edges.len();
                                let summary = summarize_flow_pipeline(&flow.nodes);

                                view! {
                                    <article style="padding:10px;border-radius:10px;background-color:#1E1E20;border:1px solid #2E2E32;display:flex;flex-direction:column;gap:8px;">
                                        <FlowSchematicPreview nodes=flow.nodes.clone() edges=flow.edges.clone() />
                                        <div style="display:flex;align-items:flex-start;justify-content:space-between;gap:6px;">
                                            <div style="min-width:0;">
                                                <div style="font-size:12px;font-weight:600;color:#F4F4F5;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                                                    {flow.name}
                                                </div>
                                                <div style="font-size:10.5px;color:#A1A1AA;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;margin-top:2px;">
                                                    {summary}
                                                </div>
                                            </div>
                                        </div>
                                        <div style="display:flex;align-items:center;justify-content:space-between;font-family:var(--font-mono);font-size:10px;color:#94949E;">
                                            <span>{format!("{} nodes · {} wires", node_count, edge_count)}</span>
                                            <span>{flow.updated_at}</span>
                                        </div>
                                        <div style="display:flex;align-items:center;gap:6px;padding-top:4px;border-top:1px solid #27272B;">
                                            <button
                                                type="button"
                                                style="flex:1;height:26px;border-radius:7px;border:none;background-color:#FF7A1A;color:#0A0809;font-size:11px;font-weight:600;cursor:pointer;"
                                                on:click=move |_| {
                                                    load_template_into_active_page(&store, &flow_load);
                                                    store.persist_to_storage();
                                                    state.notify(format!("Loaded '{}'", flow_load.name), false);
                                                }
                                            >
                                                "Load"
                                            </button>
                                            <button
                                                type="button"
                                                style="height:26px;padding:0 9px;border-radius:7px;border:1px solid #343438;background-color:#262629;color:#E4E4E7;font-size:11px;font-weight:500;cursor:pointer;"
                                                on:click=move |_| {
                                                    let mut copy = flow_dup.clone();
                                                    copy.id = store.next_id("flow");
                                                    copy.name = format!("{} (Copy)", copy.name);
                                                    copy.updated_at = now_timestamp_label();
                                                    store.saved_flows.update(|list| list.insert(0, copy));
                                                    store.persist_to_storage();
                                                    state.notify("Flow duplicated", false);
                                                }
                                            >
                                                "Duplicate"
                                            </button>
                                            <button
                                                type="button"
                                                style="height:26px;padding:0 9px;border-radius:7px;border:1px solid #4A232B;background-color:#2D1A1E;color:#FB7185;font-size:11px;font-weight:500;cursor:pointer;"
                                                on:click=move |_| {
                                                    store.saved_flows.update(|list| list.retain(|f| f.id != flow_del_id));
                                                    store.persist_to_storage();
                                                    state.notify(format!("Deleted '{}'", flow_del_name), false);
                                                }
                                            >
                                                "Delete"
                                            </button>
                                        </div>
                                    </article>
                                }
                            })
                            .collect_view()
                            .into_any()
                    }}
                </Show>

                <Show when=move || active_tab.get() == SavedFlowsTab::Explore>
                    {move || {
                        let templates = filtered_explore.get();
                        templates
                            .into_iter()
                            .map(|tpl| {
                                let tpl_load = tpl.clone();
                                let tpl_save = tpl.clone();
                                let node_count = tpl.nodes.len();
                                let edge_count = tpl.edges.len();
                                let summary = summarize_flow_pipeline(&tpl.nodes);

                                view! {
                                    <article style="padding:10px;border-radius:10px;background-color:#1E1E20;border:1px solid #2E2E32;display:flex;flex-direction:column;gap:8px;">
                                        <FlowSchematicPreview nodes=tpl.nodes.clone() edges=tpl.edges.clone() />
                                        <div>
                                            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;">
                                                <span style="font-size:12px;font-weight:600;color:#F4F4F5;line-height:1.3;">
                                                    {tpl.name}
                                                </span>
                                                <span style="padding:2px 6px;border-radius:5px;background-color:#1E2538;font-family:var(--font-mono);font-size:9.5px;color:#60A5FA;flex-shrink:0;">
                                                    "Starter"
                                                </span>
                                            </div>
                                            <div style="font-size:10.5px;color:#A1A1AA;margin-top:3px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                                                {summary}
                                            </div>
                                        </div>
                                        <div style="font-family:var(--font-mono);font-size:10px;color:#94949E;">
                                            {format!("{} nodes · {} wires", node_count, edge_count)}
                                        </div>
                                        <div style="display:flex;align-items:center;gap:6px;padding-top:4px;border-top:1px solid #27272B;">
                                            <button
                                                type="button"
                                                style="flex:1;height:26px;border-radius:7px;border:none;background-color:#FF7A1A;color:#0A0809;font-size:11px;font-weight:600;cursor:pointer;"
                                                on:click=move |_| {
                                                    load_template_into_active_page(&store, &tpl_load);
                                                    store.persist_to_storage();
                                                    state.notify(format!("Loaded starter '{}'", tpl_load.name), false);
                                                }
                                            >
                                                "Load"
                                            </button>
                                            <button
                                                type="button"
                                                style="height:26px;padding:0 10px;border-radius:7px;border:1px solid #343438;background-color:#262629;color:#E4E4E7;font-size:11px;font-weight:500;cursor:pointer;"
                                                on:click=move |_| {
                                                    let mut copy = tpl_save.clone();
                                                    copy.id = store.next_id("flow");
                                                    copy.updated_at = now_timestamp_label();
                                                    store.saved_flows.update(|list| list.insert(0, copy));
                                                    store.persist_to_storage();
                                                    active_tab.set(SavedFlowsTab::MyFlows);
                                                    state.notify("Saved template to My flows", false);
                                                }
                                            >
                                                "Duplicate"
                                            </button>
                                        </div>
                                    </article>
                                }
                            })
                            .collect_view()
                    }}
                </Show>
            </div>
        </aside>
    }
}

/// Right-docked 340px Pipeline History Drawer (`#1A1A1C`, `border-left: 1px solid #2D2D31`).
#[component]
pub fn PipelineHistoryDrawer(
    store: GraphStore,
    state: AppState,
    run_logs: RwSignal<Vec<RunLogEntry>>,
    on_rerun_pipeline: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let active_tab = RwSignal::new(PipelineHistoryTab::Nodes);
    let expanded_runs = RwSignal::new(HashSet::<String>::new());

    let run_groups = Memo::new(move |_| {
        let entries = run_logs.get();
        group_run_logs(&entries)
    });

    let collected_assets = Memo::new(move |_| {
        let mut seen: HashSet<String> = HashSet::new();
        let mut items: Vec<HistoryAssetItem> = Vec::new();

        // 1. Collect from active & persisted graph node outputs
        for page in store.pages.get() {
            for node in page.nodes {
                if let Some(outputs) = node.outputs {
                    if let Some(img) = outputs.get("out_image") {
                        if let Some(s) = img.as_str() {
                            let clean = s.trim().to_string();
                            if !clean.is_empty() && seen.insert(clean.clone()) {
                                items.push(HistoryAssetItem {
                                    url: clean,
                                    is_video: false,
                                    label: node.title.clone(),
                                    meta: page.name.clone(),
                                });
                            }
                        } else if let Some(arr) = img.as_array() {
                            for v in arr {
                                if let Some(s) = v.as_str() {
                                    let clean = s.trim().to_string();
                                    if !clean.is_empty() && seen.insert(clean.clone()) {
                                        items.push(HistoryAssetItem {
                                            url: clean,
                                            is_video: false,
                                            label: node.title.clone(),
                                            meta: page.name.clone(),
                                        });
                                    }
                                }
                            }
                        }
                    }
                    if let Some(vid) = outputs.get("out_video").and_then(|v| v.as_str()) {
                        let clean = vid.trim().to_string();
                        if !clean.is_empty() && seen.insert(clean.clone()) {
                            items.push(HistoryAssetItem {
                                url: clean,
                                is_video: true,
                                label: node.title.clone(),
                                meta: "Veo 3.1 MP4".to_string(),
                            });
                        }
                    }
                }
            }
        }

        // 2. Collect from Studio / Flow batches
        for batch in state.flow_batches.get() {
            for img in batch.images {
                let clean = img.trim().to_string();
                if !clean.is_empty() && seen.insert(clean.clone()) {
                    let is_vid = clean.contains("video/") || clean.ends_with(".mp4");
                    let label = if batch.prompt.trim().is_empty() {
                        batch.model.clone()
                    } else {
                        batch.prompt.chars().take(36).collect()
                    };
                    items.push(HistoryAssetItem {
                        url: clean,
                        is_video: is_vid,
                        label,
                        meta: format!("{} · {}", batch.model, batch.aspect),
                    });
                }
            }
        }

        items
    });

    let is_pipeline_running = Memo::new(move |_| {
        store
            .pages
            .get()
            .into_iter()
            .any(|p| p.nodes.iter().any(|n| n.status == NodeStatus::Running))
    });

    view! {
        <aside
            aria-label="Pipeline History Drawer"
            style="position:absolute;right:0;top:0;bottom:0;width:340px;background-color:#1A1A1C;border-left:1px solid #2D2D31;z-index:42;display:flex;flex-direction:column;overflow:hidden;"
            on:mousedown=move |ev: web_sys::MouseEvent| ev.stop_propagation()
        >
            // Header
            <div style="padding:12px 14px;border-bottom:1px solid #27272B;display:flex;align-items:center;justify-content:space-between;gap:8px;flex-shrink:0;">
                <div style="display:flex;align-items:center;gap:8px;">
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#FF7A1A" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"></path>
                        <path d="M3 3v5h5"></path>
                        <path d="M12 7v5l4 2"></path>
                    </svg>
                    <span style="font-size:12px;font-weight:600;color:#F4F4F5;">"Pipeline History"</span>
                </div>
                <button
                    type="button"
                    title="Close Pipeline History"
                    style="width:26px;height:26px;border-radius:7px;border:none;background-color:transparent;color:#94949E;display:flex;align-items:center;justify-content:center;cursor:pointer;"
                    on:click=move |_| on_close.run(())
                >
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M18 6 6 18"></path>
                        <path d="m6 6 12 12"></path>
                    </svg>
                </button>
            </div>

            // Tabs: Credits | Assets | Nodes
            <div style="padding:10px 14px;border-bottom:1px solid #27272B;flex-shrink:0;">
                <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:4px;padding:3px;border-radius:9px;background-color:#141416;border:1px solid #2A2A2D;">
                    {[
                        (PipelineHistoryTab::Credits, "Credits"),
                        (PipelineHistoryTab::Assets, "Assets"),
                        (PipelineHistoryTab::Nodes, "Nodes"),
                    ]
                    .into_iter()
                    .map(|(tab, label)| {
                        view! {
                            <button
                                type="button"
                                style=move || {
                                    if active_tab.get() == tab {
                                        "height:26px;border-radius:6px;border:none;background-color:#26262C;color:#F4F4F5;font-size:11px;font-weight:600;cursor:pointer;"
                                    } else {
                                        "height:26px;border-radius:6px;border:none;background-color:transparent;color:#94949E;font-size:11px;font-weight:500;cursor:pointer;"
                                    }
                                }
                                on:click=move |_| active_tab.set(tab)
                            >
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
                </div>
            </div>

            // Tab Content
            <div style="flex:1;overflow-y:auto;padding:12px 14px;display:flex;flex-direction:column;gap:10px;">
                // TAB 1: CREDITS & QUOTA
                <Show when=move || active_tab.get() == PipelineHistoryTab::Credits>
                    {move || {
                        let flow_url = state.flow_project_url.get();
                        let linked = is_valid_flow_project_url(&flow_url);
                        let batches = state.flow_batches.get().len();
                        let asset_count = collected_assets.get().len();
                        let run_count = run_groups.get().len();
                        let settings = store.settings.get();
                        let quota_pct = ((batches as f64 / 40.0) * 100.0).clamp(6.0, 100.0);

                        view! {
                            <div style="display:flex;flex-direction:column;gap:10px;">
                                <div style="padding:12px;border-radius:10px;background-color:#1E1E20;border:1px solid #2E2E32;display:flex;flex-direction:column;gap:8px;">
                                    <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                                        <span style="font-size:12px;font-weight:600;color:#F4F4F5;">"Google Flow Worker"</span>
                                        <span
                                            style=if linked {
                                                "padding:2px 8px;border-radius:6px;background-color:#152B23;font-family:var(--font-mono);font-size:10px;color:#34D399;"
                                            } else {
                                                "padding:2px 8px;border-radius:6px;background-color:#2D1A1E;font-family:var(--font-mono);font-size:10px;color:#FB7185;"
                                            }
                                        >
                                            {if linked { "Connected" } else { "Unlinked" }}
                                        </span>
                                    </div>
                                    <div style="font-size:11px;color:#A1A1AA;line-height:1.4;">
                                        {if linked {
                                            "bg_flow.js background worker active for Nano Banana 2 & Veo 3.1."
                                        } else {
                                            "Link a https://flow.google.com/project/... URL in Flow tab to enable rendering."
                                        }}
                                    </div>
                                    <div style="padding:6px 8px;border-radius:7px;background-color:#161618;border:1px solid #27272B;font-family:var(--font-mono);font-size:10px;color:#94949E;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                                        {if flow_url.trim().is_empty() {
                                            "No project URL configured".to_string()
                                        } else {
                                            flow_url
                                        }}
                                    </div>
                                </div>

                                <div style="padding:12px;border-radius:10px;background-color:#1E1E20;border:1px solid #2E2E32;display:flex;flex-direction:column;gap:8px;">
                                    <div style="display:flex;align-items:center;justify-content:space-between;">
                                        <span style="font-size:12px;font-weight:600;color:#F4F4F5;">"Daily Batch Quota"</span>
                                        <span style="font-family:var(--font-mono);font-size:11px;color:#FF7A1A;">
                                            {format!("{batches} / 40 batches")}
                                        </span>
                                    </div>
                                    <div style="width:100%;height:6px;border-radius:9999px;background-color:#141416;overflow:hidden;border:1px solid #27272B;">
                                        <div style=format!("height:100%;width:{quota_pct:.0}%;background-color:#FF7A1A;border-radius:9999px;")></div>
                                    </div>
                                    <div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px;padding-top:4px;">
                                        <div style="padding:8px;border-radius:8px;background-color:#161618;border:1px solid #27272B;">
                                            <div style="font-size:10px;color:#94949E;">"Pipeline Runs"</div>
                                            <div style="font-family:var(--font-mono);font-size:14px;font-weight:600;color:#F4F4F5;margin-top:2px;">{run_count}</div>
                                        </div>
                                        <div style="padding:8px;border-radius:8px;background-color:#161618;border:1px solid #27272B;">
                                            <div style="font-size:10px;color:#94949E;">"Generated Assets"</div>
                                            <div style="font-family:var(--font-mono);font-size:14px;font-weight:600;color:#F4F4F5;margin-top:2px;">{asset_count}</div>
                                        </div>
                                    </div>
                                </div>

                                <div style="padding:12px;border-radius:10px;background-color:#1E1E20;border:1px solid #2E2E32;display:flex;flex-direction:column;gap:6px;font-size:11px;">
                                    <div style="display:flex;align-items:center;justify-content:space-between;">
                                        <span style="color:#94949E;">"Prompt LLM"</span>
                                        <span style="font-family:var(--font-mono);color:#F4F4F5;">{state.provider.get().label()}</span>
                                    </div>
                                    <div style="display:flex;align-items:center;justify-content:space-between;">
                                        <span style="color:#94949E;">"Image Model"</span>
                                        <span style="font-family:var(--font-mono);color:#60A5FA;">{settings.default_image_model}</span>
                                    </div>
                                    <div style="display:flex;align-items:center;justify-content:space-between;">
                                        <span style="color:#94949E;">"Video Model"</span>
                                        <span style="font-family:var(--font-mono);color:#34D399;">{settings.default_video_model}</span>
                                    </div>
                                </div>
                            </div>
                        }
                    }}
                </Show>

                // TAB 2: ASSETS GRID
                <Show when=move || active_tab.get() == PipelineHistoryTab::Assets>
                    {move || {
                        let assets = collected_assets.get();
                        if assets.is_empty() {
                            return view! {
                                <div style="padding:20px 14px;border-radius:10px;background-color:#161618;border:1px solid #27272B;text-align:center;display:flex;flex-direction:column;gap:6px;">
                                    <span style="font-size:12px;font-weight:600;color:#F4F4F5;">"No Generated Assets Yet"</span>
                                    <span style="font-size:11px;color:#94949E;line-height:1.4;">"Run a Flow Image or Flow Video node to populate generated outputs here."</span>
                                </div>
                            }
                            .into_any();
                        }

                        view! {
                            <div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px;">
                                {assets
                                    .into_iter()
                                    .enumerate()
                                    .map(|(idx, asset)| {
                                        let url_insert = asset.url.clone();
                                        let url_dl = asset.url.clone();
                                        let is_vid = asset.is_video;

                                        view! {
                                            <div style="border-radius:10px;background-color:#1E1E20;border:1px solid #2E2E32;overflow:hidden;display:flex;flex-direction:column;">
                                                <div style="position:relative;height:96px;background-color:#141416;border-bottom:1px solid #27272B;display:flex;align-items:center;justify-content:center;overflow:hidden;">
                                                    {if is_vid {
                                                        view! {
                                                            <div style="display:flex;flex-direction:column;align-items:center;gap:4px;color:#34D399;">
                                                                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                                    <path d="m16 13 5.223 3.482a.5.5 0 0 0 .777-.416V7.87a.5.5 0 0 0-.752-.432L16 10.5"></path>
                                                                    <rect x="2" y="6" width="14" height="12" rx="2"></rect>
                                                                </svg>
                                                                <span style="font-family:var(--font-mono);font-size:9.5px;">"MP4 Video"</span>
                                                            </div>
                                                        }.into_any()
                                                    } else {
                                                        view! {
                                                            <img src=asset.url.clone() alt="Generated asset" style="width:100%;height:100%;object-fit:cover;display:block;" />
                                                        }.into_any()
                                                    }}
                                                </div>
                                                <div style="padding:7px;display:flex;flex-direction:column;gap:5px;">
                                                    <div style="font-size:10.5px;font-weight:500;color:#F4F4F5;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                                                        {asset.label}
                                                    </div>
                                                    <div style="font-family:var(--font-mono);font-size:9.5px;color:#94949E;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                                                        {asset.meta}
                                                    </div>
                                                    <div style="display:flex;align-items:center;gap:4px;padding-top:2px;">
                                                        <button
                                                            type="button"
                                                            style="flex:1;height:24px;border-radius:6px;border:1px solid #343438;background-color:#262629;color:#F4F4F5;font-size:10px;font-weight:500;cursor:pointer;"
                                                            on:click=move |_| {
                                                                let vp = store.active_viewport();
                                                                let z = vp.zoom.clamp(0.25, 2.0);
                                                                let wx = snap_to_grid((-vp.x + 360.0) / z);
                                                                let wy = snap_to_grid((-vp.y + 220.0) / z);
                                                                if is_vid {
                                                                    let node = store.add_node(NodeKind::FlowVideo, wx, wy);
                                                                    store.set_node_status(
                                                                        &node.id,
                                                                        NodeStatus::Success,
                                                                        Some("Inserted from History".to_string()),
                                                                        Some(serde_json::json!({ "out_video": url_insert.clone() })),
                                                                    );
                                                                } else {
                                                                    let node = store.add_node(NodeKind::ImageUpload, wx, wy);
                                                                    store.update_node_data(
                                                                        &node.id,
                                                                        serde_json::json!({
                                                                            "imageUrl": url_insert.clone(),
                                                                            "fileName": format!("history_asset_{}.png", idx + 1),
                                                                        }),
                                                                    );
                                                                    store.set_node_status(
                                                                        &node.id,
                                                                        NodeStatus::Success,
                                                                        Some("1 image ready".to_string()),
                                                                        Some(serde_json::json!({ "out_image": url_insert.clone() })),
                                                                    );
                                                                }
                                                                store.persist_to_storage();
                                                                state.notify("Inserted asset to canvas", false);
                                                            }
                                                        >
                                                            "Insert to Canvas"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            title="Download Asset"
                                                            style="width:24px;height:24px;border-radius:6px;border:1px solid #343438;background-color:#262629;color:#A1A1AA;display:flex;align-items:center;justify-content:center;cursor:pointer;flex-shrink:0;"
                                                            on:click=move |_| {
                                                                let u = url_dl.clone();
                                                                let folder = store.settings.get_untracked().export_folder;
                                                                let ext = if is_vid { "mp4" } else { "png" };
                                                                let fname = format!("{}/caelum_asset_{}.{ext}", folder.trim_matches('/'), idx + 1);
                                                                spawn_local(async move {
                                                                    match download_file(&u, &fname).await {
                                                                        Ok(_) => state.notify("Download started", false),
                                                                        Err(e) => state.notify(e, true),
                                                                    }
                                                                });
                                                            }
                                                        >
                                                            <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                                <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
                                                                <polyline points="7 10 12 15 17 10"></polyline>
                                                                <line x1="12" x2="12" y1="15" y2="3"></line>
                                                            </svg>
                                                        </button>
                                                    </div>
                                                </div>
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        }
                        .into_any()
                    }}
                </Show>

                // TAB 3: NODES RUN LOGS
                <Show when=move || active_tab.get() == PipelineHistoryTab::Nodes>
                    <div style="display:flex;align-items:center;gap:6px;">
                        <button
                            type="button"
                            disabled=move || is_pipeline_running.get()
                            style="flex:1;height:30px;border-radius:8px;border:none;background-color:#FF7A1A;color:#0A0809;font-size:11.5px;font-weight:600;display:flex;align-items:center;justify-content:center;gap:6px;cursor:pointer;"
                            on:click=move |_| on_rerun_pipeline.run(())
                        >
                            <svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <polygon points="6 3 20 12 6 21 6 3"></polygon>
                            </svg>
                            <span>{move || if is_pipeline_running.get() { "Running Pipeline..." } else { "Re-run Pipeline" }}</span>
                        </button>
                        <Show when=move || !run_logs.get().is_empty()>
                            <button
                                type="button"
                                style="height:30px;padding:0 10px;border-radius:8px;border:1px solid #343438;background-color:#262629;color:#A1A1AA;font-size:11px;cursor:pointer;"
                                on:click=move |_| run_logs.set(Vec::new())
                            >
                                "Clear"
                            </button>
                        </Show>
                    </div>

                    {move || {
                        let groups = run_groups.get();
                        if groups.is_empty() {
                            return view! {
                                <div style="padding:20px 14px;border-radius:10px;background-color:#161618;border:1px solid #27272B;text-align:center;display:flex;flex-direction:column;gap:6px;">
                                    <span style="font-size:12px;font-weight:600;color:#F4F4F5;">"No Pipeline Runs Recorded"</span>
                                    <span style="font-size:11px;color:#94949E;line-height:1.4;">"Click Run in the top bar or Re-run Pipeline above to inspect per-node timing."</span>
                                </div>
                            }
                            .into_any();
                        }

                        let total_runs = groups.len();
                        groups
                            .into_iter()
                            .enumerate()
                            .map(|(idx, group)| {
                                let run_num = total_runs - idx;
                                let gid = group.run_id.clone();
                                let gid_toggle = group.run_id.clone();
                                let gid_show = group.run_id.clone();
                                let header_label = format!(
                                    "Run #{run_num:03} · {}/{} Completed · {}",
                                    group.completed_nodes,
                                    group.total_nodes,
                                    format_duration_ms(group.total_duration_ms)
                                );
                                let has_err = group.failed_nodes > 0;
                                let entries = group.entries;

                                view! {
                                    <div style="border-radius:10px;background-color:#1E1E20;border:1px solid #2E2E32;overflow:hidden;">
                                        <button
                                            type="button"
                                            style="width:100%;padding:10px 12px;border:none;background-color:transparent;display:flex;align-items:center;justify-content:space-between;gap:8px;cursor:pointer;text-align:left;"
                                            on:click=move |_| {
                                                expanded_runs.update(|set| {
                                                    if set.contains(&gid_toggle) {
                                                        set.remove(&gid_toggle);
                                                    } else {
                                                        set.insert(gid_toggle.clone());
                                                    }
                                                });
                                            }
                                        >
                                            <div style="min-width:0;display:flex;flex-direction:column;gap:2px;">
                                                <span style="font-size:11.5px;font-weight:600;color:#F4F4F5;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                                                    {header_label}
                                                </span>
                                                <span style="font-family:var(--font-mono);font-size:10px;color:#94949E;">
                                                    {group.timestamp}
                                                </span>
                                            </div>
                                            <span
                                                style=if has_err {
                                                    "padding:2px 7px;border-radius:5px;background-color:#2D1A1E;font-family:var(--font-mono);font-size:9.5px;color:#FB7185;flex-shrink:0;"
                                                } else {
                                                    "padding:2px 7px;border-radius:5px;background-color:#152B23;font-family:var(--font-mono);font-size:9.5px;color:#34D399;flex-shrink:0;"
                                                }
                                            >
                                                {if has_err { "Error" } else { "Done" }}
                                            </span>
                                        </button>

                                        <Show when=move || expanded_runs.get().contains(&gid_show) || idx == 0>
                                            <div style="padding:0 10px 10px 10px;border-top:1px solid #27272B;display:flex;flex-direction:column;gap:6px;padding-top:8px;">
                                                {entries
                                                    .iter()
                                                    .map(|entry| {
                                                        let (pill_bg, pill_fg, pill_lbl) = match entry.status {
                                                            NodeStatus::Success => ("#152B23", "#34D399", "OK"),
                                                            NodeStatus::Error => ("#2D1A1E", "#FB7185", "ERR"),
                                                            NodeStatus::Running => ("#2A1D12", "#FF7A1A", "RUN"),
                                                            NodeStatus::Idle => ("#262629", "#94949E", "IDLE"),
                                                        };
                                                        let _ = &gid;
                                                        view! {
                                                            <div style="padding:7px 8px;border-radius:7px;background-color:#161618;border:1px solid #27272B;display:flex;flex-direction:column;gap:3px;">
                                                                <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;">
                                                                    <span style="font-size:11px;font-weight:500;color:#F4F4F5;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                                                                        {entry.node_title.clone()}
                                                                    </span>
                                                                    <div style="display:flex;align-items:center;gap:5px;flex-shrink:0;">
                                                                        <span style="font-family:var(--font-mono);font-size:10px;color:#94949E;">
                                                                            {format_duration_ms(entry.duration_ms)}
                                                                        </span>
                                                                        <span style=format!("padding:1px 5px;border-radius:4px;background-color:{pill_bg};color:{pill_fg};font-family:var(--font-mono);font-size:9px;font-weight:600;")>
                                                                            {pill_lbl}
                                                                        </span>
                                                                    </div>
                                                                </div>
                                                                <div style="font-size:10.5px;color:#A1A1AA;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                                                                    {entry.summary.clone()}
                                                                </div>
                                                            </div>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </Show>
                                    </div>
                                }
                            })
                            .collect_view()
                            .into_any()
                    }}
                </Show>
            </div>
        </aside>
    }
}

/// Centered 460px Share & Export Modal (`#1A1A1C`, `border: 1px solid #2D2D31`, ZERO `backdrop-blur`).
#[component]
pub fn ShareExportModal(
    store: GraphStore,
    state: AppState,
    on_close: Callback<()>,
) -> impl IntoView {
    let access_level = RwSignal::new(ShareAccessLevel::Private);
    let show_import_paste = RwSignal::new(false);
    let import_json_text = RwSignal::new(String::new());
    let import_error = RwSignal::new(Option::<String>::None);
    let file_input_ref = NodeRef::<leptos::html::Input>::new();

    let page_summary = Memo::new(move |_| {
        let pid = store.active_page_id.get();
        let page = store
            .pages
            .get()
            .into_iter()
            .find(|p| p.id == pid)
            .unwrap_or_default();
        (page.name, page.nodes.len(), page.edges.len())
    });

    let share_link = Memo::new(move |_| {
        let (name, _, _) = page_summary.get();
        let slug = flow_slug(&name);
        format!("caelum://flow/{slug}?access={}", access_level.get().as_param())
    });

    let on_import_file_change = move |ev: web_sys::Event| {
        let Some(input) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) else {
            return;
        };
        let Some(files) = input.files() else {
            return;
        };
        let Some(file) = files.item(0) else {
            return;
        };
        input.set_value("");
        read_text_file(file, move |res| match res {
            Ok(raw) => match store.import_page_json(&raw) {
                Ok(imported) => {
                    store.persist_to_storage();
                    import_error.set(None);
                    state.notify(format!("Imported '{}'", imported.name), false);
                    on_close.run(());
                }
                Err(err) => {
                    import_error.set(Some(err.clone()));
                    state.notify(err, true);
                }
            },
            Err(err) => {
                import_error.set(Some(err.clone()));
                state.notify(err, true);
            }
        });
    };

    view! {
        <div
            role="dialog"
            aria-modal="true"
            aria-label="Share and Export Flow"
            style="position:fixed;inset:0;background-color:rgba(10,8,9,0.78);z-index:60;display:flex;align-items:center;justify-content:center;padding:16px;"
            on:mousedown=move |_| on_close.run(())
        >
            <section
                style="width:100%;max-width:460px;background-color:#1A1A1C;border:1px solid #2D2D31;border-radius:14px;padding:18px;display:flex;flex-direction:column;gap:14px;"
                on:mousedown=move |ev: web_sys::MouseEvent| ev.stop_propagation()
            >
                // Modal Header
                <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                    <div style="display:flex;align-items:center;gap:8px;">
                        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="#FF7A1A" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <circle cx="18" cy="5" r="3"></circle>
                            <circle cx="6" cy="12" r="3"></circle>
                            <circle cx="18" cy="19" r="3"></circle>
                            <line x1="8.59" x2="15.42" y1="13.51" y2="17.49"></line>
                            <line x1="15.41" x2="8.59" y1="6.51" y2="10.49"></line>
                        </svg>
                        <h2 style="font-size:14px;font-weight:600;color:#F4F4F5;margin:0;">"Share & Export Flow"</h2>
                    </div>
                    <button
                        type="button"
                        title="Close Share Modal"
                        style="width:28px;height:28px;border-radius:7px;border:none;background-color:transparent;color:#94949E;display:flex;align-items:center;justify-content:center;cursor:pointer;"
                        on:click=move |_| on_close.run(())
                    >
                        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M18 6 6 18"></path>
                            <path d="m6 6 12 12"></path>
                        </svg>
                    </button>
                </div>

                <p style="font-size:12px;color:#A1A1AA;line-height:1.45;margin:0;">
                    "Share a deep-link or export/import the full node graph JSON snapshot across Caelum workspace instances."
                </p>

                // Access Level Selector: Private | Team View | Can Edit
                <div style="display:flex;flex-direction:column;gap:6px;">
                    <span style="font-size:11px;font-weight:500;color:#D4D4D8;">"Access Level"</span>
                    <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:4px;padding:3px;border-radius:9px;background-color:#141416;border:1px solid #2A2A2D;">
                        {[
                            ShareAccessLevel::Private,
                            ShareAccessLevel::TeamView,
                            ShareAccessLevel::CanEdit,
                        ]
                        .into_iter()
                        .map(|lvl| {
                            view! {
                                <button
                                    type="button"
                                    style=move || {
                                        if access_level.get() == lvl {
                                            "height:28px;border-radius:6px;border:none;background-color:#26262C;color:#F4F4F5;font-size:11.5px;font-weight:600;cursor:pointer;"
                                        } else {
                                            "height:28px;border-radius:6px;border:none;background-color:transparent;color:#94949E;font-size:11.5px;font-weight:500;cursor:pointer;"
                                        }
                                    }
                                    on:click=move |_| access_level.set(lvl)
                                >
                                    {lvl.label()}
                                </button>
                            }
                        })
                        .collect_view()}
                    </div>
                </div>

                // Shareable Link Box
                <div style="padding:8px 10px;border-radius:10px;background-color:#161618;border:1px solid #2C2C32;display:flex;align-items:center;justify-content:space-between;gap:8px;">
                    <span style="font-family:var(--font-mono);font-size:11.5px;color:#E4E4E7;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                        {move || share_link.get()}
                    </span>
                    <button
                        type="button"
                        style="height:28px;padding:0 11px;border-radius:7px;border:none;background-color:#FF7A1A;color:#0A0809;font-size:11px;font-weight:600;flex-shrink:0;cursor:pointer;"
                        on:click=move |_| {
                            let link = share_link.get_untracked();
                            spawn_local(async move {
                                match copy_text(&link).await {
                                    Ok(_) => state.notify("Shareable flow link copied", false),
                                    Err(e) => state.notify(e, true),
                                }
                            });
                        }
                    >
                        "Copy Link"
                    </button>
                </div>

                // Snapshot Info + JSON Export / Copy / Import Row
                <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;padding-top:4px;border-top:1px solid #27272B;">
                    <span style="font-family:var(--font-mono);font-size:11px;color:#94949E;">
                        {move || {
                            let (name, n_count, e_count) = page_summary.get();
                            format!("{name} · {n_count} nodes · {e_count} wires")
                        }}
                    </span>
                </div>

                <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
                    <button
                        type="button"
                        style="height:32px;padding:0 12px;border-radius:8px;border:1px solid #343438;background-color:#262629;color:#F4F4F5;font-size:11.5px;font-weight:500;cursor:pointer;"
                        on:click=move |_| match store.export_active_page_json() {
                            Ok(json_str) => {
                                spawn_local(async move {
                                    match copy_text(&json_str).await {
                                        Ok(_) => state.notify("Flow JSON snapshot copied", false),
                                        Err(e) => state.notify(e, true),
                                    }
                                });
                            }
                            Err(e) => state.notify(e, true),
                        }
                    >
                        "Copy JSON"
                    </button>

                    <button
                        type="button"
                        style="height:32px;padding:0 12px;border-radius:8px;border:1px solid #343438;background-color:#262629;color:#F4F4F5;font-size:11.5px;font-weight:500;cursor:pointer;"
                        on:click=move |_| match store.export_active_page_json() {
                            Ok(json_str) => {
                                let (name, _, _) = page_summary.get_untracked();
                                let filename = format!("{}.json", flow_slug(&name));
                                trigger_json_download(&json_str, &filename);
                                state.notify(format!("Exported {filename}"), false);
                            }
                            Err(e) => state.notify(e, true),
                        }
                    >
                        "Export Flow .json"
                    </button>

                    <button
                        type="button"
                        style="height:32px;padding:0 12px;border-radius:8px;border:1px solid #3B82F6;background-color:#1E2538;color:#F4F4F5;font-size:11.5px;font-weight:500;cursor:pointer;"
                        on:click=move |_| {
                            if let Some(el) = file_input_ref.get_untracked() {
                                el.click();
                            }
                        }
                    >
                        "Import Flow .json"
                    </button>

                    <button
                        type="button"
                        style="height:32px;padding:0 10px;border-radius:8px;border:1px solid #2C2C32;background-color:#161618;color:#A1A1AA;font-size:11px;cursor:pointer;"
                        on:click=move |_| show_import_paste.update(|v| *v = !*v)
                    >
                        "Paste JSON"
                    </button>

                    <input
                        node_ref=file_input_ref
                        type="file"
                        accept=".json,application/json"
                        style="display:none;"
                        on:change=on_import_file_change
                    />
                </div>

                <Show when=move || show_import_paste.get()>
                    <div style="display:flex;flex-direction:column;gap:8px;padding-top:4px;">
                        <textarea
                            rows="4"
                            placeholder="Paste exported Caelum flow JSON here..."
                            style="width:100%;padding:8px 10px;border-radius:8px;background-color:#161618;border:1px solid #2C2C32;color:#F4F4F5;font-family:var(--font-mono);font-size:11px;outline:none;resize:vertical;"
                            prop:value=move || import_json_text.get()
                            on:input=move |ev| import_json_text.set(event_target_value(&ev))
                        ></textarea>
                        <div style="display:flex;align-items:center;justify-content:flex-end;gap:8px;">
                            <button
                                type="button"
                                style="height:28px;padding:0 12px;border-radius:7px;border:none;background-color:#FF7A1A;color:#0A0809;font-size:11px;font-weight:600;cursor:pointer;"
                                on:click=move |_| {
                                    let raw = import_json_text.get_untracked();
                                    match store.import_page_json(&raw) {
                                        Ok(imported) => {
                                            store.persist_to_storage();
                                            import_error.set(None);
                                            state.notify(format!("Imported '{}'", imported.name), false);
                                            on_close.run(());
                                        }
                                        Err(err) => {
                                            import_error.set(Some(err.clone()));
                                            state.notify(err, true);
                                        }
                                    }
                                }
                            >
                                "Load JSON Snapshot"
                            </button>
                        </div>
                    </div>
                </Show>

                {move || {
                    import_error.get().map(|err| {
                        view! {
                            <div style="padding:8px 10px;border-radius:8px;background-color:#2D1A1E;border:1px solid #522932;font-size:11px;color:#FB7185;">
                                {err}
                            </div>
                        }
                    })
                }}
            </section>
        </div>
    }
}

#[component]
fn SettingsToggleButton(
    active: Signal<bool>,
    on_toggle: Callback<()>,
    accent_orange: bool,
) -> impl IntoView {
    view! {
        <button
            type="button"
            role="switch"
            aria-checked=move || if active.get() { "true" } else { "false" }
            style=move || {
                if active.get() {
                    let bg = if accent_orange { "#FF7A1A" } else { "#3B82F6" };
                    format!("width:36px;height:20px;border-radius:9999px;border:1px solid {bg};background-color:{bg};padding:2px;display:inline-flex;align-items:center;justify-content:flex-end;cursor:pointer;flex-shrink:0;")
                } else {
                    "width:36px;height:20px;border-radius:9999px;border:1px solid #343438;background-color:#161618;padding:2px;display:inline-flex;align-items:center;justify-content:flex-start;cursor:pointer;flex-shrink:0;".to_string()
                }
            }
            on:click=move |_| on_toggle.run(())
        >
            <span
                style=move || {
                    let knob_bg = if active.get() && accent_orange { "#0A0809" } else { "#F4F4F5" };
                    format!("width:14px;height:14px;border-radius:9999px;background-color:{knob_bg};")
                }
            ></span>
        </button>
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct NodesUpdateCheckResponse {
    success: bool,
    #[serde(default)]
    current_version: String,
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    download_url: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    error: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct NodesNativeUpdateResponse {
    success: bool,
    #[serde(default)]
    native_missing: bool,
    #[serde(default)]
    error: String,
}

#[derive(Clone, Debug)]
struct NodesUpdateInfo {
    tag_name: String,
    notes: String,
    download_url: String,
    html_url: String,
    has_update: bool,
}

fn os_display_label(os: &str) -> &'static str {
    match os {
        "mac" => "macOS",
        "win" => "Windows",
        "linux" => "Linux",
        "cros" => "ChromeOS",
        _ => "Desktop",
    }
}

fn summarize_release_notes(body: &str) -> String {
    let cleaned: String = body
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(3)
        .collect::<Vec<_>>()
        .join(" • ");
    if cleaned.chars().count() > 160 {
        let mut s: String = cleaned.chars().take(157).collect();
        s.push_str("...");
        s
    } else {
        cleaned
    }
}

fn mask_api_key(k: &str) -> String {
    let chars: Vec<char> = k.chars().collect();
    if chars.len() <= 12 {
        return "••••••••".to_string();
    }
    let head: String = chars.iter().take(4).collect();
    let tail: String = chars
        .iter()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("{}...{}", head, tail)
}

/// Centered 740x520px Nodes Settings Modal (`172px` left sidebar + scrollable content, ZERO `backdrop-blur`).
#[component]
pub fn NodesSettingsModal(
    store: GraphStore,
    state: AppState,
    on_close: Callback<()>,
) -> impl IntoView {
    let active_tab = RwSignal::new(SettingsTabKind::General);
    let editing_folder = RwSignal::new(false);
    let folder_draft = RwSignal::new(store.settings.get_untracked().export_folder);
    let new_key_input = RwSignal::new(String::new());
    let app_version = RwSignal::new(get_app_version());
    let detected_os = RwSignal::new(String::from("..."));
    let ext_id = RwSignal::new(get_extension_id());
    let update_info = RwSignal::new(Option::<NodesUpdateInfo>::None);

    let checking_update = state.checking_update;
    let applying_update = state.applying_update;
    let update_error = state.update_error;
    let native_missing = state.native_missing;

    spawn_local(async move {
        let os = get_platform_os().await;
        let _ = detected_os.try_set(os);
        let available = check_native_updater().await;
        let _ = native_missing.try_set(!available);
    });

    let save_app_settings = move || {
        let persisted = state.to_persisted();
        if let Ok(json) = serde_json::to_string(&persisted) {
            spawn_local(async move {
                let _ = storage_set(&json).await;
            });
        }
    };

    let current_model = move || match state.provider.get() {
        Provider::OpenRouter => state.openrouter_model.get(),
        Provider::Gemini => state.gemini_model.get(),
        Provider::Groq => state.groq_model.get(),
    };

    let current_keys = move || match state.provider.get() {
        Provider::OpenRouter => state.openrouter_keys.get(),
        Provider::Gemini => state.gemini_keys.get(),
        Provider::Groq => state.groq_keys.get(),
    };

    let on_add_key = move |_| {
        let k = new_key_input.get_untracked().trim().to_string();
        if k.is_empty() {
            return;
        }
        match state.provider.get_untracked() {
            Provider::OpenRouter => state.openrouter_keys.update(|list| {
                if !list.contains(&k) {
                    list.push(k);
                }
            }),
            Provider::Gemini => state.gemini_keys.update(|list| {
                if !list.contains(&k) {
                    list.push(k);
                }
            }),
            Provider::Groq => state.groq_keys.update(|list| {
                if !list.contains(&k) {
                    list.push(k);
                }
            }),
        }
        new_key_input.set(String::new());
        save_app_settings();
        state.notify("API key saved", false);
    };

    let auto_save_sig = Signal::derive(move || store.settings.get().auto_save);
    let stock_meta_sig = Signal::derive(move || state.adobe_stock_meta.get());
    let snap_grid_sig = Signal::derive(move || store.settings.get().snap_to_grid);
    let port_labels_sig = Signal::derive(move || store.settings.get().show_port_labels);
    let dot_grid_sig = Signal::derive(move || store.settings.get().show_dot_grid);
    let animated_bg_sig = Signal::derive(move || state.animated_bg.get());

    view! {
        <div
            role="dialog"
            aria-modal="true"
            aria-label="Caelum Nodes Settings"
            style="position:fixed;inset:0;background-color:rgba(10,8,9,0.78);z-index:60;display:flex;align-items:center;justify-content:center;padding:16px;"
            on:mousedown=move |_| on_close.run(())
        >
            <section
                style="width:740px;max-width:calc(100vw - 32px);height:520px;max-height:calc(100vh - 32px);background-color:#1A1A1C;border:1px solid #2D2D31;border-radius:14px;display:flex;flex-direction:column;overflow:hidden;"
                on:mousedown=move |ev: web_sys::MouseEvent| ev.stop_propagation()
            >
                // Modal Header
                <div style="padding:14px 18px;border-bottom:1px solid #27272B;background-color:#161618;display:flex;align-items:center;justify-content:space-between;gap:12px;flex-shrink:0;">
                    <div style="display:flex;align-items:center;gap:10px;">
                        <div style="width:28px;height:28px;border-radius:8px;background-color:#242428;border:1px solid #343438;display:flex;align-items:center;justify-content:center;color:#FF7A1A;">
                            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"></path>
                                <circle cx="12" cy="12" r="3"></circle>
                            </svg>
                        </div>
                        <div>
                            <h2 style="font-size:13px;font-weight:600;color:#F4F4F5;margin:0;line-height:1.25;">"Caelum Nodes Settings"</h2>
                            <p style="font-size:11px;color:#94949E;margin:2px 0 0 0;">"Workspace preferences, AI providers, Flow URL, scraper filter & updates"</p>
                        </div>
                    </div>
                    <button
                        type="button"
                        title="Close Settings"
                        style="width:28px;height:28px;border-radius:8px;border:none;background-color:#242428;color:#A1A1AA;display:flex;align-items:center;justify-content:center;cursor:pointer;"
                        on:click=move |_| on_close.run(())
                    >
                        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M18 6 6 18"></path>
                            <path d="m6 6 12 12"></path>
                        </svg>
                    </button>
                </div>

                // Modal Body: 172px Sidebar + Scrollable Right Pane
                <div style="flex:1;display:flex;overflow:hidden;">
                    <nav aria-label="Settings Sections" style="width:172px;padding:12px;border-right:1px solid #27272B;background-color:#161618;display:flex;flex-direction:column;gap:4px;flex-shrink:0;">
                        {[
                            (SettingsTabKind::General, "General"),
                            (SettingsTabKind::Canvas, "Canvas"),
                            (SettingsTabKind::ApiModels, "API & Models"),
                            (SettingsTabKind::ScraperUi, "Scraper & UI"),
                            (SettingsTabKind::Updates, "Updates"),
                            (SettingsTabKind::Shortcuts, "Shortcuts"),
                        ]
                        .into_iter()
                        .map(|(tab, label)| {
                            view! {
                                <button
                                    type="button"
                                    style=move || {
                                        if active_tab.get() == tab {
                                            "width:100%;display:flex;align-items:center;gap:8px;padding:8px 12px;border-radius:8px;border:none;background-color:#26262C;color:#F4F4F5;font-size:12px;font-weight:500;text-align:left;cursor:pointer;"
                                        } else {
                                            "width:100%;display:flex;align-items:center;gap:8px;padding:8px 12px;border-radius:8px;border:none;background-color:transparent;color:#94949E;font-size:12px;font-weight:400;text-align:left;cursor:pointer;"
                                        }
                                    }
                                    on:click=move |_| active_tab.set(tab)
                                >
                                    <span
                                        style=move || {
                                            if active_tab.get() == tab {
                                                "width:6px;height:6px;border-radius:9999px;background-color:#FF7A1A;flex-shrink:0;"
                                            } else {
                                                "width:6px;height:6px;border-radius:9999px;background-color:#3D3D42;flex-shrink:0;"
                                            }
                                        }
                                    ></span>
                                    <span>{label}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                    </nav>

                    <div style="flex:1;padding:18px;overflow-y:auto;display:flex;flex-direction:column;gap:12px;">
                        // 1. GENERAL
                        <Show when=move || active_tab.get() == SettingsTabKind::General>
                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;flex-direction:column;gap:8px;">
                                <div style="display:flex;align-items:center;justify-content:space-between;gap:10px;">
                                    <div>
                                        <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"Default Export Folder"</div>
                                        <div style="font-family:var(--font-mono);font-size:10.5px;color:#94949E;margin-top:2px;">
                                            {move || format!("Downloads/{}/", store.settings.get().export_folder.trim_matches('/'))}
                                        </div>
                                    </div>
                                    <button
                                        type="button"
                                        style="height:26px;padding:0 10px;border-radius:7px;border:1px solid #343438;background-color:#2A2A30;color:#F4F4F5;font-size:11px;cursor:pointer;"
                                        on:click=move |_| {
                                            folder_draft.set(store.settings.get_untracked().export_folder);
                                            editing_folder.update(|v| *v = !*v);
                                        }
                                    >
                                        {move || if editing_folder.get() { "Cancel" } else { "Change" }}
                                    </button>
                                </div>
                                <Show when=move || editing_folder.get()>
                                    <div style="display:flex;align-items:center;gap:6px;">
                                        <input
                                            type="text"
                                            placeholder="Caelum_Exports"
                                            style="flex:1;height:28px;padding:0 8px;border-radius:7px;background-color:#161618;border:1px solid #343438;color:#F4F4F5;font-family:var(--font-mono);font-size:11px;outline:none;"
                                            prop:value=move || folder_draft.get()
                                            on:input=move |ev| folder_draft.set(event_target_value(&ev))
                                        />
                                        <button
                                            type="button"
                                            style="height:28px;padding:0 10px;border-radius:7px;border:none;background-color:#FF7A1A;color:#0A0809;font-size:11px;font-weight:600;cursor:pointer;"
                                            on:click=move |_| {
                                                let clean = folder_draft
                                                    .get_untracked()
                                                    .trim()
                                                    .trim_matches('/')
                                                    .to_string();
                                                let final_dir = if clean.is_empty() {
                                                    "Caelum_Exports".to_string()
                                                } else {
                                                    clean
                                                };
                                                store.settings.update(|s| s.export_folder = final_dir);
                                                store.persist_to_storage();
                                                editing_folder.set(false);
                                                state.notify("Updated export folder", false);
                                            }
                                        >
                                            "Save"
                                        </button>
                                    </div>
                                </Show>
                            </div>

                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                <div>
                                    <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"Auto-Save Flow Snapshots"</div>
                                    <div style="font-size:10.5px;color:#94949E;margin-top:2px;">"Persist node graph state automatically to chrome.storage.local"</div>
                                </div>
                                <SettingsToggleButton
                                    active=auto_save_sig
                                    accent_orange=true
                                    on_toggle=Callback::new(move |_| {
                                        store.settings.update(|s| s.auto_save = !s.auto_save);
                                        store.persist_to_storage();
                                    })
                                />
                            </div>

                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                <div>
                                    <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"Adobe Stock Auto-Tagging"</div>
                                    <div style="font-size:10.5px;color:#94949E;margin-top:2px;">"Generate 35 commercial keywords on every Flow finish"</div>
                                </div>
                                <SettingsToggleButton
                                    active=stock_meta_sig
                                    accent_orange=true
                                    on_toggle=Callback::new(move |_| {
                                        state.adobe_stock_meta.update(|v| *v = !*v);
                                    })
                                />
                            </div>

                            {move || {
                                let linked = is_valid_flow_project_url(&state.flow_project_url.get());
                                view! {
                                    <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;flex-direction:column;gap:8px;">
                                        <div style="display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                            <div>
                                                <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"Google Flow Project URL"</div>
                                                <div style=if linked { "font-size:10.5px;color:#34D399;margin-top:2px;" } else { "font-size:10.5px;color:#FB7185;margin-top:2px;" }>
                                                    {if linked { "Connected · bg_flow.js active" } else { "Standby · Link Flow Project URL" }}
                                                </div>
                                            </div>
                                            <span
                                                style=if linked {
                                                    "padding:4px 10px;border-radius:7px;background-color:#152B23;font-family:var(--font-mono);font-size:10px;color:#34D399;"
                                                } else {
                                                    "padding:4px 10px;border-radius:7px;background-color:#2D1A1E;font-family:var(--font-mono);font-size:10px;color:#FB7185;"
                                                }
                                            >
                                                {if linked { "Linked" } else { "Unlinked" }}
                                            </span>
                                        </div>
                                        <div style="display:flex;align-items:center;gap:6px;">
                                            <input
                                                type="url"
                                                placeholder="https://flow.google.com/project/..."
                                                style="flex:1;height:30px;padding:0 9px;border-radius:7px;background-color:#161618;border:1px solid #343438;color:#F4F4F5;font-family:var(--font-mono);font-size:11px;outline:none;"
                                                prop:value=move || state.flow_project_url.get()
                                                on:input=move |ev| {
                                                    state.flow_project_url.set(event_target_value(&ev));
                                                }
                                            />
                                            <button
                                                type="button"
                                                style="height:30px;padding:0 12px;border-radius:7px;border:none;background-color:#FF7A1A;color:#0A0809;font-size:11px;font-weight:600;cursor:pointer;"
                                                on:click=move |_| {
                                                    let trimmed = state.flow_project_url.get_untracked().trim().to_string();
                                                    if !trimmed.is_empty() && !is_valid_flow_project_url(&trimmed) {
                                                        state.notify("Enter a valid https://flow.google.com/project/... or labs.google/fx URL", true);
                                                        return;
                                                    }
                                                    state.flow_project_url.set(trimmed.clone());
                                                    if let Ok(json) = serde_json::to_string(&serde_json::json!({
                                                        FLOW_PROJECT_URL_KEY: trimmed
                                                    })) {
                                                        spawn_local(async move {
                                                            let _ = storage_set(&json).await;
                                                        });
                                                    }
                                                    state.notify("Flow Project URL saved", false);
                                                }
                                            >
                                                "Save"
                                            </button>
                                            <button
                                                type="button"
                                                style="height:30px;padding:0 10px;border-radius:7px;border:1px solid #343438;background-color:#2A2A30;color:#F4F4F5;font-size:11px;cursor:pointer;"
                                                on:click=move |_| {
                                                    let target = state.flow_project_url.get_untracked().trim().to_string();
                                                    if !is_valid_flow_project_url(&target) {
                                                        state.notify("Save a valid Google Flow Project URL first", true);
                                                        return;
                                                    }
                                                    spawn_local(async move {
                                                        if let Err(e) = open_external_url(&target).await {
                                                            state.notify(e, true);
                                                        }
                                                    });
                                                }
                                            >
                                                "Open"
                                            </button>
                                        </div>
                                    </div>
                                }
                            }}
                        </Show>

                        // 2. CANVAS
                        <Show when=move || active_tab.get() == SettingsTabKind::Canvas>
                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                <div>
                                    <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"Snap Nodes to 24px Dot-Grid"</div>
                                    <div style="font-size:10.5px;color:#94949E;margin-top:2px;">"Align cards cleanly during drag & auto-layout"</div>
                                </div>
                                <SettingsToggleButton
                                    active=snap_grid_sig
                                    accent_orange=false
                                    on_toggle=Callback::new(move |_| {
                                        store.settings.update(|s| s.snap_to_grid = !s.snap_to_grid);
                                        store.persist_to_storage();
                                    })
                                />
                            </div>

                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                <div>
                                    <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"Wire Routing Style"</div>
                                    <div style="font-size:10.5px;color:#94949E;margin-top:2px;">"Smooth cubic Bezier curves or Palma stepped lines"</div>
                                </div>
                                <div style="display:inline-flex;padding:3px;border-radius:8px;background-color:#161618;border:1px solid #2C2C32;gap:4px;">
                                    <button
                                        type="button"
                                        style=move || {
                                            if store.settings.get().wire_style == WireStyle::Bezier {
                                                "height:24px;padding:0 10px;border-radius:6px;border:none;background-color:#26262C;color:#F4F4F5;font-family:var(--font-mono);font-size:11px;font-weight:600;cursor:pointer;"
                                            } else {
                                                "height:24px;padding:0 10px;border-radius:6px;border:none;background-color:transparent;color:#94949E;font-family:var(--font-mono);font-size:11px;cursor:pointer;"
                                            }
                                        }
                                        on:click=move |_| {
                                            store.settings.update(|s| s.wire_style = WireStyle::Bezier);
                                            store.persist_to_storage();
                                        }
                                    >
                                        "Bezier"
                                    </button>
                                    <button
                                        type="button"
                                        style=move || {
                                            if store.settings.get().wire_style == WireStyle::Palma {
                                                "height:24px;padding:0 10px;border-radius:6px;border:none;background-color:#26262C;color:#F4F4F5;font-family:var(--font-mono);font-size:11px;font-weight:600;cursor:pointer;"
                                            } else {
                                                "height:24px;padding:0 10px;border-radius:6px;border:none;background-color:transparent;color:#94949E;font-family:var(--font-mono);font-size:11px;cursor:pointer;"
                                            }
                                        }
                                        on:click=move |_| {
                                            store.settings.update(|s| s.wire_style = WireStyle::Palma);
                                            store.persist_to_storage();
                                        }
                                    >
                                        "Palma"
                                    </button>
                                </div>
                            </div>

                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                <div>
                                    <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"Show Port Labels"</div>
                                    <div style="font-size:10.5px;color:#94949E;margin-top:2px;">"Display typed badges (T, Img, Vid, CSV) beside port dots"</div>
                                </div>
                                <SettingsToggleButton
                                    active=port_labels_sig
                                    accent_orange=false
                                    on_toggle=Callback::new(move |_| {
                                        store.settings.update(|s| s.show_port_labels = !s.show_port_labels);
                                        store.persist_to_storage();
                                    })
                                />
                            </div>

                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                <div>
                                    <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"Show Dot-Grid"</div>
                                    <div style="font-size:10.5px;color:#94949E;margin-top:2px;">"Render 24px monochrome alignment grid on canvas"</div>
                                </div>
                                <SettingsToggleButton
                                    active=dot_grid_sig
                                    accent_orange=false
                                    on_toggle=Callback::new(move |_| {
                                        store.settings.update(|s| s.show_dot_grid = !s.show_dot_grid);
                                        store.persist_to_storage();
                                    })
                                />
                            </div>
                        </Show>

                        // 3. API & MODELS
                        <Show when=move || active_tab.get() == SettingsTabKind::ApiModels>
                            // AI Provider & Model ID (synced with AppState + storage_set)
                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;flex-direction:column;gap:10px;">
                                <div style="display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                    <div>
                                        <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"AI Provider"</div>
                                        <div style="font-size:10.5px;color:#94949E;margin-top:2px;">"Vision & Prompt Engine (OpenRouter / Gemini / Groq)"</div>
                                    </div>
                                    <div style="display:inline-flex;padding:3px;border-radius:8px;background-color:#161618;border:1px solid #2C2C32;gap:4px;">
                                        {[
                                            (Provider::OpenRouter, "OpenRouter"),
                                            (Provider::Gemini, "Gemini"),
                                            (Provider::Groq, "Groq"),
                                        ]
                                        .into_iter()
                                        .map(|(prov, lbl)| {
                                            view! {
                                                <button
                                                    type="button"
                                                    style=move || {
                                                        if state.provider.get() == prov {
                                                            "height:24px;padding:0 10px;border-radius:6px;border:none;background-color:#2A1D12;color:#FF7A1A;font-family:var(--font-mono);font-size:10.5px;font-weight:600;cursor:pointer;"
                                                        } else {
                                                            "height:24px;padding:0 10px;border-radius:6px;border:none;background-color:transparent;color:#94949E;font-family:var(--font-mono);font-size:10.5px;cursor:pointer;"
                                                        }
                                                    }
                                                    on:click=move |_| {
                                                        state.provider.set(prov);
                                                        save_app_settings();
                                                    }
                                                >
                                                    {lbl}
                                                </button>
                                            }
                                        })
                                        .collect_view()}
                                    </div>
                                </div>

                                <div style="display:flex;flex-direction:column;gap:4px;">
                                    <label style="font-family:var(--font-mono);font-size:10px;color:#94949E;letter-spacing:0.05em;">"MODEL ID"</label>
                                    <input
                                        type="text"
                                        style="height:30px;padding:0 9px;border-radius:7px;background-color:#161618;border:1px solid #343438;color:#F4F4F5;font-family:var(--font-mono);font-size:11px;outline:none;"
                                        prop:value=current_model
                                        on:input=move |ev| {
                                            let val = event_target_value(&ev);
                                            match state.provider.get_untracked() {
                                                Provider::OpenRouter => state.openrouter_model.set(val),
                                                Provider::Gemini => state.gemini_model.set(val),
                                                Provider::Groq => state.groq_model.set(val),
                                            }
                                            save_app_settings();
                                        }
                                    />
                                </div>
                            </div>

                            // API Key Rotation
                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;flex-direction:column;gap:8px;">
                                <div style="display:flex;align-items:center;justify-content:space-between;gap:10px;">
                                    <div>
                                        <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"API Key Rotation"</div>
                                        <div style="font-size:10.5px;color:#94949E;margin-top:2px;">
                                            {move || format!("Active keys for {}", state.provider.get().label())}
                                        </div>
                                    </div>
                                    <span style="padding:3px 8px;border-radius:6px;background-color:#161618;border:1px solid #2C2C32;font-family:var(--font-mono);font-size:10.5px;color:#D4D4D8;">
                                        {move || {
                                            let n = current_keys().len();
                                            if n == 1 { "1 Key".to_string() } else { format!("{n} Keys") }
                                        }}
                                    </span>
                                </div>

                                <div style="display:flex;align-items:center;gap:6px;">
                                    <input
                                        type="password"
                                        placeholder="Paste API key (sk-or-...)"
                                        style="flex:1;height:30px;padding:0 9px;border-radius:7px;background-color:#161618;border:1px solid #343438;color:#F4F4F5;font-family:var(--font-mono);font-size:11px;outline:none;"
                                        prop:value=move || new_key_input.get()
                                        on:input=move |ev| new_key_input.set(event_target_value(&ev))
                                    />
                                    <button
                                        type="button"
                                        style="height:30px;padding:0 12px;border-radius:7px;border:none;background-color:#FF7A1A;color:#0A0809;font-size:11px;font-weight:600;cursor:pointer;"
                                        on:click=on_add_key
                                    >
                                        "Add"
                                    </button>
                                </div>

                                <div style="display:flex;flex-direction:column;gap:4px;">
                                    {move || {
                                        let keys = current_keys();
                                        if keys.is_empty() {
                                            view! {
                                                <div style="padding:8px 10px;border-radius:7px;background-color:#161618;border:1px dashed #2E2E34;font-size:11px;color:#71717A;">
                                                    "No keys added for this provider."
                                                </div>
                                            }.into_any()
                                        } else {
                                            keys.into_iter().enumerate().map(|(idx, k)| {
                                                view! {
                                                    <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;padding:6px 10px;border-radius:7px;background-color:#161618;border:1px solid #2C2C32;">
                                                        <span style="font-family:var(--font-mono);font-size:11px;color:#E4E4E7;">{mask_api_key(&k)}</span>
                                                        <button
                                                            type="button"
                                                            style="height:22px;padding:0 8px;border-radius:5px;border:1px solid #4C1D24;background-color:#2D1A1E;color:#FB7185;font-size:10px;cursor:pointer;"
                                                            on:click=move |_| {
                                                                match state.provider.get_untracked() {
                                                                    Provider::OpenRouter => state.openrouter_keys.update(|list| {
                                                                        if idx < list.len() { list.remove(idx); }
                                                                    }),
                                                                    Provider::Gemini => state.gemini_keys.update(|list| {
                                                                        if idx < list.len() { list.remove(idx); }
                                                                    }),
                                                                    Provider::Groq => state.groq_keys.update(|list| {
                                                                        if idx < list.len() { list.remove(idx); }
                                                                    }),
                                                                }
                                                                save_app_settings();
                                                            }
                                                        >
                                                            "Remove"
                                                        </button>
                                                    </div>
                                                }
                                            }).collect_view().into_any()
                                        }
                                    }}
                                </div>
                            </div>

                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                <div>
                                    <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"Default Image Model"</div>
                                    <div style="font-size:10.5px;color:#94949E;margin-top:2px;">"Google Flow Image Generator"</div>
                                </div>
                                <div style="display:inline-flex;padding:3px;border-radius:8px;background-color:#161618;border:1px solid #2C2C32;gap:4px;">
                                    {[
                                        ("Nano Banana 2.1", "Nano Banana 2"),
                                        ("Imagen 3", "Imagen 3"),
                                    ]
                                    .into_iter()
                                    .map(|(val, lbl)| {
                                        view! {
                                            <button
                                                type="button"
                                                style=move || {
                                                    let cur = store.settings.get().default_image_model;
                                                    let is_sel = cur == val || (val == "Nano Banana 2.1" && cur == "Nano Banana 2");
                                                    if is_sel {
                                                        "height:24px;padding:0 10px;border-radius:6px;border:none;background-color:#1E2538;color:#60A5FA;font-family:var(--font-mono);font-size:10.5px;font-weight:600;cursor:pointer;"
                                                    } else {
                                                        "height:24px;padding:0 10px;border-radius:6px;border:none;background-color:transparent;color:#94949E;font-family:var(--font-mono);font-size:10.5px;cursor:pointer;"
                                                    }
                                                }
                                                on:click=move |_| {
                                                    store.settings.update(|s| s.default_image_model = val.to_string());
                                                    store.persist_to_storage();
                                                }
                                            >
                                                {lbl}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                                </div>
                            </div>

                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                <div>
                                    <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"Default Video Model"</div>
                                    <div style="font-size:10.5px;color:#94949E;margin-top:2px;">"Google Flow Video Generator"</div>
                                </div>
                                <span style="padding:5px 10px;border-radius:7px;background-color:#152B23;font-family:var(--font-mono);font-size:11px;color:#34D399;">
                                    {move || store.settings.get().default_video_model}
                                </span>
                            </div>

                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                <div>
                                    <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"Trends Scraper Source"</div>
                                    <div style="font-size:10.5px;color:#94949E;margin-top:2px;">"Default marketplace for new Trends Radar nodes"</div>
                                </div>
                                <div style="display:inline-flex;padding:3px;border-radius:8px;background-color:#161618;border:1px solid #2C2C32;gap:4px;">
                                    {[
                                        ("adobe_stock", "Adobe Stock"),
                                        ("shutterstock", "Shutterstock"),
                                        ("both", "Both"),
                                    ]
                                    .into_iter()
                                    .map(|(val, lbl)| {
                                        view! {
                                            <button
                                                type="button"
                                                style=move || {
                                                    if store.settings.get().trends_source == val {
                                                        "height:24px;padding:0 9px;border-radius:6px;border:none;background-color:#2A1D12;color:#FF7A1A;font-family:var(--font-mono);font-size:10px;font-weight:600;cursor:pointer;"
                                                    } else {
                                                        "height:24px;padding:0 9px;border-radius:6px;border:none;background-color:transparent;color:#94949E;font-family:var(--font-mono);font-size:10px;cursor:pointer;"
                                                    }
                                                }
                                                on:click=move |_| {
                                                    store.settings.update(|s| s.trends_source = val.to_string());
                                                    store.persist_to_storage();
                                                }
                                            >
                                                {lbl}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                                </div>
                            </div>
                        </Show>

                        // 4. SCRAPER & UI
                        <Show when=move || active_tab.get() == SettingsTabKind::ScraperUi>
                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;flex-direction:column;gap:8px;">
                                <div style="display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                    <div>
                                        <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"Minimum Image Dimension (PX)"</div>
                                        <div style="font-size:10.5px;color:#94949E;margin-top:2px;">
                                            {move || format!("Images smaller than {}px are ignored during tab scans (32–2048px).", state.min_image_size.get())}
                                        </div>
                                    </div>
                                    <input
                                        type="number"
                                        min="32"
                                        max="2048"
                                        style="width:92px;height:30px;padding:0 9px;border-radius:7px;background-color:#161618;border:1px solid #343438;color:#F4F4F5;font-family:var(--font-mono);font-size:11px;text-align:right;outline:none;"
                                        prop:value=move || state.min_image_size.get().to_string()
                                        on:change=move |ev| {
                                            let v = event_target_value(&ev);
                                            if let Ok(n) = v.parse::<u32>() {
                                                state.min_image_size.set(n.clamp(32, 2048));
                                                save_app_settings();
                                            }
                                        }
                                    />
                                </div>
                            </div>

                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                <div>
                                    <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"Animated Background"</div>
                                    <div style="font-size:10.5px;color:#94949E;margin-top:2px;">
                                        {move || if state.animated_bg.get() { "Velaris shader backdrop active (ON)" } else { "Static low-power backdrop (OFF)" }}
                                    </div>
                                </div>
                                <SettingsToggleButton
                                    active=animated_bg_sig
                                    accent_orange=true
                                    on_toggle=Callback::new(move |_| {
                                        let next = !state.animated_bg.get_untracked();
                                        state.animated_bg.set(next);
                                        set_velaris_bg_enabled(next);
                                        save_app_settings();
                                    })
                                />
                            </div>
                        </Show>

                        // 5. UPDATES & EXTENSION INFO
                        <Show when=move || active_tab.get() == SettingsTabKind::Updates>
                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;flex-direction:column;gap:8px;">
                                <div style="display:flex;align-items:center;justify-content:space-between;gap:10px;">
                                    <span style="font-size:12px;font-weight:500;color:#F4F4F5;">"Extension Info"</span>
                                    <span style="font-family:var(--font-mono);font-size:10.5px;color:#94949E;">
                                        {move || format!("v{} • {}", app_version.get(), os_display_label(&detected_os.get()))}
                                    </span>
                                </div>

                                <div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px;">
                                    <div style="padding:8px 10px;border-radius:7px;background-color:#161618;border:1px solid #2C2C32;">
                                        <div style="font-size:10px;color:#71717A;">"App Version"</div>
                                        <div style="font-family:var(--font-mono);font-size:11.5px;color:#F4F4F5;margin-top:2px;">
                                            {move || format!("v{}", app_version.get())}
                                        </div>
                                    </div>
                                    <div style="padding:8px 10px;border-radius:7px;background-color:#161618;border:1px solid #2C2C32;">
                                        <div style="font-size:10px;color:#71717A;">"Platform OS"</div>
                                        <div style="font-family:var(--font-mono);font-size:11.5px;color:#F4F4F5;margin-top:2px;">
                                            {move || format!("{} ({})", os_display_label(&detected_os.get()), detected_os.get())}
                                        </div>
                                    </div>
                                </div>

                                <div style="padding:8px 10px;border-radius:7px;background-color:#161618;border:1px solid #2C2C32;display:flex;align-items:center;justify-content:space-between;gap:8px;">
                                    <div style="min-width:0;flex:1;">
                                        <div style="font-size:10px;color:#71717A;">"Extension ID"</div>
                                        <div style="font-family:var(--font-mono);font-size:11px;color:#D4D4D8;margin-top:2px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">
                                            {move || {
                                                let id = ext_id.get();
                                                if id.is_empty() { "Unavailable in preview".to_string() } else { id }
                                            }}
                                        </div>
                                    </div>
                                    <button
                                        type="button"
                                        style="height:24px;padding:0 9px;border-radius:6px;border:1px solid #343438;background-color:#2A2A30;color:#F4F4F5;font-size:10.5px;cursor:pointer;flex-shrink:0;"
                                        on:click=move |_| {
                                            let id = ext_id.get_untracked();
                                            if id.is_empty() {
                                                state.notify("Extension ID unavailable", true);
                                                return;
                                            }
                                            spawn_local(async move {
                                                if copy_text(&id).await.is_ok() {
                                                    state.notify("Extension ID copied", false);
                                                }
                                            });
                                        }
                                    >
                                        "Copy"
                                    </button>
                                </div>
                            </div>

                            <div style="padding:12px;border-radius:10px;background-color:#222226;border:1px solid #2E2E34;display:flex;flex-direction:column;gap:10px;">
                                <div style="display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                    <div>
                                        <div style="font-size:12px;font-weight:500;color:#F4F4F5;">"App Updates"</div>
                                        <div style="font-size:10.5px;color:#94949E;margin-top:2px;">
                                            {move || format!("Installed: v{} ({})", app_version.get(), os_display_label(&detected_os.get()))}
                                        </div>
                                    </div>
                                    <button
                                        type="button"
                                        style="height:30px;padding:0 12px;border-radius:7px;border:1px solid #343438;background-color:#2A2A30;color:#F4F4F5;font-size:11px;font-weight:500;cursor:pointer;"
                                        disabled=move || checking_update.get() || applying_update.get()
                                        on:click=move |_| {
                                            checking_update.set(true);
                                            update_error.set(None);
                                            native_missing.set(false);
                                            spawn_local(async move {
                                                let available = check_native_updater().await;
                                                let _ = native_missing.try_set(!available);
                                                match check_updates().await {
                                                    Ok(raw) => {
                                                        match serde_json::from_str::<NodesUpdateCheckResponse>(&raw) {
                                                            Ok(res) if res.success => {
                                                                let cur = if res.current_version.is_empty() {
                                                                    app_version.try_get_untracked().unwrap_or_else(get_app_version)
                                                                } else {
                                                                    let _ = app_version.try_set(res.current_version.clone());
                                                                    res.current_version
                                                                };
                                                                let newer = is_newer_version(&cur, &res.tag_name);
                                                                let _ = update_info.try_set(Some(NodesUpdateInfo {
                                                                    tag_name: res.tag_name,
                                                                    notes: summarize_release_notes(&res.body),
                                                                    download_url: res.download_url,
                                                                    html_url: res.html_url,
                                                                    has_update: newer,
                                                                }));
                                                                if !newer {
                                                                    state.notify("You are on the latest version", false);
                                                                }
                                                            }
                                                            Ok(res) => {
                                                                let msg = if res.error.is_empty() {
                                                                    "Failed to check updates".to_string()
                                                                } else {
                                                                    res.error
                                                                };
                                                                update_error.set(Some(msg.clone()));
                                                                state.notify(msg, true);
                                                            }
                                                            Err(e) => {
                                                                let msg = format!("Invalid update response: {e}");
                                                                update_error.set(Some(msg.clone()));
                                                                state.notify(msg, true);
                                                            }
                                                        }
                                                    }
                                                    Err(e) => {
                                                        update_error.set(Some(e.clone()));
                                                        state.notify(e, true);
                                                    }
                                                }
                                                let _ = checking_update.try_set(false);
                                            });
                                        }
                                    >
                                        {move || if checking_update.get() { "Checking..." } else { "Check for Updates" }}
                                    </button>
                                </div>

                                {move || update_error.get().map(|err| view! {
                                    <div style="padding:8px 10px;border-radius:7px;background-color:#2D1A1E;border:1px solid #4C1D24;font-size:11px;color:#FB7185;">
                                        {err}
                                    </div>
                                })}

                                {move || update_info.get().map(|info| {
                                    if !info.has_update {
                                        view! {
                                            <div style="padding:8px 10px;border-radius:7px;background-color:#152B23;border:1px solid #1E4D3B;font-size:11px;color:#34D399;">
                                                {format!("Up to date ({})", info.tag_name)}
                                            </div>
                                        }.into_any()
                                    } else {
                                        let dl_url = info.download_url.clone();
                                        let dl_url_disabled = dl_url.clone();
                                        let dl_href = if dl_url.is_empty() { info.html_url.clone() } else { dl_url.clone() };
                                        view! {
                                            <div style="padding:10px;border-radius:8px;background-color:#161618;border:1px solid #2E2E34;display:flex;flex-direction:column;gap:8px;">
                                                <div style="display:flex;align-items:center;justify-content:space-between;">
                                                    <span style="padding:3px 8px;border-radius:6px;background-color:#2A1D12;font-family:var(--font-mono);font-size:10.5px;font-weight:600;color:#FF7A1A;">
                                                        {format!("{} available", info.tag_name)}
                                                    </span>
                                                </div>
                                                {(!info.notes.is_empty()).then(|| view! {
                                                    <p style="margin:0;font-size:11px;color:#A1A1AA;line-height:1.45;">{info.notes.clone()}</p>
                                                })}
                                                <button
                                                    type="button"
                                                    style="height:32px;width:100%;border-radius:7px;border:none;background-color:#FF7A1A;color:#0A0809;font-size:11.5px;font-weight:600;cursor:pointer;"
                                                    disabled=move || applying_update.get() || dl_url_disabled.is_empty()
                                                    on:click=move |_| {
                                                        let url = dl_url.clone();
                                                        applying_update.set(true);
                                                        update_error.set(None);
                                                        spawn_local(async move {
                                                            match apply_native_update(&url).await {
                                                                Ok(raw) => {
                                                                    match serde_json::from_str::<NodesNativeUpdateResponse>(&raw) {
                                                                        Ok(res) if res.success => {
                                                                            state.notify("Update applied. Reloading...", false);
                                                                        }
                                                                        Ok(res) => {
                                                                            if res.native_missing {
                                                                                native_missing.set(true);
                                                                                if let Some(win) = web_sys::window() {
                                                                                    let _ = win.open_with_url_and_target(&url, "_blank");
                                                                                }
                                                                                let _ = open_extensions_page().await;
                                                                                state.notify("Opened update .zip & Extensions — run 1x setup below for silent 1-click updates", false);
                                                                            } else {
                                                                                let msg = if res.error.is_empty() {
                                                                                    "Native update failed".to_string()
                                                                                } else {
                                                                                    res.error
                                                                                };
                                                                                update_error.set(Some(msg));
                                                                            }
                                                                        }
                                                                        Err(e) => {
                                                                            update_error.set(Some(format!("Invalid updater response: {e}")));
                                                                        }
                                                                    }
                                                                }
                                                                Err(e) => {
                                                                    update_error.set(Some(e));
                                                                }
                                                            }
                                                            let _ = applying_update.try_set(false);
                                                        });
                                                    }
                                                >
                                                    {move || if applying_update.get() { "Updating & Restarting..." } else { "Update & Restart Now" }}
                                                </button>
                                                <div style="display:flex;align-items:center;gap:6px;">
                                                    <a
                                                        href=dl_href
                                                        target="_blank"
                                                        rel="noopener noreferrer"
                                                        style="flex:1;height:28px;border-radius:6px;border:1px solid #343438;background-color:#242428;color:#F4F4F5;font-size:11px;display:flex;align-items:center;justify-content:center;text-decoration:none;"
                                                    >
                                                        "Download .zip"
                                                    </a>
                                                    <button
                                                        type="button"
                                                        style="flex:1;height:28px;border-radius:6px;border:1px solid #343438;background-color:#242428;color:#F4F4F5;font-size:11px;cursor:pointer;"
                                                        on:click=move |_| {
                                                            spawn_local(async move {
                                                                let _ = open_extensions_page().await;
                                                            });
                                                        }
                                                    >
                                                        "Open Extensions"
                                                    </button>
                                                </div>

                                                {move || native_missing.get().then(|| {
                                                    let os = detected_os.get();
                                                    let id = ext_id.get();
                                                    let cmd = if os == "win" {
                                                        if id.is_empty() {
                                                            "powershell -ExecutionPolicy Bypass -File updater\\install-updater.ps1".to_string()
                                                        } else {
                                                            format!("powershell -ExecutionPolicy Bypass -File updater\\install-updater.ps1 -ExtensionId {id}")
                                                        }
                                                    } else if id.is_empty() {
                                                        "bash updater/install-updater.sh".to_string()
                                                    } else {
                                                        format!("bash updater/install-updater.sh {id}")
                                                    };
                                                    let cmd_copy = cmd.clone();
                                                    view! {
                                                        <div style="padding:8px 10px;border-radius:7px;background-color:#1A1A1E;border:1px solid #2E2E34;display:flex;flex-direction:column;gap:6px;font-size:10.5px;color:#A1A1AA;">
                                                            <div>
                                                                {format!("Enable silent 1-click updates ({}) — run once in extension folder: ", os_display_label(&os))}
                                                                <code style="font-family:var(--font-mono);color:#F4F4F5;word-break:break-all;">{cmd}</code>
                                                            </div>
                                                            <button
                                                                type="button"
                                                                style="align-self:flex-start;height:24px;padding:0 10px;border-radius:6px;border:1px solid #343438;background-color:#2A2A30;color:#F4F4F5;font-size:10.5px;cursor:pointer;"
                                                                on:click=move |_| {
                                                                    let c = cmd_copy.clone();
                                                                    spawn_local(async move {
                                                                        if copy_text(&c).await.is_ok() {
                                                                            state.notify("Setup command copied", false);
                                                                        }
                                                                    });
                                                                }
                                                            >
                                                                "Copy Setup Command"
                                                            </button>
                                                        </div>
                                                    }
                                                })}
                                            </div>
                                        }.into_any()
                                    }
                                })}
                            </div>
                        </Show>

                        // 6. SHORTCUTS
                        <Show when=move || active_tab.get() == SettingsTabKind::Shortcuts>
                            <div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px;font-size:11px;">
                                {[
                                    ("Add Node", "N"),
                                    ("Run Selected", "⌘↵"),
                                    ("Cut Wire", "X"),
                                    ("Group Frame", "F"),
                                    ("Comment Pin", "C"),
                                    ("Zoom to Fit", "⇧1"),
                                    ("Reset View (100%)", "⌘0"),
                                    ("Duplicate Node", "⌘D"),
                                    ("Undo / Redo", "⌘Z / ⇧⌘Z"),
                                    ("Delete Selected", "⌫"),
                                ]
                                .into_iter()
                                .map(|(label, kbd_str)| {
                                    view! {
                                        <div style="display:flex;align-items:center;justify-content:space-between;padding:10px 12px;border-radius:8px;background-color:#222226;border:1px solid #2E2E34;">
                                            <span style="color:#D4D4D8;">{label}</span>
                                            <kbd style="font-family:var(--font-mono);color:#F4F4F5;background-color:#161618;border:1px solid #343438;border-radius:5px;padding:2px 6px;font-size:10px;">
                                                {kbd_str}
                                            </kbd>
                                        </div>
                                    }
                                })
                                .collect_view()}
                            </div>
                        </Show>
                    </div>
                </div>
            </section>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starter_templates_have_valid_dags_and_load_with_fresh_ids() {
        let templates = starter_flow_templates();
        assert_eq!(templates.len(), 3);
        assert!(templates[0].name.contains("Trends -> Magic -> Flow Image -> Stock CSV"));
        assert!(templates[1].name.contains("Product Photo -> Veo 3.1 Promo Video"));

        let store = GraphStore::new();
        load_template_into_active_page(&store, &templates[0]);
        let nodes = store.active_nodes();
        let edges = store.active_edges();
        assert_eq!(nodes.len(), 6);
        assert_eq!(edges.len(), 5);
        assert!(nodes.iter().all(|n| n.id.starts_with("node-")));
        assert!(edges.iter().all(|e| e.id.starts_with("edge-")));
    }

    #[test]
    fn group_run_logs_aggregates_counts_and_durations() {
        let entries = vec![
            RunLogEntry {
                run_id: "run-2".to_string(),
                node_id: "n2".to_string(),
                node_title: "Flow Image".to_string(),
                status: NodeStatus::Success,
                duration_ms: 1200,
                summary: "4 images".to_string(),
                timestamp: "12:00:05".to_string(),
            },
            RunLogEntry {
                run_id: "run-2".to_string(),
                node_id: "n1".to_string(),
                node_title: "Prompt Studio".to_string(),
                status: NodeStatus::Success,
                duration_ms: 800,
                summary: "Ready".to_string(),
                timestamp: "12:00:03".to_string(),
            },
            RunLogEntry {
                run_id: "run-1".to_string(),
                node_id: "n1".to_string(),
                node_title: "Trends".to_string(),
                status: NodeStatus::Error,
                duration_ms: 400,
                summary: "Timeout".to_string(),
                timestamp: "11:55:00".to_string(),
            },
        ];

        let groups = group_run_logs(&entries);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].run_id, "run-2");
        assert_eq!(groups[0].total_nodes, 2);
        assert_eq!(groups[0].completed_nodes, 2);
        assert_eq!(groups[0].total_duration_ms, 2000);
        assert_eq!(groups[1].failed_nodes, 1);
    }

    #[test]
    fn flow_slug_normalizes_titles() {
        assert_eq!(
            flow_slug("Watch Commercial Stock Pipeline"),
            "watch-commercial-stock-pipeline"
        );
        assert_eq!(flow_slug("   "), "caelum-flow");
    }
}

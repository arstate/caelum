#![allow(dead_code)]

use std::collections::{HashMap, HashSet};

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;

use crate::bridge::storage_set;

pub const NODES_WORKSPACE_STORAGE_KEY: &str = "caelum_nodes_workspace_v1";
pub const MAX_UNDO_STEPS: usize = 50;
pub const GRID_SNAP_PX: f64 = 24.0;
pub const MIN_ZOOM: f64 = 0.25;
pub const MAX_ZOOM: f64 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PortType {
    Text,
    Image,
    Video,
    Audio,
    List,
    Metadata,
    Any,
}

impl PortType {
    pub fn as_str(self) -> &'static str {
        match self {
            PortType::Text => "text",
            PortType::Image => "image",
            PortType::Video => "video",
            PortType::Audio => "audio",
            PortType::List => "list",
            PortType::Metadata => "metadata",
            PortType::Any => "any",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PortType::Text => "Text",
            PortType::Image => "Image",
            PortType::Video => "Video",
            PortType::Audio => "Audio",
            PortType::List => "List",
            PortType::Metadata => "Metadata",
            PortType::Any => "Any",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PortDirection {
    In,
    Out,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodePort {
    pub id: String,
    pub label: String,
    #[serde(rename = "type")]
    pub port_type: PortType,
    pub direction: PortDirection,
}

impl NodePort {
    pub fn input(id: impl Into<String>, label: impl Into<String>, port_type: PortType) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            port_type,
            direction: PortDirection::In,
        }
    }

    pub fn output(id: impl Into<String>, label: impl Into<String>, port_type: PortType) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            port_type,
            direction: PortDirection::Out,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NodeKind {
    ImageUpload,
    TabScrape,
    TrendsRadar,
    AssetsLibrary,
    PromptStudio,
    MagicExpander,
    TextNote,
    ListSplitter,
    FrameGroup,
    CommentPin,
    FlowImage,
    FlowVideo,
    ImageUpscaler,
    ImageVariations,
    StockMetadata,
    AutoDownload,
}

impl NodeKind {
    pub const ALL: [NodeKind; 16] = [
        NodeKind::ImageUpload,
        NodeKind::TabScrape,
        NodeKind::TrendsRadar,
        NodeKind::AssetsLibrary,
        NodeKind::PromptStudio,
        NodeKind::MagicExpander,
        NodeKind::TextNote,
        NodeKind::ListSplitter,
        NodeKind::FrameGroup,
        NodeKind::CommentPin,
        NodeKind::FlowImage,
        NodeKind::FlowVideo,
        NodeKind::ImageUpscaler,
        NodeKind::ImageVariations,
        NodeKind::StockMetadata,
        NodeKind::AutoDownload,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            NodeKind::ImageUpload => "image-upload",
            NodeKind::TabScrape => "tab-scrape",
            NodeKind::TrendsRadar => "trends-radar",
            NodeKind::AssetsLibrary => "assets-library",
            NodeKind::PromptStudio => "prompt-studio",
            NodeKind::MagicExpander => "magic-expander",
            NodeKind::TextNote => "text-note",
            NodeKind::ListSplitter => "list-splitter",
            NodeKind::FrameGroup => "frame-group",
            NodeKind::CommentPin => "comment-pin",
            NodeKind::FlowImage => "flow-image",
            NodeKind::FlowVideo => "flow-video",
            NodeKind::ImageUpscaler => "image-upscaler",
            NodeKind::ImageVariations => "image-variations",
            NodeKind::StockMetadata => "stock-metadata",
            NodeKind::AutoDownload => "auto-download",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            NodeKind::ImageUpload => "Image Upload",
            NodeKind::TabScrape => "Tab Scrape",
            NodeKind::TrendsRadar => "Trends Radar",
            NodeKind::AssetsLibrary => "Assets Library",
            NodeKind::PromptStudio => "Prompt Studio 8-Layer",
            NodeKind::MagicExpander => "Magic Batch Expander",
            NodeKind::TextNote => "Text / Note",
            NodeKind::ListSplitter => "List Splitter",
            NodeKind::FrameGroup => "Frame / Group",
            NodeKind::CommentPin => "Comment Pin",
            NodeKind::FlowImage => "Google Flow Image",
            NodeKind::FlowVideo => "Google Flow Video",
            NodeKind::ImageUpscaler => "Image Upscaler",
            NodeKind::ImageVariations => "Image Variations",
            NodeKind::StockMetadata => "Adobe Stock Metadata",
            NodeKind::AutoDownload => "Flow Queue & Download",
        }
    }

    pub fn category(self) -> &'static str {
        match self {
            NodeKind::ImageUpload
            | NodeKind::TabScrape
            | NodeKind::TrendsRadar
            | NodeKind::AssetsLibrary => "Capture",
            NodeKind::PromptStudio | NodeKind::MagicExpander | NodeKind::TextNote => "Prompt",
            NodeKind::FlowImage | NodeKind::ImageUpscaler | NodeKind::ImageVariations => "Image",
            NodeKind::FlowVideo => "Video",
            NodeKind::ListSplitter | NodeKind::FrameGroup | NodeKind::CommentPin => "Utilities",
            NodeKind::StockMetadata | NodeKind::AutoDownload => "Export",
        }
    }

    pub fn default_width(self) -> f64 {
        match self {
            NodeKind::ImageUpload | NodeKind::TabScrape => 248.0,
            NodeKind::TrendsRadar | NodeKind::AssetsLibrary => 252.0,
            NodeKind::PromptStudio => 584.0,
            NodeKind::MagicExpander => 286.0,
            NodeKind::TextNote => 256.0,
            NodeKind::ListSplitter => 282.0,
            NodeKind::FrameGroup => 520.0,
            NodeKind::CommentPin => 240.0,
            NodeKind::FlowImage => 360.0,
            NodeKind::FlowVideo => 380.0,
            NodeKind::ImageUpscaler => 476.0,
            NodeKind::ImageVariations => 276.0,
            NodeKind::StockMetadata | NodeKind::AutoDownload => 476.0,
        }
    }

    pub fn ports(&self) -> Vec<NodePort> {
        match self {
            NodeKind::ImageUpload => vec![NodePort::output("out_image", "Img", PortType::Image)],
            NodeKind::TabScrape => vec![NodePort::output("out_image", "Img", PortType::Image)],
            NodeKind::TrendsRadar => vec![
                NodePort::output("out_text", "T", PortType::Text),
                NodePort::output("out_image", "Img", PortType::Image),
            ],
            NodeKind::AssetsLibrary => vec![NodePort::output("out_image", "Img", PortType::Image)],
            NodeKind::PromptStudio => vec![
                NodePort::input("in_text", "Txt", PortType::Text),
                NodePort::input("in_image", "Img", PortType::Image),
                NodePort::output("out_text", "P", PortType::Text),
            ],
            NodeKind::MagicExpander => vec![
                NodePort::input("in_text", "Seed", PortType::Text),
                NodePort::output("out_list", "List", PortType::List),
            ],
            NodeKind::TextNote => vec![NodePort::output("out_text", "T", PortType::Text)],
            NodeKind::ListSplitter => vec![
                NodePort::input("in_list", "List", PortType::List),
                NodePort::output("out_text", "Item", PortType::Text),
            ],
            NodeKind::FrameGroup | NodeKind::CommentPin => Vec::new(),
            NodeKind::FlowImage => vec![
                NodePort::input("in_text", "T", PortType::Text),
                NodePort::input("in_image", "Ref", PortType::Image),
                NodePort::input("in_list", "List", PortType::List),
                NodePort::output("out_image", "Img", PortType::Image),
            ],
            NodeKind::FlowVideo => vec![
                NodePort::input("in_text", "T", PortType::Text),
                NodePort::input("in_start", "Start", PortType::Image),
                NodePort::input("in_end", "End", PortType::Image),
                NodePort::input("in_video", "Vid", PortType::Video),
                NodePort::input("in_audio", "Aud", PortType::Audio),
                NodePort::output("out_video", "Vid", PortType::Video),
            ],
            NodeKind::ImageUpscaler => vec![
                NodePort::input("in_image", "Img", PortType::Image),
                NodePort::output("out_image", "Img", PortType::Image),
            ],
            NodeKind::ImageVariations => vec![
                NodePort::input("in_image", "Img", PortType::Image),
                NodePort::output("out_image", "Img", PortType::Image),
            ],
            NodeKind::StockMetadata => vec![
                NodePort::input("in_image", "Img", PortType::Image),
                NodePort::input("in_text", "Prompt", PortType::Text),
                NodePort::output("out_metadata", "CSV", PortType::Metadata),
            ],
            NodeKind::AutoDownload => {
                vec![NodePort::input("in_any", "File", PortType::Any)]
            }
        }
    }

    pub fn default_data(self) -> serde_json::Value {
        match self {
            NodeKind::ImageUpload => serde_json::json!({
                "imageUrl": "",
                "width": 0,
                "height": 0,
                "fileName": ""
            }),
            NodeKind::TabScrape => serde_json::json!({
                "tabUrl": "",
                "scraped": [],
                "selectedUrls": []
            }),
            NodeKind::TrendsRadar => serde_json::json!({
                "source": "adobe_stock",
                "query": "",
                "selectedTerms": [],
                "selectedThumbs": [],
                "items": []
            }),
            NodeKind::AssetsLibrary => serde_json::json!({
                "selectedUrls": [],
                "collection": "Brand Kit"
            }),
            NodeKind::PromptStudio => serde_json::json!({
                "stylePreset": "Auto",
                "positive": "",
                "negative": "plastic skin, waxy smoothing, blurry, watermark, deformed anatomy, extra fingers",
                "mode": "image"
            }),
            NodeKind::MagicExpander => serde_json::json!({
                "seed": "",
                "count": 6,
                "style": "Photorealistic Editorial",
                "variations": []
            }),
            NodeKind::TextNote => serde_json::json!({
                "text": ""
            }),
            NodeKind::ListSplitter => serde_json::json!({
                "fanOutMode": "parallel",
                "items": []
            }),
            NodeKind::FrameGroup => serde_json::json!({
                "label": "1. CAPTURE & INPUT",
                "height": 360.0
            }),
            NodeKind::CommentPin => serde_json::json!({
                "author": "Caelum",
                "timestamp": "",
                "body": "",
                "resolved": false
            }),
            NodeKind::FlowImage => serde_json::json!({
                "model": "Nano Banana 2.1",
                "aspectRatio": "4:5",
                "resolution": "2K",
                "thinking": "High",
                "batchSize": 4,
                "prompt": "",
                "negativePrompt": "",
                "referenceImages": []
            }),
            NodeKind::FlowVideo => serde_json::json!({
                "model": "Veo 3.1",
                "aspectRatio": "16:9",
                "duration": "10s",
                "resolution": "1080p",
                "sound": true,
                "prompt": ""
            }),
            NodeKind::ImageUpscaler => serde_json::json!({
                "scaleFactor": 4,
                "detailPass": "Micro-Grain",
                "splitPercent": 50
            }),
            NodeKind::ImageVariations => serde_json::json!({
                "mode": "Restyle",
                "denoiseStrength": 0.65
            }),
            NodeKind::StockMetadata => serde_json::json!({
                "title": "",
                "tags": [],
                "category": "Business & Lifestyle",
                "releases": ""
            }),
            NodeKind::AutoDownload => serde_json::json!({
                "autoSave": true,
                "exportFolder": "Caelum_Exports",
                "downloadedFiles": []
            }),
        }
    }
}

/// Port Compatibility Matrix per 02_caelum_nodes_catalog_capture_prompt_nodes.md.
pub fn is_port_compatible(source: PortType, target: PortType) -> bool {
    match (source, target) {
        (PortType::Any, _) | (_, PortType::Any) => true,
        (PortType::Image, PortType::Image) => true,
        (PortType::Text, PortType::Text) => true,
        (PortType::List, PortType::List) => true,
        (PortType::Video, PortType::Video) => true,
        (PortType::Audio, PortType::Audio) => true,
        (PortType::Metadata, PortType::Metadata) => true,
        // Cross-type: Auto-Download accepts image/video/metadata via Any, already covered above.
        _ => false,
    }
}

/// Returns every NodeKind that exposes at least one input port compatible with `source_port`.
pub fn compatible_nodes_for_output(source_port: PortType) -> Vec<NodeKind> {
    NodeKind::ALL
        .iter()
        .copied()
        .filter(|kind| {
            kind.ports()
                .into_iter()
                .any(|p| p.direction == PortDirection::In && is_port_compatible(source_port, p.port_type))
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeStatus {
    Idle,
    Running,
    Success,
    Error,
}

impl Default for NodeStatus {
    fn default() -> Self {
        NodeStatus::Idle
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CanvasNode {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: NodeKind,
    pub title: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub status: NodeStatus,
    pub data: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outputs: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_message: Option<String>,
}

impl Default for CanvasNode {
    fn default() -> Self {
        Self {
            id: String::new(),
            kind: NodeKind::TextNote,
            title: NodeKind::TextNote.title().to_string(),
            x: 0.0,
            y: 0.0,
            width: NodeKind::TextNote.default_width(),
            status: NodeStatus::Idle,
            data: NodeKind::TextNote.default_data(),
            outputs: None,
            status_message: None,
        }
    }
}

impl CanvasNode {
    pub fn new(id: impl Into<String>, kind: NodeKind, x: f64, y: f64) -> Self {
        Self {
            id: id.into(),
            kind,
            title: kind.title().to_string(),
            x,
            y,
            width: kind.default_width(),
            status: NodeStatus::Idle,
            data: kind.default_data(),
            outputs: None,
            status_message: None,
        }
    }

    pub fn ports(&self) -> Vec<NodePort> {
        self.kind.ports()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanvasEdge {
    pub id: String,
    pub source_node_id: String,
    pub source_port_id: String,
    pub target_node_id: String,
    pub target_port_id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WireStyle {
    Bezier,
    Palma,
}

impl Default for WireStyle {
    fn default() -> Self {
        WireStyle::Bezier
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CanvasTool {
    Select,
    Pan,
    CutWire,
    Frame,
    Comment,
}

impl Default for CanvasTool {
    fn default() -> Self {
        CanvasTool::Select
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Viewport {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
        }
    }
}

impl Viewport {
    pub fn clamped_zoom(z: f64) -> f64 {
        z.clamp(MIN_ZOOM, MAX_ZOOM)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkspacePage {
    pub id: String,
    pub name: String,
    pub nodes: Vec<CanvasNode>,
    pub edges: Vec<CanvasEdge>,
    pub viewport: Viewport,
}

impl Default for WorkspacePage {
    fn default() -> Self {
        Self {
            id: "page-1".to_string(),
            name: "Page 1".to_string(),
            nodes: Vec::new(),
            edges: Vec::new(),
            viewport: Viewport::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraphSnapshot {
    pub nodes: Vec<CanvasNode>,
    pub edges: Vec<CanvasEdge>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodesWorkspaceSettings {
    pub snap_to_grid: bool,
    pub wire_style: WireStyle,
    pub show_connections: bool,
    pub show_dot_grid: bool,
    pub show_port_labels: bool,
    pub auto_save: bool,
    pub export_folder: String,
    pub default_image_model: String,
    pub default_video_model: String,
    pub trends_source: String,
}

impl Default for NodesWorkspaceSettings {
    fn default() -> Self {
        Self {
            snap_to_grid: true,
            wire_style: WireStyle::Bezier,
            show_connections: true,
            show_dot_grid: true,
            show_port_labels: true,
            auto_save: true,
            export_folder: "Caelum_Exports".to_string(),
            default_image_model: "Nano Banana 2.1".to_string(),
            default_video_model: "Veo 3.1".to_string(),
            trends_source: "adobe_stock".to_string(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PersistedNodesWorkspace {
    pub pages: Vec<WorkspacePage>,
    pub active_page_id: String,
    pub settings: NodesWorkspaceSettings,
    pub saved_flows: Vec<SavedFlowTemplate>,
}

impl Default for PersistedNodesWorkspace {
    fn default() -> Self {
        let p1 = WorkspacePage::default();
        let active_page_id = p1.id.clone();
        Self {
            pages: vec![p1],
            active_page_id,
            settings: NodesWorkspaceSettings::default(),
            saved_flows: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedFlowTemplate {
    pub id: String,
    pub name: String,
    pub nodes: Vec<CanvasNode>,
    pub edges: Vec<CanvasEdge>,
    pub updated_at: String,
}

impl Default for SavedFlowTemplate {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: "Untitled Flow".to_string(),
            nodes: Vec::new(),
            edges: Vec::new(),
            updated_at: String::new(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct GraphStore {
    pub pages: RwSignal<Vec<WorkspacePage>>,
    pub active_page_id: RwSignal<String>,
    pub selected_node_ids: RwSignal<HashSet<String>>,
    pub active_tool: RwSignal<CanvasTool>,
    pub settings: RwSignal<NodesWorkspaceSettings>,
    pub saved_flows: RwSignal<Vec<SavedFlowTemplate>>,
    pub undo_stack: RwSignal<Vec<GraphSnapshot>>,
    pub redo_stack: RwSignal<Vec<GraphSnapshot>>,
    pub next_seq: RwSignal<u64>,
}

impl GraphStore {
    pub fn new() -> Self {
        let default_page = WorkspacePage::default();
        let active_id = default_page.id.clone();
        Self {
            pages: RwSignal::new(vec![default_page]),
            active_page_id: RwSignal::new(active_id),
            selected_node_ids: RwSignal::new(HashSet::new()),
            active_tool: RwSignal::new(CanvasTool::Select),
            settings: RwSignal::new(NodesWorkspaceSettings::default()),
            saved_flows: RwSignal::new(Vec::new()),
            undo_stack: RwSignal::new(Vec::new()),
            redo_stack: RwSignal::new(Vec::new()),
            next_seq: RwSignal::new(1),
        }
    }

    pub fn next_id(&self, prefix: &str) -> String {
        let mut seq = 1u64;
        self.next_seq.update(|n| {
            seq = *n;
            *n = n.saturating_add(1);
        });
        format!("{prefix}-{seq}")
    }

    pub fn snap_coord(&self, v: f64) -> f64 {
        if self.settings.get_untracked().snap_to_grid {
            snap_to_grid(v)
        } else {
            v
        }
    }

    pub fn active_page(&self) -> WorkspacePage {
        let pid = self.active_page_id.get_untracked();
        self.pages
            .get_untracked()
            .into_iter()
            .find(|p| p.id == pid)
            .unwrap_or_default()
    }

    /// Reactive version of `active_edges` so `<For each=move || store.active_edges_reactive()>`
    /// subscribes to `pages` and `active_page_id` changes in Leptos.
    pub fn active_edges_reactive(&self) -> Vec<CanvasEdge> {
        let pid = self.active_page_id.get();
        self.pages
            .get()
            .into_iter()
            .find(|p| p.id == pid)
            .map(|p| p.edges)
            .unwrap_or_default()
    }

    pub fn active_nodes(&self) -> Vec<CanvasNode> {
        self.active_page().nodes
    }

    pub fn active_edges(&self) -> Vec<CanvasEdge> {
        self.active_page().edges
    }

    pub fn active_viewport(&self) -> Viewport {
        self.active_page().viewport
    }

    fn mutate_active_page<R>(&self, f: impl FnOnce(&mut WorkspacePage) -> R) -> Option<R> {
        let pid = self.active_page_id.get_untracked();
        let mut out = None;
        self.pages.update(|pages| {
            if let Some(page) = pages.iter_mut().find(|p| p.id == pid) {
                out = Some(f(page));
            } else if let Some(first) = pages.first_mut() {
                out = Some(f(first));
            }
        });
        out
    }

    /// Push current active page's nodes/edges onto the 50-step undo stack and clear redo stack.
    pub fn push_undo_snapshot(&self) {
        let page = self.active_page();
        let snap = GraphSnapshot {
            nodes: page.nodes,
            edges: page.edges,
        };
        self.undo_stack.update(|stack| {
            if stack.len() >= MAX_UNDO_STEPS {
                let excess = stack.len() + 1 - MAX_UNDO_STEPS;
                stack.drain(0..excess);
            }
            stack.push(snap);
        });
        self.redo_stack.set(Vec::new());
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.get_untracked().is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.get_untracked().is_empty()
    }

    pub fn undo(&self) -> bool {
        let prev = {
            let mut popped = None;
            self.undo_stack.update(|stack| {
                popped = stack.pop();
            });
            popped
        };
        let Some(snapshot) = prev else {
            return false;
        };

        let cur = self.active_page();
        let redo_entry = GraphSnapshot {
            nodes: cur.nodes,
            edges: cur.edges,
        };
        self.redo_stack.update(|stack| {
            if stack.len() >= MAX_UNDO_STEPS {
                let excess = stack.len() + 1 - MAX_UNDO_STEPS;
                stack.drain(0..excess);
            }
            stack.push(redo_entry);
        });

        self.mutate_active_page(|page| {
            page.nodes = snapshot.nodes;
            page.edges = snapshot.edges;
        });
        self.selected_node_ids.set(HashSet::new());
        true
    }

    pub fn redo(&self) -> bool {
        let next = {
            let mut popped = None;
            self.redo_stack.update(|stack| {
                popped = stack.pop();
            });
            popped
        };
        let Some(snapshot) = next else {
            return false;
        };

        let cur = self.active_page();
        let undo_entry = GraphSnapshot {
            nodes: cur.nodes,
            edges: cur.edges,
        };
        self.undo_stack.update(|stack| {
            if stack.len() >= MAX_UNDO_STEPS {
                let excess = stack.len() + 1 - MAX_UNDO_STEPS;
                stack.drain(0..excess);
            }
            stack.push(undo_entry);
        });

        self.mutate_active_page(|page| {
            page.nodes = snapshot.nodes;
            page.edges = snapshot.edges;
        });
        self.selected_node_ids.set(HashSet::new());
        true
    }

    pub fn add_node(&self, kind: NodeKind, x: f64, y: f64) -> CanvasNode {
        self.push_undo_snapshot();
        let id = self.next_id("node");
        let sx = self.snap_coord(x);
        let sy = self.snap_coord(y);
        let node = CanvasNode::new(id, kind, sx, sy);
        let cloned = node.clone();
        self.mutate_active_page(|page| {
            page.nodes.push(node);
        });
        cloned
    }

    pub fn move_node(&self, node_id: &str, x: f64, y: f64, record_undo: bool) {
        if record_undo {
            self.push_undo_snapshot();
        }
        let sx = self.snap_coord(x);
        let sy = self.snap_coord(y);
        self.mutate_active_page(|page| {
            if let Some(n) = page.nodes.iter_mut().find(|n| n.id == node_id) {
                n.x = sx;
                n.y = sy;
            }
        });
    }

    pub fn move_nodes_delta(&self, ids: &HashSet<String>, dx: f64, dy: f64, snap_final: bool) {
        self.mutate_active_page(|page| {
            for node in &mut page.nodes {
                if ids.contains(&node.id) {
                    let nx = node.x + dx;
                    let ny = node.y + dy;
                    if snap_final {
                        node.x = snap_to_grid(nx);
                        node.y = snap_to_grid(ny);
                    } else {
                        node.x = nx;
                        node.y = ny;
                    }
                }
            }
        });
    }

    pub fn update_node_data(&self, node_id: &str, patch: serde_json::Value) {
        self.mutate_active_page(|page| {
            if let Some(node) = page.nodes.iter_mut().find(|n| n.id == node_id) {
                if let (Some(dst), Some(src)) = (node.data.as_object_mut(), patch.as_object()) {
                    for (k, v) in src {
                        dst.insert(k.clone(), v.clone());
                    }
                } else {
                    node.data = patch;
                }
            }
        });
    }

    pub fn set_node_status(
        &self,
        node_id: &str,
        status: NodeStatus,
        message: Option<String>,
        outputs: Option<serde_json::Value>,
    ) {
        self.mutate_active_page(|page| {
            if let Some(node) = page.nodes.iter_mut().find(|n| n.id == node_id) {
                node.status = status;
                node.status_message = message;
                if let Some(out) = outputs {
                    node.outputs = Some(out);
                }
            }
        });
    }

    pub fn duplicate_node(&self, node_id: &str) -> Option<CanvasNode> {
        let orig = self
            .active_nodes()
            .into_iter()
            .find(|n| n.id == node_id)?;
        self.push_undo_snapshot();
        let new_id = self.next_id("node");
        let mut copy = orig;
        copy.id = new_id;
        copy.x = self.snap_coord(copy.x + GRID_SNAP_PX);
        copy.y = self.snap_coord(copy.y + GRID_SNAP_PX);
        copy.status = NodeStatus::Idle;
        copy.outputs = None;
        copy.status_message = None;
        let ret = copy.clone();
        self.mutate_active_page(|page| {
            page.nodes.push(copy);
        });
        Some(ret)
    }

    pub fn remove_node(&self, node_id: &str) -> bool {
        if !self.active_nodes().iter().any(|n| n.id == node_id) {
            return false;
        }
        self.push_undo_snapshot();
        self.mutate_active_page(|page| {
            page.nodes.retain(|n| n.id != node_id);
            page.edges
                .retain(|e| e.source_node_id != node_id && e.target_node_id != node_id);
        });
        self.selected_node_ids.update(|sel| {
            sel.remove(node_id);
        });
        true
    }

    pub fn disconnect_node_wires(&self, node_id: &str) -> usize {
        let before = self.active_edges().len();
        let has_edges = self
            .active_edges()
            .iter()
            .any(|e| e.source_node_id == node_id || e.target_node_id == node_id);
        if !has_edges {
            return 0;
        }
        self.push_undo_snapshot();
        self.mutate_active_page(|page| {
            page.edges
                .retain(|e| e.source_node_id != node_id && e.target_node_id != node_id);
        });
        let after = self.active_edges().len();
        before.saturating_sub(after)
    }

    pub fn add_edge(
        &self,
        source_node_id: &str,
        source_port_id: &str,
        target_node_id: &str,
        target_port_id: &str,
    ) -> Result<CanvasEdge, String> {
        if source_node_id == target_node_id {
            return Err("Cannot connect a node to itself".to_string());
        }
        let page = self.active_page();
        let src_node = page
            .nodes
            .iter()
            .find(|n| n.id == source_node_id)
            .ok_or_else(|| "Source node not found".to_string())?;
        let dst_node = page
            .nodes
            .iter()
            .find(|n| n.id == target_node_id)
            .ok_or_else(|| "Target node not found".to_string())?;

        let src_port = src_node
            .ports()
            .into_iter()
            .find(|p| p.id == source_port_id && p.direction == PortDirection::Out)
            .ok_or_else(|| "Source output port not found".to_string())?;
        let dst_port = dst_node
            .ports()
            .into_iter()
            .find(|p| p.id == target_port_id && p.direction == PortDirection::In)
            .ok_or_else(|| "Target input port not found".to_string())?;

        if !is_port_compatible(src_port.port_type, dst_port.port_type) {
            return Err(format!(
                "Incompatible ports: {} -> {}",
                src_port.port_type.label(),
                dst_port.port_type.label()
            ));
        }

        if would_create_cycle(&page.nodes, &page.edges, source_node_id, target_node_id) {
            return Err("Connection would create a cycle in the DAG".to_string());
        }

        let already_exists = page.edges.iter().any(|e| {
            e.source_node_id == source_node_id
                && e.source_port_id == source_port_id
                && e.target_node_id == target_node_id
                && e.target_port_id == target_port_id
        });
        if already_exists {
            return Err("Wire already exists".to_string());
        }

        self.push_undo_snapshot();
        let edge = CanvasEdge {
            id: self.next_id("edge"),
            source_node_id: source_node_id.to_string(),
            source_port_id: source_port_id.to_string(),
            target_node_id: target_node_id.to_string(),
            target_port_id: target_port_id.to_string(),
        };
        let ret = edge.clone();
        self.mutate_active_page(|p| {
            // Single-wire replacement on specific input ports (except multi-input refs/any)
            if !matches!(dst_port.port_type, PortType::Image | PortType::Any) {
                p.edges
                    .retain(|e| !(e.target_node_id == target_node_id && e.target_port_id == target_port_id));
            }
            p.edges.push(edge);
        });
        Ok(ret)
    }

    pub fn remove_edge(&self, edge_id: &str) -> bool {
        if !self.active_edges().iter().any(|e| e.id == edge_id) {
            return false;
        }
        self.push_undo_snapshot();
        self.mutate_active_page(|page| {
            page.edges.retain(|e| e.id != edge_id);
        });
        true
    }

    pub fn set_viewport(&self, x: f64, y: f64, zoom: f64) {
        let clamped = Viewport::clamped_zoom(zoom);
        self.mutate_active_page(|page| {
            page.viewport = Viewport {
                x,
                y,
                zoom: clamped,
            };
        });
    }

    pub fn add_page(&self, name: Option<String>) -> WorkspacePage {
        let count = self.pages.get_untracked().len() + 1;
        let id = self.next_id("page");
        let page = WorkspacePage {
            id: id.clone(),
            name: name.unwrap_or_else(|| format!("Page {count}")),
            nodes: Vec::new(),
            edges: Vec::new(),
            viewport: Viewport::default(),
        };
        let cloned = page.clone();
        self.pages.update(|list| list.push(page));
        self.switch_page(&id);
        cloned
    }

    pub fn switch_page(&self, page_id: &str) -> bool {
        let exists = self.pages.get_untracked().iter().any(|p| p.id == page_id);
        if !exists {
            return false;
        }
        self.active_page_id.set(page_id.to_string());
        self.selected_node_ids.set(HashSet::new());
        self.undo_stack.set(Vec::new());
        self.redo_stack.set(Vec::new());
        true
    }

    pub fn rename_page(&self, page_id: &str, new_name: impl Into<String>) {
        let clean = new_name.into();
        self.pages.update(|pages| {
            if let Some(p) = pages.iter_mut().find(|p| p.id == page_id) {
                p.name = clean;
            }
        });
    }

    pub fn remove_page(&self, page_id: &str) -> bool {
        if self.pages.get_untracked().len() <= 1 {
            return false;
        }
        let mut fallback_id = None;
        self.pages.update(|pages| {
            pages.retain(|p| p.id != page_id);
            fallback_id = pages.first().map(|p| p.id.clone());
        });
        if self.active_page_id.get_untracked() == page_id {
            if let Some(next_id) = fallback_id {
                self.switch_page(&next_id);
            }
        }
        true
    }

    /// Layered DAG auto-layout (24px grid-aligned) for "Tidy up / Auto-layout".
    pub fn auto_layout_active_page(&self) {
        let page = self.active_page();
        if page.nodes.is_empty() {
            return;
        }
        self.push_undo_snapshot();
        let positions = compute_layered_layout(&page.nodes, &page.edges);

        // Compute bounding dimensions for any FrameGroup that encloses children
        let mut frame_bounds: HashMap<String, (f64, f64)> = HashMap::new();
        for frame in page.nodes.iter().filter(|n| n.kind == NodeKind::FrameGroup) {
            let fh = frame
                .data
                .get("height")
                .and_then(|v| v.as_f64())
                .unwrap_or(360.0)
                .max(180.0);
            let mut max_rx = 0.0_f64;
            let mut max_by = 0.0_f64;
            let mut has_children = false;
            if let Some(&(fx, fy)) = positions.get(&frame.id) {
                for child in page.nodes.iter().filter(|n| {
                    n.id != frame.id
                        && n.kind != NodeKind::FrameGroup
                        && n.x >= frame.x
                        && n.x <= frame.x + frame.width
                        && n.y >= frame.y
                        && n.y <= frame.y + fh
                }) {
                    if let Some(&(cx, cy)) = positions.get(&child.id) {
                        has_children = true;
                        max_rx = max_rx.max(cx + child.width - fx + 24.0);
                        max_by = max_by.max(cy + 216.0 - fy + 24.0);
                    }
                }
                if has_children {
                    frame_bounds.insert(
                        frame.id.clone(),
                        (snap_to_grid(max_rx).max(296.0), snap_to_grid(max_by).max(180.0)),
                    );
                }
            }
        }

        self.mutate_active_page(|p| {
            for node in &mut p.nodes {
                if let Some((nx, ny)) = positions.get(&node.id) {
                    node.x = *nx;
                    node.y = *ny;
                }
                if let Some((fw, fh)) = frame_bounds.get(&node.id) {
                    node.width = *fw;
                    if let Some(obj) = node.data.as_object_mut() {
                        obj.insert("height".to_string(), serde_json::json!(*fh));
                    }
                }
            }
        });
    }

    pub fn spawn_images_in_frame(
        &self,
        frame_title: &str,
        items: Vec<(String, String)>,
        origin_x: f64,
        origin_y: f64,
    ) -> CanvasNode {
        self.push_undo_snapshot();
        let card_w = 248.0;
        let gap = 24.0;
        let est_card_h = 216.0;
        let pad_x = 24.0;
        let pad_top = 56.0;
        let pad_bot = 24.0;

        let cols = if items.len() > 9 { 4usize } else { 3usize };
        let rows = if items.is_empty() {
            1usize
        } else {
            (items.len() + cols - 1) / cols
        };
        let fx = snap_to_grid(origin_x);
        let fy = snap_to_grid(origin_y);
        let frame_w = snap_to_grid(pad_x * 2.0 + cols as f64 * card_w + (cols.saturating_sub(1)) as f64 * gap);
        let frame_h = snap_to_grid(
            pad_top + pad_bot + rows as f64 * est_card_h + (rows.saturating_sub(1)) as f64 * gap,
        )
        .max(180.0);

        let frame_id = self.next_id("node");
        let mut frame = CanvasNode::new(frame_id, NodeKind::FrameGroup, fx, fy);
        frame.width = frame_w;
        frame.data = serde_json::json!({
            "label": frame_title,
            "height": frame_h,
        });
        let frame_ret = frame.clone();

        let mut spawned: Vec<CanvasNode> = Vec::with_capacity(1 + items.len());
        spawned.push(frame);

        for (idx, (image_url, label)) in items.into_iter().enumerate() {
            let col = idx % cols;
            let row = idx / cols;
            let nx = snap_to_grid(fx + pad_x + col as f64 * (card_w + gap));
            let ny = snap_to_grid(fy + pad_top + row as f64 * (est_card_h + gap));
            let nid = self.next_id("node");
            let mut img_node = CanvasNode::new(nid, NodeKind::ImageUpload, nx, ny);
            img_node.status = NodeStatus::Success;
            img_node.status_message = Some("1 image ready".to_string());
            img_node.data = serde_json::json!({
                "imageUrl": image_url,
                "width": 0,
                "height": 0,
                "fileName": label,
            });
            img_node.outputs = Some(serde_json::json!({
                "out_image": image_url,
            }));
            spawned.push(img_node);
        }

        self.mutate_active_page(|page| {
            page.nodes.extend(spawned);
        });
        frame_ret
    }

    pub fn tidy_frame_children(&self, frame_id: &str) {
        let page = self.active_page();
        let Some(frame) = page.nodes.iter().find(|n| n.id == frame_id && n.kind == NodeKind::FrameGroup) else {
            return;
        };
        let fx = frame.x;
        let fy = frame.y;
        let fw = frame.width;
        let fh = frame
            .data
            .get("height")
            .and_then(|v| v.as_f64())
            .unwrap_or(360.0)
            .max(180.0);

        let mut child_ids: Vec<(String, f64, f64, f64)> = page
            .nodes
            .iter()
            .filter(|n| {
                n.id != frame_id
                    && n.kind != NodeKind::FrameGroup
                    && n.x >= fx
                    && n.x <= fx + fw
                    && n.y >= fy
                    && n.y <= fy + fh
            })
            .map(|n| (n.id.clone(), n.x, n.y, n.width))
            .collect();

        if child_ids.is_empty() {
            return;
        }
        self.push_undo_snapshot();

        child_ids.sort_by(|a, b| a.2.total_cmp(&b.2).then_with(|| a.1.total_cmp(&b.1)).then_with(|| a.0.cmp(&b.0)));

        let cols = if child_ids.len() > 9 { 4usize } else { 3usize };
        let rows = (child_ids.len() + cols - 1) / cols;
        let cell_w = child_ids.iter().map(|c| c.3).fold(248.0_f64, f64::max);
        let gap = 24.0;
        let est_card_h = 216.0;
        let pad_x = 24.0;
        let pad_top = 56.0;
        let pad_bot = 24.0;

        let new_fw = snap_to_grid(pad_x * 2.0 + cols as f64 * cell_w + (cols.saturating_sub(1)) as f64 * gap);
        let new_fh = snap_to_grid(
            pad_top + pad_bot + rows as f64 * est_card_h + (rows.saturating_sub(1)) as f64 * gap,
        )
        .max(180.0);

        let mut pos_map: HashMap<String, (f64, f64)> = HashMap::with_capacity(child_ids.len());
        for (idx, (cid, _, _, _)) in child_ids.into_iter().enumerate() {
            let col = idx % cols;
            let row = idx / cols;
            let nx = snap_to_grid(fx + pad_x + col as f64 * (cell_w + gap));
            let ny = snap_to_grid(fy + pad_top + row as f64 * (est_card_h + gap));
            pos_map.insert(cid, (nx, ny));
        }

        self.mutate_active_page(|p| {
            for node in &mut p.nodes {
                if node.id == frame_id {
                    node.width = new_fw;
                    if let Some(obj) = node.data.as_object_mut() {
                        obj.insert("height".to_string(), serde_json::json!(new_fh));
                    } else {
                        node.data = serde_json::json!({ "height": new_fh });
                    }
                } else if let Some((nx, ny)) = pos_map.get(&node.id) {
                    node.x = *nx;
                    node.y = *ny;
                }
            }
        });
    }

    pub fn export_active_page_json(&self) -> Result<String, String> {
        let page = self.active_page();
        serde_json::to_string_pretty(&page).map_err(|e| e.to_string())
    }

    pub fn import_page_json(&self, raw_json: &str) -> Result<WorkspacePage, String> {
        let mut imported: WorkspacePage =
            serde_json::from_str(raw_json).map_err(|e| format!("Invalid flow JSON: {e}"))?;
        if imported.id.trim().is_empty()
            || self
                .pages
                .get_untracked()
                .iter()
                .any(|p| p.id == imported.id)
        {
            imported.id = self.next_id("page");
        }
        if imported.name.trim().is_empty() {
            imported.name = format!("Imported {}", self.pages.get_untracked().len() + 1);
        }
        imported.viewport.zoom = Viewport::clamped_zoom(imported.viewport.zoom);
        let ret = imported.clone();
        let new_id = imported.id.clone();
        self.pages.update(|list| list.push(imported));
        self.switch_page(&new_id);
        Ok(ret)
    }

    pub fn to_persisted(&self) -> PersistedNodesWorkspace {
        PersistedNodesWorkspace {
            pages: self.pages.get_untracked(),
            active_page_id: self.active_page_id.get_untracked(),
            settings: self.settings.get_untracked(),
            saved_flows: self.saved_flows.get_untracked(),
        }
    }

    pub fn apply_persisted(&self, persisted: PersistedNodesWorkspace) {
        let pages = if persisted.pages.is_empty() {
            vec![WorkspacePage::default()]
        } else {
            persisted.pages
        };
        let active_id = if pages.iter().any(|p| p.id == persisted.active_page_id) {
            persisted.active_page_id
        } else {
            pages[0].id.clone()
        };

        let mut max_seq = 1u64;
        for p in &pages {
            max_seq = max_seq.max(extract_numeric_suffix(&p.id) + 1);
            for n in &p.nodes {
                max_seq = max_seq.max(extract_numeric_suffix(&n.id) + 1);
            }
            for e in &p.edges {
                max_seq = max_seq.max(extract_numeric_suffix(&e.id) + 1);
            }
        }

        self.pages.set(pages);
        self.active_page_id.set(active_id);
        self.settings.set(persisted.settings);
        self.saved_flows.set(persisted.saved_flows);
        self.next_seq.set(max_seq);
        self.selected_node_ids.set(HashSet::new());
        self.undo_stack.set(Vec::new());
        self.redo_stack.set(Vec::new());
    }

    pub fn persist_to_storage(&self) {
        let payload = serde_json::json!({
            NODES_WORKSPACE_STORAGE_KEY: self.to_persisted()
        });
        if let Ok(json_str) = serde_json::to_string(&payload) {
            spawn_local(async move {
                let _ = storage_set(&json_str).await;
            });
        }
    }
}

pub fn snap_to_grid(v: f64) -> f64 {
    (v / GRID_SNAP_PX).round() * GRID_SNAP_PX
}

fn extract_numeric_suffix(id: &str) -> u64 {
    id.rsplit('-')
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0)
}

/// Check if adding edge `source -> target` introduces a cycle via DFS reachability from `target` to `source`.
pub fn would_create_cycle(
    nodes: &[CanvasNode],
    edges: &[CanvasEdge],
    source_node_id: &str,
    target_node_id: &str,
) -> bool {
    if source_node_id == target_node_id {
        return true;
    }
    let known: HashSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    if !known.contains(source_node_id) || !known.contains(target_node_id) {
        return false;
    }

    let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
    for e in edges {
        adj.entry(e.source_node_id.as_str())
            .or_default()
            .push(e.target_node_id.as_str());
    }

    let mut stack = vec![target_node_id];
    let mut visited = HashSet::new();
    while let Some(cur) = stack.pop() {
        if cur == source_node_id {
            return true;
        }
        if visited.insert(cur) {
            if let Some(nexts) = adj.get(cur) {
                for &nxt in nexts {
                    stack.push(nxt);
                }
            }
        }
    }
    false
}

/// Compute topological layers on 24px grid for Tidy Up / Auto-Layout.
pub fn compute_layered_layout(
    nodes: &[CanvasNode],
    edges: &[CanvasEdge],
) -> HashMap<String, (f64, f64)> {
    let layout_nodes: Vec<&CanvasNode> = nodes
        .iter()
        .filter(|n| n.kind != NodeKind::FrameGroup)
        .collect();
    let frames: Vec<&CanvasNode> = nodes
        .iter()
        .filter(|n| n.kind == NodeKind::FrameGroup)
        .collect();

    let mut layer: HashMap<&str, usize> = HashMap::new();
    let mut in_deg: HashMap<&str, usize> = HashMap::new();
    let mut out_adj: HashMap<&str, Vec<&str>> = HashMap::new();

    for n in &layout_nodes {
        in_deg.insert(n.id.as_str(), 0);
        layer.insert(n.id.as_str(), 0);
    }
    for e in edges {
        if in_deg.contains_key(e.source_node_id.as_str())
            && in_deg.contains_key(e.target_node_id.as_str())
        {
            out_adj
                .entry(e.source_node_id.as_str())
                .or_default()
                .push(e.target_node_id.as_str());
            *in_deg.entry(e.target_node_id.as_str()).or_insert(0) += 1;
        }
    }

    let mut queue: std::collections::VecDeque<&str> = layout_nodes
        .iter()
        .map(|n| n.id.as_str())
        .filter(|id| in_deg.get(id).copied().unwrap_or(0) == 0)
        .collect();

    while let Some(u) = queue.pop_front() {
        let u_layer = layer.get(u).copied().unwrap_or(0);
        if let Some(neighbors) = out_adj.get(u) {
            for &v in neighbors {
                let entry = layer.entry(v).or_insert(0);
                if *entry < u_layer + 1 {
                    *entry = u_layer + 1;
                }
                if let Some(d) = in_deg.get_mut(v) {
                    *d = d.saturating_sub(1);
                    if *d == 0 {
                        queue.push_back(v);
                    }
                }
            }
        }
    }

    let mut by_layer: HashMap<usize, Vec<&CanvasNode>> = HashMap::new();
    for n in &layout_nodes {
        let l = layer.get(n.id.as_str()).copied().unwrap_or(0);
        by_layer.entry(l).or_default().push(n);
    }

    let mut result = HashMap::new();
    let mut col_x = 48.0;
    let mut max_bottom = 48.0_f64;
    let mut layer_keys: Vec<usize> = by_layer.keys().copied().collect();
    layer_keys.sort_unstable();

    for l in layer_keys {
        let mut col_nodes = by_layer.remove(&l).unwrap_or_default();
        col_nodes.sort_by(|a, b| a.y.total_cmp(&b.y).then_with(|| a.id.cmp(&b.id)));
        let max_width = col_nodes
            .iter()
            .map(|n| n.width)
            .fold(248.0_f64, f64::max);
        let mut row_y = 48.0;
        for n in col_nodes {
            let nx = snap_to_grid(col_x);
            let ny = snap_to_grid(row_y);
            result.insert(n.id.clone(), (nx, ny));
            row_y += 240.0;
            max_bottom = max_bottom.max(ny + 216.0);
        }
        col_x = snap_to_grid(col_x + max_width + 96.0);
    }

    // Wrap FrameGroups around their children's new positions, or place below DAG if empty.
    let mut empty_frame_y = snap_to_grid(if layout_nodes.is_empty() { 48.0 } else { max_bottom + 72.0 });
    for frame in frames {
        let fh = frame
            .data
            .get("height")
            .and_then(|v| v.as_f64())
            .unwrap_or(360.0)
            .max(180.0);
        let child_bounds: Vec<(f64, f64)> = layout_nodes
            .iter()
            .filter(|n| {
                n.x >= frame.x
                    && n.x <= frame.x + frame.width
                    && n.y >= frame.y
                    && n.y <= frame.y + fh
            })
            .filter_map(|n| result.get(&n.id).copied())
            .collect();
        if let Some(&(first_x, first_y)) = child_bounds.first() {
            let (mut min_x, mut min_y) = (first_x, first_y);
            for &(cx, cy) in &child_bounds[1..] {
                min_x = min_x.min(cx);
                min_y = min_y.min(cy);
            }
            result.insert(
                frame.id.clone(),
                (snap_to_grid((min_x - 24.0).max(24.0)), snap_to_grid((min_y - 48.0).max(24.0))),
            );
        } else {
            result.insert(frame.id.clone(), (48.0, empty_frame_y));
            empty_frame_y = snap_to_grid(empty_frame_y + fh + 48.0);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_16_node_kinds_have_valid_metadata() {
        assert_eq!(NodeKind::ALL.len(), 16);
        for kind in NodeKind::ALL {
            assert!(!kind.title().is_empty());
            assert!(!kind.category().is_empty());
            assert!(kind.default_width() >= 240.0);
        }
    }

    #[test]
    fn port_compatibility_matrix_matches_spec() {
        assert!(is_port_compatible(PortType::Image, PortType::Image));
        assert!(is_port_compatible(PortType::Text, PortType::Text));
        assert!(is_port_compatible(PortType::List, PortType::List));
        assert!(is_port_compatible(PortType::Image, PortType::Any));
        assert!(is_port_compatible(PortType::Video, PortType::Any));
        assert!(is_port_compatible(PortType::Metadata, PortType::Any));
        assert!(!is_port_compatible(PortType::Image, PortType::Text));
        assert!(!is_port_compatible(PortType::Audio, PortType::Video));

        let image_targets = compatible_nodes_for_output(PortType::Image);
        assert!(image_targets.contains(&NodeKind::PromptStudio));
        assert!(image_targets.contains(&NodeKind::FlowImage));
        assert!(image_targets.contains(&NodeKind::FlowVideo));
        assert!(image_targets.contains(&NodeKind::ImageUpscaler));
        assert!(image_targets.contains(&NodeKind::ImageVariations));
        assert!(image_targets.contains(&NodeKind::StockMetadata));
        assert!(image_targets.contains(&NodeKind::AutoDownload));
        assert!(!image_targets.contains(&NodeKind::MagicExpander));
    }

    #[test]
    fn undo_redo_caps_at_50_steps_and_restores_graph() {
        let store = GraphStore::new();
        for i in 0..60 {
            store.add_node(NodeKind::TextNote, (i as f64) * 24.0, 0.0);
        }
        assert_eq!(store.active_nodes().len(), 60);
        assert_eq!(store.undo_stack.get_untracked().len(), MAX_UNDO_STEPS);

        for _ in 0..MAX_UNDO_STEPS {
            assert!(store.undo());
        }
        assert!(!store.undo());
        assert_eq!(store.active_nodes().len(), 10);

        assert!(store.redo());
        assert_eq!(store.active_nodes().len(), 11);
    }

    #[test]
    fn cycle_detection_blocks_self_and_back_edges() {
        let n1 = CanvasNode::new("n1", NodeKind::TextNote, 0.0, 0.0);
        let n2 = CanvasNode::new("n2", NodeKind::PromptStudio, 300.0, 0.0);
        let n3 = CanvasNode::new("n3", NodeKind::FlowImage, 600.0, 0.0);
        let edges = vec![
            CanvasEdge {
                id: "e1".to_string(),
                source_node_id: "n1".to_string(),
                source_port_id: "out_text".to_string(),
                target_node_id: "n2".to_string(),
                target_port_id: "in_text".to_string(),
            },
            CanvasEdge {
                id: "e2".to_string(),
                source_node_id: "n2".to_string(),
                source_port_id: "out_text".to_string(),
                target_node_id: "n3".to_string(),
                target_port_id: "in_text".to_string(),
            },
        ];
        assert!(would_create_cycle(&[n1.clone(), n2.clone(), n3.clone()], &edges, "n3", "n1"));
        assert!(would_create_cycle(&[n1.clone(), n2.clone(), n3.clone()], &edges, "n2", "n2"));
        assert!(!would_create_cycle(&[n1, n2, n3], &edges, "n1", "n3"));
    }

    #[test]
    fn multi_page_isolation_and_json_roundtrip() {
        let store = GraphStore::new();
        let n1 = store.add_node(NodeKind::ImageUpload, 25.0, 49.0);
        assert_eq!(n1.x, 24.0);
        assert_eq!(n1.y, 48.0);

        let p2 = store.add_page(Some("Variant B".to_string()));
        assert_eq!(store.active_nodes().len(), 0);
        store.add_node(NodeKind::FlowVideo, 100.0, 100.0);
        assert_eq!(store.active_nodes().len(), 1);

        assert!(store.switch_page("page-1"));
        assert_eq!(store.active_nodes().len(), 1);
        assert_eq!(store.active_nodes()[0].kind, NodeKind::ImageUpload);

        let json = store.export_active_page_json().expect("json export");
        let imported = store.import_page_json(&json).expect("json import");
        assert_ne!(imported.id, "page-1");
        assert_eq!(imported.nodes.len(), 1);
        assert!(store.switch_page(&p2.id));
        assert_eq!(store.active_nodes()[0].kind, NodeKind::FlowVideo);
    }

    #[test]
    fn spawn_images_in_frame_and_tidy_frame_children_work() {
        let store = GraphStore::new();
        let items: Vec<(String, String)> = (0..10)
            .map(|i| (format!("https://img.test/{i}.jpg"), format!("shot_{i}.jpg")))
            .collect();
        let frame = store.spawn_images_in_frame("Ref Board", items, 25.0, 49.0);
        assert_eq!(frame.kind, NodeKind::FrameGroup);
        assert_eq!(frame.x, 24.0);
        assert_eq!(frame.y, 48.0);
        // 10 items -> 4 cols, 3 rows; width = 24*2 + 4*248 + 3*24 = 1112 -> snap 1104
        assert_eq!(frame.width, 1104.0);
        assert_eq!(frame.data["height"].as_f64(), Some(768.0));

        let nodes = store.active_nodes();
        assert_eq!(nodes.len(), 11);
        let children: Vec<&CanvasNode> = nodes
            .iter()
            .filter(|n| n.kind == NodeKind::ImageUpload)
            .collect();
        assert_eq!(children.len(), 10);
        assert_eq!(children[0].status, NodeStatus::Success);
        assert_eq!(children[0].data["imageUrl"].as_str(), Some("https://img.test/0.jpg"));
        assert_eq!(children[0].data["fileName"].as_str(), Some("shot_0.jpg"));
        assert_eq!(
            children[0].outputs.as_ref().and_then(|o| o["out_image"].as_str()),
            Some("https://img.test/0.jpg")
        );

        // Move one child inside frame off-grid and tidy
        let cid = children[0].id.clone();
        store.move_node(&cid, 120.0, 200.0, false);
        store.tidy_frame_children(&frame.id);
        let tidied = store
            .active_nodes()
            .into_iter()
            .find(|n| n.id == cid)
            .expect("child exists");
        assert_eq!(tidied.x % GRID_SNAP_PX, 0.0);
        assert_eq!(tidied.y % GRID_SNAP_PX, 0.0);

        // Undo reverts tidy_frame_children, then reverts spawn_images_in_frame
        assert!(store.undo());
        assert!(store.undo());
        assert_eq!(store.active_nodes().len(), 0);
    }

    #[test]
    fn compute_layered_layout_excludes_frame_from_layer_zero_overlap() {
        let mut frame = CanvasNode::new("frame-1", NodeKind::FrameGroup, 0.0, 0.0);
        frame.width = 600.0;
        frame.data = serde_json::json!({ "label": "Group", "height": 400.0 });
        let n1 = CanvasNode::new("n1", NodeKind::ImageUpload, 24.0, 48.0);
        let n2 = CanvasNode::new("n2", NodeKind::PromptStudio, 400.0, 48.0);
        let empty_frame = CanvasNode::new("frame-empty", NodeKind::FrameGroup, 2000.0, 2000.0);
        let edges = vec![CanvasEdge {
            id: "e1".to_string(),
            source_node_id: "n1".to_string(),
            source_port_id: "out_image".to_string(),
            target_node_id: "n2".to_string(),
            target_port_id: "in_image".to_string(),
        }];

        let pos = compute_layered_layout(&[frame, empty_frame, n1, n2], &edges);
        let p_n1 = pos["n1"];
        let p_n2 = pos["n2"];
        let p_f1 = pos["frame-1"];
        let p_fe = pos["frame-empty"];

        // n1 in layer 0, n2 in layer 1
        assert!(p_n2.0 > p_n1.0);
        // frame-1 wraps its children (starts before/above n1, not stacked on top of n1 at (48, 48))
        assert!(p_f1.0 <= p_n1.0);
        assert!(p_f1.1 <= p_n1.1);
        assert_ne!(p_f1, p_n1);
        // empty frame placed below DAG nodes, not overlapping (48, 48)
        assert!(p_fe.1 > p_n1.1);
    }
}

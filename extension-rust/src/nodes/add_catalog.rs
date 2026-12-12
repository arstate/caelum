use leptos::prelude::*;

use super::graph_state::{
    compatible_nodes_for_output, is_port_compatible, snap_to_grid, GraphStore, NodeKind,
    PortDirection, PortType,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogCategory {
    All,
    Capture,
    Prompt,
    Image,
    Video,
    Utilities,
    Export,
}

impl CatalogCategory {
    pub const PILLS: [CatalogCategory; 7] = [
        CatalogCategory::All,
        CatalogCategory::Capture,
        CatalogCategory::Prompt,
        CatalogCategory::Image,
        CatalogCategory::Video,
        CatalogCategory::Utilities,
        CatalogCategory::Export,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CatalogCategory::All => "All",
            CatalogCategory::Capture => "Capture",
            CatalogCategory::Prompt => "Prompt",
            CatalogCategory::Image => "Image",
            CatalogCategory::Video => "Video",
            CatalogCategory::Utilities => "Utilities",
            CatalogCategory::Export => "Export",
        }
    }

    pub fn matches(self, kind: NodeKind) -> bool {
        match self {
            CatalogCategory::All => true,
            _ => kind.category() == self.label(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogGroup {
    CaptureAndMedia,
    Nodes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FullCatalogColumn {
    CaptureAndInput,
    PromptAndUtilities,
    FlowAndStockExport,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeCatalogEntry {
    pub kind: NodeKind,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub module_source: &'static str,
    pub description: &'static str,
    pub inputs_summary: &'static str,
    pub outputs_summary: &'static str,
    pub port_badge: &'static str,
    pub accent_hex: &'static str,
    pub icon_bg: &'static str,
    pub icon_border: &'static str,
    pub badge_text: Option<&'static str>,
    pub pinned: bool,
    pub group: CatalogGroup,
    pub full_col: FullCatalogColumn,
    pub search_aliases: &'static str,
}

pub const NODE_CATALOG: &[NodeCatalogEntry] = &[
    NodeCatalogEntry {
        kind: NodeKind::ImageUpload,
        title: "Image Upload",
        subtitle: "Local / Clipboard / Drag",
        module_source: "Capture · Local Media",
        description: "Upload local images via drag & drop, clipboard paste, or file picker to feed into prompts or Flow generators.",
        inputs_summary: "Local File / Paste",
        outputs_summary: "Image",
        port_badge: "OUT: Img",
        accent_hex: "#A1A1AA",
        icon_bg: "#252529",
        icon_border: "#343438",
        badge_text: None,
        pinned: false,
        group: CatalogGroup::CaptureAndMedia,
        full_col: FullCatalogColumn::CaptureAndInput,
        search_aliases: "image-upload upload drag drop paste local file",
    },
    NodeCatalogEntry {
        kind: NodeKind::TabScrape,
        title: "Tab Scrape",
        subtitle: "Active tab multi-thumb",
        module_source: "Capture · scrapeImages",
        description: "Scrapes high-res images from the active browser tab with a multi-thumbnail queue and All / Clear selection.",
        inputs_summary: "Active Browser Tab",
        outputs_summary: "Image Batch",
        port_badge: "OUT: Batch",
        accent_hex: "#38BDF8",
        icon_bg: "#182935",
        icon_border: "#343438",
        badge_text: None,
        pinned: false,
        group: CatalogGroup::CaptureAndMedia,
        full_col: FullCatalogColumn::CaptureAndInput,
        search_aliases: "tab-scrape scrapeImages browser active tab",
    },
    NodeCatalogEntry {
        kind: NodeKind::TrendsRadar,
        title: "Trends Radar",
        subtitle: "Adobe Stock / Shutterstock",
        module_source: "Capture · bg_trends.js",
        description: "Scrapes live commercial trends from Adobe Stock & Shutterstock. Outputs both prompt tags and visual reference thumbnails.",
        inputs_summary: "Keyword / Source",
        outputs_summary: "Text + Image",
        port_badge: "Txt + Img",
        accent_hex: "#FF7A1A",
        icon_bg: "#2A1D12",
        icon_border: "#FF7A1A",
        badge_text: Some("Live"),
        pinned: false,
        group: CatalogGroup::CaptureAndMedia,
        full_col: FullCatalogColumn::CaptureAndInput,
        search_aliases: "trends-radar bg_trends.js adobe stock shutterstock live",
    },
    NodeCatalogEntry {
        kind: NodeKind::AssetsLibrary,
        title: "Assets Library",
        subtitle: "Reusable project media",
        module_source: "Capture · Project Assets",
        description: "Browse and reuse previously uploaded or generated Caelum assets across any node pipeline.",
        inputs_summary: "Library Filter",
        outputs_summary: "Image",
        port_badge: "OUT: Img",
        accent_hex: "#A1A1AA",
        icon_bg: "#252529",
        icon_border: "#343438",
        badge_text: None,
        pinned: false,
        group: CatalogGroup::CaptureAndMedia,
        full_col: FullCatalogColumn::CaptureAndInput,
        search_aliases: "assets-library brand kit history saved assets",
    },
    NodeCatalogEntry {
        kind: NodeKind::FlowImage,
        title: "Google Flow Image",
        subtitle: "Nano Banana 2 · Imagen 3",
        module_source: "Image · bg_flow.js",
        description: "Runs Nano Banana 2 or Imagen 3 with multi-reference strips, aspect ratio control, 1K/2K output, and x1-x4 batching.",
        inputs_summary: "Text, Ref, List",
        outputs_summary: "Image (x1-x4)",
        port_badge: "Nano / Im3",
        accent_hex: "#60A5FA",
        icon_bg: "#1E2538",
        icon_border: "#3B82F6",
        badge_text: None,
        pinned: true,
        group: CatalogGroup::Nodes,
        full_col: FullCatalogColumn::FlowAndStockExport,
        search_aliases: "flow-image bg_flow.js nano banana imagen3 generator",
    },
    NodeCatalogEntry {
        kind: NodeKind::FlowVideo,
        title: "Google Flow Video",
        subtitle: "Veo 3.1 · Start/End Frame",
        module_source: "Video · Veo 3.1",
        description: "Generates AI video using Start Frame, End Frame, Reference Video, and Audio ports with duration and sound toggles.",
        inputs_summary: "Txt, Start, End, Aud",
        outputs_summary: "Video (MP4)",
        port_badge: "Veo 3.1",
        accent_hex: "#34D399",
        icon_bg: "#152B23",
        icon_border: "#10B981",
        badge_text: Some("New"),
        pinned: false,
        group: CatalogGroup::Nodes,
        full_col: FullCatalogColumn::FlowAndStockExport,
        search_aliases: "flow-video veo 3.1 bg_flow.js start end frame audio mp4",
    },
    NodeCatalogEntry {
        kind: NodeKind::PromptStudio,
        title: "Prompt Studio 8-Layer",
        subtitle: "Forensic POS + NEG + Style",
        module_source: "Prompt · Forensic Builder",
        description: "Structured 8-layer Positive & Negative prompt editor with Style Preset matching and one-click Enhance.",
        inputs_summary: "Image / Text",
        outputs_summary: "POS + NEG Prompt",
        port_badge: "POS + NEG",
        accent_hex: "#A78BFA",
        icon_bg: "#252035",
        icon_border: "#8B5CF6",
        badge_text: None,
        pinned: false,
        group: CatalogGroup::Nodes,
        full_col: FullCatalogColumn::PromptAndUtilities,
        search_aliases: "prompt-studio 8-layer forensic pos neg enhance preset",
    },
    NodeCatalogEntry {
        kind: NodeKind::MagicExpander,
        title: "Magic Batch Expander",
        subtitle: "1 idea -> 4-10 variations",
        module_source: "Prompt · Batch AI",
        description: "Transforms a single keyword or brief into 4-10 distinct forensic prompt variations ready for List fan-out.",
        inputs_summary: "Seed Idea / Text",
        outputs_summary: "List (Prompts)",
        port_badge: "OUT: List",
        accent_hex: "#C084FC",
        icon_bg: "#252035",
        icon_border: "#8B5CF6",
        badge_text: None,
        pinned: false,
        group: CatalogGroup::Nodes,
        full_col: FullCatalogColumn::PromptAndUtilities,
        search_aliases: "magic-expander magic batch variations llm seed",
    },
    NodeCatalogEntry {
        kind: NodeKind::TextNote,
        title: "Text / Note",
        subtitle: "Raw prompt or brief",
        module_source: "Prompt · Raw Snippet",
        description: "Lightweight plain-text node for raw prompts, brief notes, or reusable style snippets.",
        inputs_summary: "Optional Text",
        outputs_summary: "Text",
        port_badge: "OUT: Text",
        accent_hex: "#A78BFA",
        icon_bg: "#252529",
        icon_border: "#343438",
        badge_text: None,
        pinned: false,
        group: CatalogGroup::Nodes,
        full_col: FullCatalogColumn::PromptAndUtilities,
        search_aliases: "text-note note snippet brief prompt",
    },
    NodeCatalogEntry {
        kind: NodeKind::ListSplitter,
        title: "List Splitter",
        subtitle: "Batch array fan-out",
        module_source: "Utilities · Fan-Out",
        description: "Holds an array of prompts or tags from Magic or Trends and dispatches each item to connected Flow workers.",
        inputs_summary: "Array / List",
        outputs_summary: "Stream Items",
        port_badge: "Fan-Out",
        accent_hex: "#FBBF24",
        icon_bg: "#2B2514",
        icon_border: "#F59E0B",
        badge_text: None,
        pinned: false,
        group: CatalogGroup::Nodes,
        full_col: FullCatalogColumn::PromptAndUtilities,
        search_aliases: "list-splitter array fan-out parallel flow batch",
    },
    NodeCatalogEntry {
        kind: NodeKind::FrameGroup,
        title: "Frame / Group",
        subtitle: "Stage container (F)",
        module_source: "Utilities · Canvas Frame",
        description: "Dashed stage container that groups workflow steps and drags enclosed nodes together.",
        inputs_summary: "Canvas Region",
        outputs_summary: "Group Container",
        port_badge: "Frame",
        accent_hex: "#A1A1AA",
        icon_bg: "#252529",
        icon_border: "#343438",
        badge_text: None,
        pinned: false,
        group: CatalogGroup::Nodes,
        full_col: FullCatalogColumn::PromptAndUtilities,
        search_aliases: "frame-group group stage container f",
    },
    NodeCatalogEntry {
        kind: NodeKind::CommentPin,
        title: "Comment Pin",
        subtitle: "Canvas review note (C)",
        module_source: "Utilities · Annotation",
        description: "Collaboration note card with author, timestamp, and Resolve toggle.",
        inputs_summary: "Canvas Note",
        outputs_summary: "Resolved State",
        port_badge: "Pin",
        accent_hex: "#FF7A1A",
        icon_bg: "#2A1D12",
        icon_border: "#FF7A1A",
        badge_text: None,
        pinned: false,
        group: CatalogGroup::Nodes,
        full_col: FullCatalogColumn::PromptAndUtilities,
        search_aliases: "comment-pin comment note review resolve c",
    },
    NodeCatalogEntry {
        kind: NodeKind::ImageUpscaler,
        title: "Image Upscaler",
        subtitle: "2x / 4x UltraSharp · 4096px",
        module_source: "Image · UltraSharp",
        description: "Upscales Flow outputs 2x or 4x up to 4096x4096 with crisp micro-texture preservation.",
        inputs_summary: "Image",
        outputs_summary: "Hi-Res Image",
        port_badge: "2x / 4x",
        accent_hex: "#60A5FA",
        icon_bg: "#1E2538",
        icon_border: "#3B82F6",
        badge_text: None,
        pinned: false,
        group: CatalogGroup::Nodes,
        full_col: FullCatalogColumn::FlowAndStockExport,
        search_aliases: "image-upscaler ultrasharp 2x 4x 4096px",
    },
    NodeCatalogEntry {
        kind: NodeKind::ImageVariations,
        title: "Image Variations",
        subtitle: "Restyle & camera variants",
        module_source: "Image · Variation Pass",
        description: "Creates controlled restyle or camera variations from an existing image reference.",
        inputs_summary: "Image",
        outputs_summary: "Image Variants",
        port_badge: "Restyle",
        accent_hex: "#A78BFA",
        icon_bg: "#252035",
        icon_border: "#8B5CF6",
        badge_text: None,
        pinned: false,
        group: CatalogGroup::Nodes,
        full_col: FullCatalogColumn::FlowAndStockExport,
        search_aliases: "image-variations restyle variations edit",
    },
    NodeCatalogEntry {
        kind: NodeKind::StockMetadata,
        title: "Adobe Stock Metadata",
        subtitle: "Title + 35 Tags + CSV",
        module_source: "Export · Commercial",
        description: "Auto-generates commercial Stock Title, 12-35 ranked keywords, and category with Copy All & CSV export.",
        inputs_summary: "Image / Prompt",
        outputs_summary: "Title, Tags, CSV",
        port_badge: "CSV",
        accent_hex: "#FB7185",
        icon_bg: "#2D1A1E",
        icon_border: "#F43F5E",
        badge_text: None,
        pinned: false,
        group: CatalogGroup::Nodes,
        full_col: FullCatalogColumn::FlowAndStockExport,
        search_aliases: "stock-metadata adobe stock csv tags keywords",
    },
    NodeCatalogEntry {
        kind: NodeKind::AutoDownload,
        title: "Flow Queue & Download",
        subtitle: "Auto-save Caelum_Exports",
        module_source: "Export · Worker",
        description: "Monitors background Flow queue progress and auto-saves finished outputs to Downloads/Caelum_Exports/.",
        inputs_summary: "Image / Video / CSV",
        outputs_summary: "Saved Files",
        port_badge: "ZIP / DL",
        accent_hex: "#34D399",
        icon_bg: "#152B23",
        icon_border: "#10B981",
        badge_text: None,
        pinned: false,
        group: CatalogGroup::Nodes,
        full_col: FullCatalogColumn::FlowAndStockExport,
        search_aliases: "auto-download caelum_exports download queue save",
    },
];

pub fn catalog_entry(kind: NodeKind) -> &'static NodeCatalogEntry {
    NODE_CATALOG
        .iter()
        .find(|e| e.kind == kind)
        .unwrap_or(&NODE_CATALOG[0])
}

/// Fuzzy subsequence + substring score (None = no match).
pub fn fuzzy_match_score(query: &str, haystack: &str) -> Option<i32> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return Some(100);
    }
    let h = haystack.to_ascii_lowercase();
    if let Some(idx) = h.find(&q) {
        return Some(1000 - (idx as i32).min(500));
    }
    // Subsequence match
    let mut hi = h.chars();
    let mut score = 0i32;
    let mut streak = 0i32;
    for qc in q.chars().filter(|c| !c.is_whitespace()) {
        let mut matched = false;
        for hc in hi.by_ref() {
            if hc == qc {
                streak += 1;
                score += 10 + streak * 4;
                matched = true;
                break;
            } else {
                streak = 0;
            }
        }
        if !matched {
            return None;
        }
    }
    Some(score)
}

pub fn filter_catalog_entries(
    category: CatalogCategory,
    query: &str,
) -> Vec<&'static NodeCatalogEntry> {
    let mut scored: Vec<(i32, &'static NodeCatalogEntry)> = NODE_CATALOG
        .iter()
        .filter(|entry| category.matches(entry.kind))
        .filter_map(|entry| {
            let hay = format!(
                "{} {} {} {}",
                entry.title, entry.subtitle, entry.module_source, entry.search_aliases
            );
            fuzzy_match_score(query, &hay).map(|s| (s, entry))
        })
        .collect();
    if !query.trim().is_empty() {
        scored.sort_by(|a, b| b.0.cmp(&a.0));
    }
    scored.into_iter().map(|(_, e)| e).collect()
}

pub fn compatible_catalog_for_port(
    source_port_type: PortType,
    query: &str,
) -> Vec<(&'static NodeCatalogEntry, String)> {
    let compat_kinds = compatible_nodes_for_output(source_port_type);
    NODE_CATALOG
        .iter()
        .filter(|entry| compat_kinds.contains(&entry.kind))
        .filter_map(|entry| {
            let hay = format!("{} {} {}", entry.title, entry.subtitle, entry.search_aliases);
            fuzzy_match_score(query, &hay)?;
            let target_port = entry
                .kind
                .ports()
                .into_iter()
                .find(|p| p.direction == PortDirection::In && is_port_compatible(source_port_type, p.port_type))?;
            Some((entry, target_port.label))
        })
        .collect()
}

fn spawn_and_wire_node(
    store: &GraphStore,
    source_node_id: &str,
    source_port_id: &str,
    source_port_type: PortType,
    target_kind: NodeKind,
    drop_x: f64,
    drop_y: f64,
) -> Result<String, String> {
    let snap = store.settings.get_untracked().snap_to_grid;
    let nx = if snap { snap_to_grid(drop_x) } else { drop_x };
    let ny = if snap {
        snap_to_grid(drop_y - 42.0)
    } else {
        drop_y - 42.0
    };
    let target_port = target_kind
        .ports()
        .into_iter()
        .find(|p| p.direction == PortDirection::In && is_port_compatible(source_port_type, p.port_type))
        .ok_or_else(|| "No compatible input port on target node".to_string())?;
    let created = store.add_node(target_kind, nx, ny);
    store.add_edge(source_node_id, source_port_id, &created.id, &target_port.id)?;
    Ok(created.id)
}

#[component]
fn CatalogIcon(kind: NodeKind, accent: &'static str) -> impl IntoView {
    match kind {
        NodeKind::ImageUpload => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
                <polyline points="17 8 12 3 7 8"></polyline>
                <line x1="12" y1="3" x2="12" y2="15"></line>
            </svg>
        }.into_any(),
        NodeKind::TabScrape => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M3 7V5a2 2 0 0 1 2-2h2"></path>
                <path d="M17 3h2a2 2 0 0 1 2 2v2"></path>
                <path d="M21 17v2a2 2 0 0 1-2 2h-2"></path>
                <path d="M7 21H5a2 2 0 0 1-2-2v-2"></path>
                <circle cx="12" cy="12" r="3"></circle>
                <path d="m16 16-1.9-1.9"></path>
            </svg>
        }.into_any(),
        NodeKind::TrendsRadar => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <polyline points="22 7 13.5 15.5 8.5 10.5 2 17"></polyline>
                <polyline points="16 7 22 7 22 13"></polyline>
            </svg>
        }.into_any(),
        NodeKind::AssetsLibrary => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.93a2 2 0 0 1-1.66-.9l-.82-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13c0 1.1.9 2 2 2Z"></path>
            </svg>
        }.into_any(),
        NodeKind::FlowImage => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect width="18" height="18" x="3" y="3" rx="2" ry="2"></rect>
                <circle cx="9" cy="9" r="2"></circle>
                <path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"></path>
            </svg>
        }.into_any(),
        NodeKind::FlowVideo => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="m16 13 5.223 3.482a.5.5 0 0 0 .777-.416V7.87a.5.5 0 0 0-.752-.432L16 10.5"></path>
                <rect x="2" y="6" width="14" height="12" rx="2"></rect>
            </svg>
        }.into_any(),
        NodeKind::PromptStudio => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"></path>
            </svg>
        }.into_any(),
        NodeKind::MagicExpander => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="m21.64 3.64-1.28-1.28a1.21 1.21 0 0 0-1.72 0L2.36 18.64a1.21 1.21 0 0 0 0 1.72l1.28 1.28a1.2 1.2 0 0 0 1.72 0L21.64 5.36a1.2 1.2 0 0 0 0-1.72"></path>
                <path d="m14 7 3 3"></path>
            </svg>
        }.into_any(),
        NodeKind::TextNote => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <polyline points="4 7 4 4 20 4 20 7"></polyline>
                <line x1="9" x2="15" y1="20" y2="20"></line>
                <line x1="12" x2="12" y1="4" y2="20"></line>
            </svg>
        }.into_any(),
        NodeKind::ListSplitter => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <line x1="8" x2="21" y1="6" y2="6"></line>
                <line x1="8" x2="21" y1="12" y2="12"></line>
                <line x1="8" x2="21" y1="18" y2="18"></line>
                <line x1="3" x2="3.01" y1="6" y2="6"></line>
                <line x1="3" x2="3.01" y1="12" y2="12"></line>
                <line x1="3" x2="3.01" y1="18" y2="18"></line>
            </svg>
        }.into_any(),
        NodeKind::FrameGroup => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <line x1="22" x2="2" y1="6" y2="6"></line>
                <line x1="22" x2="2" y1="18" y2="18"></line>
                <line x1="6" x2="6" y1="2" y2="22"></line>
                <line x1="18" x2="18" y1="2" y2="22"></line>
            </svg>
        }.into_any(),
        NodeKind::CommentPin => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"></path>
            </svg>
        }.into_any(),
        NodeKind::ImageUpscaler => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <polyline points="15 3 21 3 21 9"></polyline>
                <polyline points="9 21 3 21 3 15"></polyline>
                <line x1="21" x2="14" y1="3" y2="10"></line>
                <line x1="3" x2="10" y1="21" y2="14"></line>
            </svg>
        }.into_any(),
        NodeKind::ImageVariations => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <polygon points="12 2 2 7 12 12 22 7 12 2"></polygon>
                <polyline points="2 17 12 22 22 17"></polyline>
                <polyline points="2 12 12 17 22 12"></polyline>
            </svg>
        }.into_any(),
        NodeKind::StockMetadata => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z"></path>
                <circle cx="7.5" cy="7.5" r=".5" fill=accent></circle>
            </svg>
        }.into_any(),
        NodeKind::AutoDownload => view! {
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke=accent stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
                <polyline points="7 10 12 15 17 10"></polyline>
                <line x1="12" x2="12" y1="15" y2="3"></line>
            </svg>
        }.into_any(),
    }
}

/// Left-docked 308px Add Node Popover with search, category pills, Capture & Media / Nodes sections,
/// 236px Hover Description Card attached to the right, keyboard navigation, and "See All" trigger.
#[component]
pub fn AddNodePopover(
    on_insert: Callback<NodeKind>,
    on_see_all: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let search_query = RwSignal::new(String::new());
    let active_cat = RwSignal::new(CatalogCategory::All);
    let hovered_kind = RwSignal::new(NodeKind::TrendsRadar);
    let active_index = RwSignal::new(0usize);
    let search_ref = NodeRef::<leptos::html::Input>::new();

    Effect::new(move |_| {
        if let Some(el) = search_ref.get() {
            let _ = el.focus();
        }
    });

    let filtered_list = Memo::new(move |_| {
        filter_catalog_entries(active_cat.get(), &search_query.get())
    });

    let on_keydown = move |ev: web_sys::KeyboardEvent| {
        let items = filtered_list.get_untracked();
        if items.is_empty() {
            if ev.key() == "Escape" {
                ev.prevent_default();
                on_close.run(());
            }
            return;
        }
        match ev.key().as_str() {
            "ArrowDown" => {
                ev.prevent_default();
                let next = (active_index.get_untracked() + 1) % items.len();
                active_index.set(next);
                hovered_kind.set(items[next].kind);
            }
            "ArrowUp" => {
                ev.prevent_default();
                let cur = active_index.get_untracked();
                let prev = if cur == 0 { items.len() - 1 } else { cur - 1 };
                active_index.set(prev);
                hovered_kind.set(items[prev].kind);
            }
            "Enter" => {
                ev.prevent_default();
                let idx = active_index.get_untracked().min(items.len() - 1);
                on_insert.run(items[idx].kind);
            }
            "Escape" => {
                ev.prevent_default();
                on_close.run(());
            }
            _ => {}
        }
    };

    view! {
        <div
            style="position:absolute;left:72px;top:24px;bottom:64px;display:flex;align-items:flex-start;gap:10px;z-index:45;pointer-events:none;"
            on:keydown=on_keydown
            on:mousedown=move |ev| ev.stop_propagation()
        >
            // ---- 308px LEFT-DOCKED ADD NODE POPOVER ----
            <section
                aria-label="Add Node Menu"
                style="width:308px;max-height:100%;background-color:#1A1A1C;border:1px solid #2D2D31;border-radius:14px;display:flex;flex-direction:column;overflow:hidden;pointer-events:auto;"
            >
                // Search & Category Pills Header
                <div style="padding:12px 12px 10px 12px;border-bottom:1px solid #27272B;background-color:#1A1A1C;">
                    <div style="position:relative;display:flex;align-items:center;">
                        <svg
                            width="14"
                            height="14"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="#94949E"
                            stroke-width="1.75"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            style="position:absolute;left:10px;pointer-events:none;"
                            aria-hidden="true"
                        >
                            <circle cx="11" cy="11" r="8"></circle>
                            <path d="m21 21-4.3-4.3"></path>
                        </svg>
                        <input
                            node_ref=search_ref
                            type="text"
                            placeholder="Search nodes, models, tools..."
                            style="width:100%;height:34px;padding:0 12px 0 32px;border-radius:10px;background-color:#242428;border:1px solid #323237;color:#F4F4F5;font-size:12px;outline:none;"
                            prop:value=move || search_query.get()
                            on:input=move |ev| {
                                search_query.set(event_target_value(&ev));
                                active_index.set(0);
                                let next_items = filter_catalog_entries(active_cat.get_untracked(), &event_target_value(&ev));
                                if let Some(first) = next_items.first() {
                                    hovered_kind.set(first.kind);
                                }
                            }
                        />
                    </div>

                    <div
                        class="add-node-cat-row"
                        style="display:flex;align-items:center;gap:5px;margin-top:10px;overflow-x:auto;padding-bottom:2px;"
                    >
                        {CatalogCategory::PILLS
                            .into_iter()
                            .map(|cat| {
                                view! {
                                    <button
                                        type="button"
                                        style=move || {
                                            if active_cat.get() == cat {
                                                "padding:4px 10px;border-radius:9999px;background-color:#F4F4F5;color:#141414;border:1px solid #F4F4F5;font-size:11px;font-weight:600;white-space:nowrap;cursor:pointer;flex-shrink:0;"
                                            } else {
                                                "padding:4px 10px;border-radius:9999px;background-color:#242428;color:#A1A1AA;border:1px solid #323237;font-size:11px;font-weight:500;white-space:nowrap;cursor:pointer;flex-shrink:0;"
                                            }
                                        }
                                        on:click=move |_| {
                                            active_cat.set(cat);
                                            active_index.set(0);
                                            let next_items = filter_catalog_entries(cat, &search_query.get_untracked());
                                            if let Some(first) = next_items.first() {
                                                hovered_kind.set(first.kind);
                                            }
                                        }
                                    >
                                        {cat.label()}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>

                // Scrollable Node List
                <div style="flex:1;overflow-y:auto;padding:10px;display:flex;flex-direction:column;gap:12px;">
                    {move || {
                        let items = filtered_list.get();
                        if items.is_empty() {
                            return view! {
                                <div style="padding:24px 12px;text-align:center;color:#94949E;font-size:11px;">
                                    "No matching Caelum nodes found."
                                </div>
                            }.into_any();
                        }

                        let capture_items: Vec<(usize, &'static NodeCatalogEntry)> = items
                            .iter()
                            .copied()
                            .enumerate()
                            .filter(|(_, e)| e.group == CatalogGroup::CaptureAndMedia)
                            .collect();
                        let node_items: Vec<(usize, &'static NodeCatalogEntry)> = items
                            .iter()
                            .copied()
                            .enumerate()
                            .filter(|(_, e)| e.group == CatalogGroup::Nodes)
                            .collect();

                        view! {
                            <div style="display:flex;flex-direction:column;gap:12px;">
                                {(!capture_items.is_empty()).then(|| view! {
                                    <div>
                                        <div style="display:flex;align-items:center;justify-content:space-between;padding:0 8px 6px 8px;">
                                            <span style="font-size:10px;font-weight:600;letter-spacing:0.06em;text-transform:uppercase;color:#94949E;">"Capture & Media"</span>
                                            <button
                                                type="button"
                                                style="background:none;border:none;padding:0;font-size:11px;color:#94949E;cursor:pointer;"
                                                on:click=move |_| on_see_all.run(())
                                            >
                                                "More"
                                            </button>
                                        </div>
                                        <div style="display:flex;flex-direction:column;gap:2px;">
                                            {capture_items.into_iter().map(|(idx, entry)| {
                                                let kind = entry.kind;
                                                view! {
                                                    <button
                                                        type="button"
                                                        style=move || {
                                                            let is_active = hovered_kind.get() == kind || active_index.get() == idx;
                                                            if is_active {
                                                                "width:100%;display:flex;align-items:center;justify-content:space-between;padding:7px 8px;border-radius:10px;background-color:#26262B;border:1px solid #3A3A40;text-align:left;cursor:pointer;"
                                                            } else {
                                                                "width:100%;display:flex;align-items:center;justify-content:space-between;padding:7px 8px;border-radius:10px;background-color:transparent;border:1px solid transparent;text-align:left;cursor:pointer;"
                                                            }
                                                        }
                                                        on:mouseenter=move |_| {
                                                            hovered_kind.set(kind);
                                                            active_index.set(idx);
                                                        }
                                                        on:click=move |_| on_insert.run(kind)
                                                    >
                                                        <div style="display:flex;align-items:center;gap:10px;min-width:0;">
                                                            <div style=format!(
                                                                "width:28px;height:28px;border-radius:8px;background-color:{};border:1px solid {};display:flex;align-items:center;justify-content:center;flex-shrink:0;",
                                                                entry.icon_bg, entry.icon_border
                                                            )>
                                                                <CatalogIcon kind=kind accent=entry.accent_hex />
                                                            </div>
                                                            <div style="min-width:0;">
                                                                <div style="font-size:12px;font-weight:500;color:#F4F4F5;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                                                                    {entry.title}
                                                                </div>
                                                                <div style="font-size:10px;color:#94949E;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                                                                    {entry.subtitle}
                                                                </div>
                                                            </div>
                                                        </div>
                                                        {entry.badge_text.map(|b| view! {
                                                            <span style="padding:2px 6px;border-radius:4px;background-color:#2A1D12;border:1px solid #FF7A1A;color:#FF7A1A;font-size:9px;font-weight:600;flex-shrink:0;">
                                                                {b}
                                                            </span>
                                                        })}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                })}

                                {(!node_items.is_empty()).then(|| view! {
                                    <div>
                                        <div style="display:flex;align-items:center;justify-content:space-between;padding:0 8px 6px 8px;">
                                            <span style="font-size:10px;font-weight:600;letter-spacing:0.06em;text-transform:uppercase;color:#94949E;">"Nodes"</span>
                                            <button
                                                type="button"
                                                style="background:none;border:none;padding:0;font-size:11px;color:#94949E;cursor:pointer;"
                                                on:click=move |_| on_see_all.run(())
                                            >
                                                "More"
                                            </button>
                                        </div>
                                        <div style="display:flex;flex-direction:column;gap:2px;">
                                            {node_items.into_iter().map(|(idx, entry)| {
                                                let kind = entry.kind;
                                                view! {
                                                    <button
                                                        type="button"
                                                        style=move || {
                                                            let is_active = hovered_kind.get() == kind || active_index.get() == idx;
                                                            if is_active {
                                                                "width:100%;display:flex;align-items:center;justify-content:space-between;padding:7px 8px;border-radius:10px;background-color:#26262B;border:1px solid #3A3A40;text-align:left;cursor:pointer;"
                                                            } else {
                                                                "width:100%;display:flex;align-items:center;justify-content:space-between;padding:7px 8px;border-radius:10px;background-color:transparent;border:1px solid transparent;text-align:left;cursor:pointer;"
                                                            }
                                                        }
                                                        on:mouseenter=move |_| {
                                                            hovered_kind.set(kind);
                                                            active_index.set(idx);
                                                        }
                                                        on:click=move |_| on_insert.run(kind)
                                                    >
                                                        <div style="display:flex;align-items:center;gap:10px;min-width:0;">
                                                            <div style=format!(
                                                                "width:28px;height:28px;border-radius:8px;background-color:{};border:1px solid {};display:flex;align-items:center;justify-content:center;flex-shrink:0;",
                                                                entry.icon_bg, entry.icon_border
                                                            )>
                                                                <CatalogIcon kind=kind accent=entry.accent_hex />
                                                            </div>
                                                            <div style="min-width:0;">
                                                                <div style="font-size:12px;font-weight:500;color:#F4F4F5;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                                                                    {entry.title}
                                                                </div>
                                                                <div style="font-size:10px;color:#94949E;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                                                                    {entry.subtitle}
                                                                </div>
                                                            </div>
                                                        </div>
                                                        {if let Some(b) = entry.badge_text {
                                                            view! {
                                                                <span style="padding:2px 6px;border-radius:4px;background-color:#152B23;border:1px solid #10B981;color:#34D399;font-size:9px;font-weight:600;flex-shrink:0;">
                                                                    {b}
                                                                </span>
                                                            }.into_any()
                                                        } else if entry.pinned {
                                                            view! {
                                                                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="#94949E" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" style="flex-shrink:0;" aria-hidden="true">
                                                                    <line x1="12" x2="12" y1="17" y2="22"></line>
                                                                    <path d="M5 17h14v-1.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V6h1a2 2 0 0 0 0-4H8a2 2 0 0 0 0 4h1v4.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24Z"></path>
                                                                </svg>
                                                            }.into_any()
                                                        } else {
                                                            view! { <span></span> }.into_any()
                                                        }}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                })}
                            </div>
                        }.into_any()
                    }}
                </div>

                // Footer Shortcuts & See All Button
                <div style="padding:10px 12px;border-top:1px solid #27272B;background-color:#161618;display:flex;align-items:center;justify-content:space-between;font-size:10px;color:#94949E;">
                    <div style="display:flex;align-items:center;gap:8px;">
                        <span>
                            <kbd style="padding:2px 4px;border-radius:4px;background-color:#242428;border:1px solid #343438;color:#D4D4D8;font-family:var(--font-mono);">"N"</kbd>
                            " Open"
                        </span>
                        <span>
                            <kbd style="padding:2px 4px;border-radius:4px;background-color:#242428;border:1px solid #343438;color:#D4D4D8;font-family:var(--font-mono);">"↑↓"</kbd>
                            " Nav"
                        </span>
                        <span>
                            <kbd style="padding:2px 4px;border-radius:4px;background-color:#242428;border:1px solid #343438;color:#D4D4D8;font-family:var(--font-mono);">"↵"</kbd>
                            " Insert"
                        </span>
                    </div>
                    <button
                        type="button"
                        style="padding:3px 8px;border-radius:6px;background-color:#242428;border:1px solid #343438;color:#F4F4F5;font-size:10px;font-weight:500;cursor:pointer;"
                        on:click=move |_| on_see_all.run(())
                    >
                        "See All"
                    </button>
                </div>
            </section>

            // ---- 236px HOVER DESCRIPTION CARD ----
            {move || {
                let entry = catalog_entry(hovered_kind.get());
                view! {
                    <aside
                        aria-label="Node Details Preview"
                        style="width:236px;margin-top:120px;background-color:#1A1A1C;border:1px solid #2D2D31;border-radius:14px;padding:14px;pointer-events:auto;"
                    >
                        <div style="display:flex;align-items:center;gap:10px;margin-bottom:10px;">
                            <div style=format!(
                                "width:32px;height:32px;border-radius:9px;background-color:{};border:1px solid {};display:flex;align-items:center;justify-content:center;flex-shrink:0;",
                                entry.icon_bg, entry.icon_border
                            )>
                                <CatalogIcon kind=entry.kind accent=entry.accent_hex />
                            </div>
                            <div style="min-width:0;">
                                <div style="font-size:13px;font-weight:600;color:#F4F4F5;line-height:1.25;">{entry.title}</div>
                                <div style="font-size:10px;color:#9E969A;">{entry.module_source}</div>
                            </div>
                        </div>

                        <p style="font-size:11px;line-height:1.5;color:#A1A1AA;margin:0 0 12px 0;">
                            {entry.description}
                        </p>

                        <div style="padding-top:10px;border-top:1px solid #27272B;display:flex;flex-direction:column;gap:6px;">
                            <div style="display:flex;align-items:center;justify-content:space-between;font-size:10px;">
                                <span style="color:#94949E;">"Inputs"</span>
                                <span style="font-family:var(--font-mono);color:#D4D4D8;">{entry.inputs_summary}</span>
                            </div>
                            <div style="display:flex;align-items:center;justify-content:space-between;font-size:10px;">
                                <span style="color:#94949E;">"Outputs"</span>
                                <span style=format!("font-family:var(--font-mono);color:{};", entry.accent_hex)>{entry.outputs_summary}</span>
                            </div>
                        </div>
                    </aside>
                }
            }}
        </div>
    }
}

/// 664×444px Full Catalog Modal displaying all 16 NodeKinds in a 3-column categorized grid.
#[component]
pub fn FullCatalogModal(
    on_insert: Callback<NodeKind>,
    on_close: Callback<()>,
) -> impl IntoView {
    let columns = [
        ("Capture & Input", FullCatalogColumn::CaptureAndInput),
        ("Prompt & Utilities", FullCatalogColumn::PromptAndUtilities),
        ("Flow & Stock Export", FullCatalogColumn::FlowAndStockExport),
    ];

    view! {
        <div
            style="position:absolute;inset:0;background-color:rgba(10,8,9,0.72);display:flex;align-items:center;justify-content:center;z-index:60;"
            on:mousedown=move |ev| {
                ev.stop_propagation();
                on_close.run(());
            }
        >
            <section
                aria-label="All Caelum Nodes Catalog"
                style="width:664px;height:444px;background-color:#1A1A1C;border:1px solid #2D2D31;border-radius:14px;display:flex;flex-direction:column;overflow:hidden;"
                on:mousedown=move |ev| ev.stop_propagation()
            >
                // Modal Header
                <div style="padding:14px 20px;border-bottom:1px solid #27272B;background-color:#161618;display:flex;align-items:center;justify-content:space-between;gap:16px;">
                    <div style="display:flex;align-items:center;gap:10px;">
                        <div style="width:28px;height:28px;border-radius:8px;background-color:#242428;border:1px solid #343438;display:flex;align-items:center;justify-content:center;color:#FF7A1A;">
                            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <rect width="7" height="7" x="3" y="3" rx="1"></rect>
                                <rect width="7" height="7" x="14" y="3" rx="1"></rect>
                                <rect width="7" height="7" x="14" y="14" rx="1"></rect>
                                <rect width="7" height="7" x="3" y="14" rx="1"></rect>
                            </svg>
                        </div>
                        <div>
                            <h2 style="margin:0;font-size:13px;font-weight:600;color:#F4F4F5;line-height:1.25;">
                                "All Caelum Nodes Catalog"
                            </h2>
                            <p style="margin:2px 0 0 0;font-size:11px;color:#94949E;">
                                "16 nodes covering Studio, Magic, Flow, Trends, Scrape, Upscale & Stock Export"
                            </p>
                        </div>
                    </div>
                    <button
                        type="button"
                        style="padding:4px 10px;border-radius:9999px;background-color:#242428;border:1px solid #323237;font-family:var(--font-mono);font-size:10px;color:#A1A1AA;cursor:pointer;"
                        on:click=move |_| on_close.run(())
                    >
                        "Close ✕"
                    </button>
                </div>

                // 3-Column Categorized Grid
                <div style="flex:1;overflow-y:auto;padding:16px;display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px;align-content:start;">
                    {columns.into_iter().map(|(col_title, col_id)| {
                        let col_entries: Vec<&'static NodeCatalogEntry> = NODE_CATALOG
                            .iter()
                            .filter(|e| e.full_col == col_id)
                            .collect();
                        view! {
                            <div style="display:flex;flex-direction:column;gap:8px;">
                                <div style="font-size:10px;font-weight:600;text-transform:uppercase;letter-spacing:0.06em;color:#94949E;padding:0 4px;">
                                    {col_title}
                                </div>
                                {col_entries.into_iter().map(|entry| {
                                    let kind = entry.kind;
                                    view! {
                                        <button
                                            type="button"
                                            style="width:100%;padding:10px;border-radius:10px;background-color:#222226;border:1px solid #2F2F35;text-align:left;cursor:pointer;display:flex;flex-direction:column;gap:4px;"
                                            on:click=move |_| on_insert.run(kind)
                                        >
                                            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;">
                                                <span style="font-size:12px;font-weight:600;color:#F4F4F5;">{entry.title}</span>
                                                <span style=format!(
                                                    "font-size:9px;font-family:var(--font-mono);padding:2px 6px;border-radius:4px;background-color:{};color:{};white-space:nowrap;",
                                                    entry.icon_bg, entry.accent_hex
                                                )>
                                                    {entry.port_badge}
                                                </span>
                                            </div>
                                            <p style="margin:0;font-size:10px;color:#9E969A;line-height:1.45;">
                                                {entry.description}
                                            </p>
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        }
                    }).collect_view()}
                </div>
            </section>
        </div>
    }
}

/// 248px Wire-Drop Quick Add popover filtered strictly to nodes with a compatible input port.
/// Spawns the selected node at `(drop_x, drop_y)` and auto-creates the edge from the dragged output port.
#[component]
pub fn WireDropQuickAdd(
    store: GraphStore,
    source_node_id: String,
    source_port_id: String,
    source_port_type: PortType,
    drop_x: f64,
    drop_y: f64,
    screen_left: f64,
    screen_top: f64,
    on_done: Callback<Result<String, String>>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let active_idx = RwSignal::new(0usize);
    let input_ref = NodeRef::<leptos::html::Input>::new();

    Effect::new(move |_| {
        if let Some(el) = input_ref.get() {
            let _ = el.focus();
        }
    });

    let compat_items = Memo::new(move |_| {
        compatible_catalog_for_port(source_port_type, &query.get())
    });

    let src_nid_kb = source_node_id.clone();
    let src_pid_kb = source_port_id.clone();

    let on_keydown = move |ev: web_sys::KeyboardEvent| {
        let items = compat_items.get_untracked();
        match ev.key().as_str() {
            "ArrowDown" if !items.is_empty() => {
                ev.prevent_default();
                active_idx.set((active_idx.get_untracked() + 1) % items.len());
            }
            "ArrowUp" if !items.is_empty() => {
                ev.prevent_default();
                let cur = active_idx.get_untracked();
                active_idx.set(if cur == 0 { items.len() - 1 } else { cur - 1 });
            }
            "Enter" if !items.is_empty() => {
                ev.prevent_default();
                let idx = active_idx.get_untracked().min(items.len() - 1);
                let res = spawn_and_wire_node(
                    &store,
                    &src_nid_kb,
                    &src_pid_kb,
                    source_port_type,
                    items[idx].0.kind,
                    drop_x,
                    drop_y,
                );
                on_done.run(res);
            }
            "Escape" => {
                ev.prevent_default();
                on_cancel.run(());
            }
            _ => {}
        }
    };

    let port_tag = format!("{} →", source_port_type.label().to_uppercase());

    view! {
        <section
            aria-label="Wire-Drop Quick Add"
            style=format!(
                "position:absolute;left:{:.1}px;top:{:.1}px;width:248px;background-color:#1A1A1C;border:1px solid #2D2D31;border-radius:14px;padding:10px;z-index:50;",
                screen_left, screen_top
            )
            on:keydown=on_keydown
            on:mousedown=move |ev| ev.stop_propagation()
        >
            <div style="display:flex;align-items:center;justify-content:space-between;padding:0 4px 8px 4px;">
                <span style="font-size:10px;font-weight:600;text-transform:uppercase;letter-spacing:0.06em;color:#60A5FA;">
                    "Connect to Node"
                </span>
                <span style="font-size:10px;font-family:var(--font-mono);color:#94949E;">
                    {port_tag}
                </span>
            </div>

            <div style="position:relative;display:flex;align-items:center;margin-bottom:8px;">
                <svg
                    width="13"
                    height="13"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="#94949E"
                    stroke-width="1.75"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    style="position:absolute;left:10px;pointer-events:none;"
                    aria-hidden="true"
                >
                    <circle cx="11" cy="11" r="8"></circle>
                    <path d="m21 21-4.3-4.3"></path>
                </svg>
                <input
                    node_ref=input_ref
                    type="text"
                    placeholder="Search compatible..."
                    style="width:100%;height:32px;padding:0 10px 0 30px;border-radius:8px;background-color:#242428;border:1px solid #323237;color:#F4F4F5;font-size:11px;outline:none;"
                    prop:value=move || query.get()
                    on:input=move |ev| {
                        query.set(event_target_value(&ev));
                        active_idx.set(0);
                    }
                />
            </div>

            <div style="display:flex;flex-direction:column;gap:2px;max-height:220px;overflow-y:auto;">
                {move || {
                    let items = compat_items.get();
                    if items.is_empty() {
                        return view! {
                            <div style="padding:12px 8px;text-align:center;font-size:11px;color:#94949E;">
                                "No compatible nodes."
                            </div>
                        }.into_any();
                    }
                    items
                        .into_iter()
                        .enumerate()
                        .map(|(idx, (entry, port_label))| {
                            let kind = entry.kind;
                            let src_n = source_node_id.clone();
                            let src_p = source_port_id.clone();
                            view! {
                                <button
                                    type="button"
                                    style=move || {
                                        if active_idx.get() == idx {
                                            "width:100%;display:flex;align-items:center;justify-content:space-between;padding:6px 8px;border-radius:8px;background-color:#26262C;border:none;color:#F4F4F5;font-size:11px;font-weight:500;cursor:pointer;text-align:left;"
                                        } else {
                                            "width:100%;display:flex;align-items:center;justify-content:space-between;padding:6px 8px;border-radius:8px;background-color:transparent;border:none;color:#D4D4D8;font-size:11px;cursor:pointer;text-align:left;"
                                        }
                                    }
                                    on:mouseenter=move |_| active_idx.set(idx)
                                    on:click=move |_| {
                                        let res = spawn_and_wire_node(
                                            &store,
                                            &src_n,
                                            &src_p,
                                            source_port_type,
                                            kind,
                                            drop_x,
                                            drop_y,
                                        );
                                        on_done.run(res);
                                    }
                                >
                                    <span style="display:flex;align-items:center;gap:8px;min-width:0;">
                                        <CatalogIcon kind=kind accent=entry.accent_hex />
                                        <span style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">{entry.title}</span>
                                    </span>
                                    <span style="font-size:9px;font-family:var(--font-mono);color:#94949E;flex-shrink:0;">
                                        {port_label}
                                    </span>
                                </button>
                            }
                        })
                        .collect_view()
                        .into_any()
                }}
            </div>

            <div style="margin-top:8px;padding:8px 4px 0 4px;border-top:1px solid #27272B;display:flex;align-items:center;justify-content:space-between;font-size:10px;color:#94949E;">
                <span>"↑↓ Navigate"</span>
                <span>"↵ Insert & Wire"</span>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_covers_all_16_node_kinds() {
        assert_eq!(NODE_CATALOG.len(), 16);
        for kind in NodeKind::ALL {
            assert!(
                NODE_CATALOG.iter().any(|e| e.kind == kind),
                "Missing NodeKind::{kind:?} in NODE_CATALOG"
            );
        }
    }

    #[test]
    fn fuzzy_search_matches_module_names_and_titles() {
        let trends = filter_catalog_entries(CatalogCategory::All, "bg_trends.js");
        assert!(trends.iter().any(|e| e.kind == NodeKind::TrendsRadar));

        let scrape = filter_catalog_entries(CatalogCategory::Capture, "scrapeImages");
        assert_eq!(scrape.len(), 1);
        assert_eq!(scrape[0].kind, NodeKind::TabScrape);

        let subseq = filter_catalog_entries(CatalogCategory::All, "flwimg");
        assert!(subseq.iter().any(|e| e.kind == NodeKind::FlowImage));
    }

    #[test]
    fn wire_drop_compatible_filter_and_auto_edge_work() {
        let store = GraphStore::new();
        let src = store.add_node(NodeKind::ImageUpload, 48.0, 48.0);
        let compat = compatible_catalog_for_port(PortType::Image, "");
        assert!(compat.iter().any(|(e, _)| e.kind == NodeKind::FlowImage));
        assert!(compat.iter().any(|(e, _)| e.kind == NodeKind::ImageUpscaler));
        assert!(!compat.iter().any(|(e, _)| e.kind == NodeKind::MagicExpander));

        let target_id = spawn_and_wire_node(
            &store,
            &src.id,
            "out_image",
            PortType::Image,
            NodeKind::FlowImage,
            360.0,
            120.0,
        )
        .expect("spawn and wire");
        assert_eq!(store.active_nodes().len(), 2);
        assert_eq!(store.active_edges().len(), 1);
        assert_eq!(store.active_edges()[0].target_node_id, target_id);
    }
}

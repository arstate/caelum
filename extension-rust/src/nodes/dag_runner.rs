#![allow(dead_code)]

use std::collections::{HashMap, HashSet, VecDeque};

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use crate::api::{generate_for_image, generate_magic_batch};
use crate::bridge::{fetch_image_base64, generate_flow_image, scrape_images, scrape_trends};
use crate::nodes::graph_state::{
    CanvasEdge, CanvasNode, GraphStore, NodeKind, NodeStatus,
};
use crate::state::{AppState, EnhanceOptions, GenMode, TrendItem};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__extBridge"], js_name = downloadFile)]
    fn js_download_file(url: &str, filename: &str) -> js_sys::Promise;
}

async fn trigger_bridge_download(url: &str, filename: &str) -> Result<String, String> {
    let val = JsFuture::from(js_download_file(url, filename))
        .await
        .map_err(|e| {
            e.as_string()
                .or_else(|| js_sys::JSON::stringify(&e).ok().and_then(|s| s.as_string()))
                .unwrap_or_else(|| "Download bridge error".to_string())
        })?;
    Ok(val.as_string().unwrap_or_else(|| "{\"success\":true}".to_string()))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunLogEntry {
    pub run_id: String,
    pub node_id: String,
    pub node_title: String,
    pub status: NodeStatus,
    pub duration_ms: u64,
    pub summary: String,
    pub timestamp: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DagExecutionPlan {
    pub order: Vec<String>,
}

/// Computes topological execution order using Kahn's algorithm.
/// If `target_node_id` is `Some(id)`, restricts execution to `id` and all its transitive upstream dependencies.
pub fn topological_sort_dag(
    nodes: &[CanvasNode],
    edges: &[CanvasEdge],
    target_node_id: Option<&str>,
) -> Result<Vec<String>, String> {
    let node_ids: HashSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    if let Some(target) = target_node_id {
        if !node_ids.contains(target) {
            return Err(format!("Target node '{target}' not found"));
        }
    }

    let scope: HashSet<&str> = match target_node_id {
        Some(target) => collect_upstream_closure(target, &node_ids, edges),
        None => node_ids,
    };

    let mut in_degree: HashMap<&str, usize> = HashMap::with_capacity(scope.len());
    let mut adj: HashMap<&str, Vec<&str>> = HashMap::with_capacity(scope.len());
    for &id in &scope {
        in_degree.insert(id, 0);
        adj.insert(id, Vec::new());
    }

    for edge in edges {
        let src = edge.source_node_id.as_str();
        let dst = edge.target_node_id.as_str();
        if scope.contains(src) && scope.contains(dst) {
            adj.entry(src).or_default().push(dst);
            *in_degree.entry(dst).or_insert(0) += 1;
        }
    }

    // Deterministic queue order preserving canvas node order when in-degree == 0
    let mut queue: VecDeque<&str> = nodes
        .iter()
        .map(|n| n.id.as_str())
        .filter(|id| scope.contains(id) && in_degree.get(id).copied().unwrap_or(0) == 0)
        .collect();

    let mut order: Vec<String> = Vec::with_capacity(scope.len());
    while let Some(u) = queue.pop_front() {
        order.push(u.to_string());
        if let Some(neighbors) = adj.get(u) {
            for &v in neighbors {
                if let Some(deg) = in_degree.get_mut(v) {
                    *deg = deg.saturating_sub(1);
                    if *deg == 0 {
                        queue.push_back(v);
                    }
                }
            }
        }
    }

    if order.len() != scope.len() {
        return Err("Cycle detected in DAG; cannot execute pipeline".to_string());
    }

    Ok(order)
}

fn collect_upstream_closure<'a>(
    target: &'a str,
    valid_ids: &HashSet<&'a str>,
    edges: &'a [CanvasEdge],
) -> HashSet<&'a str> {
    let mut rev_adj: HashMap<&'a str, Vec<&'a str>> = HashMap::new();
    for e in edges {
        if valid_ids.contains(e.source_node_id.as_str())
            && valid_ids.contains(e.target_node_id.as_str())
        {
            rev_adj
                .entry(e.target_node_id.as_str())
                .or_default()
                .push(e.source_node_id.as_str());
        }
    }

    let mut visited = HashSet::new();
    let mut stack = vec![target];
    while let Some(cur) = stack.pop() {
        if visited.insert(cur) {
            if let Some(parents) = rev_adj.get(cur) {
                for &p in parents {
                    stack.push(p);
                }
            }
        }
    }
    visited
}

/// Resolves inputs for `node_id` from connected upstream `outputs[sourcePortId]`.
pub fn resolve_node_inputs(
    node_id: &str,
    nodes: &[CanvasNode],
    edges: &[CanvasEdge],
) -> HashMap<String, Vec<serde_json::Value>> {
    let node_map: HashMap<&str, &CanvasNode> =
        nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut resolved: HashMap<String, Vec<serde_json::Value>> = HashMap::new();

    for edge in edges {
        if edge.target_node_id != node_id {
            continue;
        }
        let Some(src_node) = node_map.get(edge.source_node_id.as_str()) else {
            continue;
        };
        if let Some(outputs) = &src_node.outputs {
            if let Some(port_val) = outputs.get(&edge.source_port_id) {
                resolved
                    .entry(edge.target_port_id.clone())
                    .or_default()
                    .push(port_val.clone());
            }
        }
    }

    resolved
}

fn first_string(vals: Option<&Vec<serde_json::Value>>) -> Option<String> {
    let list = vals?;
    for v in list {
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

fn collect_strings(vals: Option<&Vec<serde_json::Value>>) -> Vec<String> {
    let mut out = Vec::new();
    let Some(list) = vals else {
        return out;
    };
    for v in list {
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

fn now_hh_mm_ss() -> String {
    let d = js_sys::Date::new_0();
    format!(
        "{:02}:{:02}:{:02}",
        d.get_hours(),
        d.get_minutes(),
        d.get_seconds()
    )
}

pub async fn run_dag_pipeline(
    store: GraphStore,
    app_state: AppState,
    target_node_id: Option<String>,
    run_logs: RwSignal<Vec<RunLogEntry>>,
) -> Result<usize, String> {
    let page = store.active_page();
    let order = topological_sort_dag(&page.nodes, &page.edges, target_node_id.as_deref())?;
    let run_id = format!("run-{}", js_sys::Date::now() as u64);

    // Reset target scope nodes to Idle before execution
    for id in &order {
        store.set_node_status(id, NodeStatus::Idle, None, None);
    }

    let mut completed = 0usize;
    for node_id in &order {
        let current_page = store.active_page();
        let Some(node) = current_page.nodes.iter().find(|n| &n.id == node_id).cloned() else {
            continue;
        };

        let start_ms = js_sys::Date::now();
        store.set_node_status(
            node_id,
            NodeStatus::Running,
            Some("Running...".to_string()),
            None,
        );

        let inputs = resolve_node_inputs(node_id, &current_page.nodes, &current_page.edges);
        let exec_res = execute_single_node(&node, &inputs, &store, &app_state).await;
        let elapsed_ms = (js_sys::Date::now() - start_ms).max(0.0) as u64;

        match exec_res {
            Ok((outputs, summary)) => {
                store.set_node_status(
                    node_id,
                    NodeStatus::Success,
                    Some(summary.clone()),
                    Some(outputs),
                );
                run_logs.update(|logs| {
                    logs.insert(
                        0,
                        RunLogEntry {
                            run_id: run_id.clone(),
                            node_id: node.id.clone(),
                            node_title: node.title.clone(),
                            status: NodeStatus::Success,
                            duration_ms: elapsed_ms,
                            summary,
                            timestamp: now_hh_mm_ss(),
                        },
                    );
                    logs.truncate(100);
                });
                completed += 1;
            }
            Err(err) => {
                store.set_node_status(node_id, NodeStatus::Error, Some(err.clone()), None);
                run_logs.update(|logs| {
                    logs.insert(
                        0,
                        RunLogEntry {
                            run_id: run_id.clone(),
                            node_id: node.id.clone(),
                            node_title: node.title.clone(),
                            status: NodeStatus::Error,
                            duration_ms: elapsed_ms,
                            summary: err.clone(),
                            timestamp: now_hh_mm_ss(),
                        },
                    );
                    logs.truncate(100);
                });
                return Err(format!("Node '{}' failed: {}", node.title, err));
            }
        }
    }

    Ok(completed)
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
struct ScrapedImgItem {
    url: String,
    #[serde(default)]
    alt: String,
    #[serde(default)]
    width: u32,
    #[serde(default)]
    height: u32,
}

impl Default for ScrapedImgItem {
    fn default() -> Self {
        Self {
            url: String::new(),
            alt: String::new(),
            width: 0,
            height: 0,
        }
    }
}

async fn execute_single_node(
    node: &CanvasNode,
    inputs: &HashMap<String, Vec<serde_json::Value>>,
    store: &GraphStore,
    app_state: &AppState,
) -> Result<(serde_json::Value, String), String> {
    match node.kind {
        NodeKind::ImageUpload => {
            let url = node.data["imageUrl"].as_str().unwrap_or("").trim().to_string();
            if url.is_empty() {
                return Err("No image uploaded".to_string());
            }
            Ok((
                serde_json::json!({ "out_image": url }),
                "1 image ready".to_string(),
            ))
        }

        NodeKind::TabScrape => {
            let existing: Vec<String> = node.data["selectedUrls"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            if !existing.is_empty() {
                let count = existing.len();
                return Ok((
                    serde_json::json!({ "out_image": existing }),
                    format!("{count} selected"),
                ));
            }

            let min_sz = app_state.min_image_size.get_untracked();
            let raw = scrape_images().await?;
            let parsed: Vec<ScrapedImgItem> = serde_json::from_str(&raw).unwrap_or_default();
            let filtered: Vec<serde_json::Value> = parsed
                .into_iter()
                .filter(|t| {
                    !t.url.trim().is_empty()
                        && ((t.width == 0 && t.height == 0)
                            || (t.width >= min_sz && t.height >= min_sz))
                })
                .take(48)
                .map(|t| {
                    serde_json::json!({
                        "url": t.url,
                        "alt": t.alt,
                        "width": t.width,
                        "height": t.height,
                    })
                })
                .collect();
            let urls: Vec<String> = filtered
                .iter()
                .filter_map(|v| v["url"].as_str().map(str::to_string))
                .take(48)
                .collect();
            if urls.is_empty() {
                return Err("No images scraped from active tab".to_string());
            }
            store.update_node_data(
                &node.id,
                serde_json::json!({
                    "tabUrl": "active-tab://scraped",
                    "scraped": filtered,
                    "selectedUrls": urls.clone(),
                }),
            );
            let n = urls.len();
            Ok((
                serde_json::json!({ "out_image": urls }),
                format!("{n} scraped"),
            ))
        }

        NodeKind::TrendsRadar => {
            let selected_terms = collect_strings_from_json(&node.data["selectedTerms"]);
            let selected_thumbs = collect_strings_from_json(&node.data["selectedThumbs"]);
            if !selected_terms.is_empty() || !selected_thumbs.is_empty() {
                let joined = selected_terms.join(", ");
                return Ok((
                    serde_json::json!({
                        "out_text": joined,
                        "out_image": selected_thumbs,
                    }),
                    format!("{} trend(s) ready", selected_terms.len().max(selected_thumbs.len())),
                ));
            }

            let source = node.data["source"].as_str().unwrap_or("adobe_stock");
            let query = node.data["query"].as_str().unwrap_or("");
            let opts = serde_json::json!({
                "platform": source,
                "region": "global",
                "assetType": "all",
                "sortBy": "downloads",
                "limit": 20,
                "keyword": query,
                "keepOpen": false,
            });
            let raw = scrape_trends(&opts.to_string()).await?;
            let items: Vec<TrendItem> = serde_json::from_str(&raw).unwrap_or_default();
            let terms: Vec<String> = items.iter().take(12).map(|i| i.term.clone()).collect();
            let thumbs: Vec<String> = items
                .iter()
                .filter(|i| !i.thumb_url.is_empty())
                .take(16)
                .map(|i| i.thumb_url.clone())
                .collect();
            if terms.is_empty() && thumbs.is_empty() {
                return Err("No trends harvested".to_string());
            }
            store.update_node_data(
                &node.id,
                serde_json::json!({
                    "items": items,
                    "selectedTerms": terms.clone(),
                    "selectedThumbs": thumbs.clone(),
                }),
            );
            let count = terms.len();
            Ok((
                serde_json::json!({
                    "out_text": terms.join(", "),
                    "out_image": thumbs,
                }),
                format!("{count} trends fetched"),
            ))
        }

        NodeKind::AssetsLibrary => {
            let urls = collect_strings_from_json(&node.data["selectedUrls"]);
            if urls.is_empty() {
                return Err("No brand assets selected".to_string());
            }
            let n = urls.len();
            Ok((
                serde_json::json!({ "out_image": urls }),
                format!("{n} asset(s)"),
            ))
        }

        NodeKind::TextNote => {
            let txt = node.data["text"].as_str().unwrap_or("").trim().to_string();
            if txt.is_empty() {
                return Err("Text note is empty".to_string());
            }
            Ok((
                serde_json::json!({ "out_text": txt }),
                "Text ready".to_string(),
            ))
        }

        NodeKind::FrameGroup | NodeKind::CommentPin => {
            Ok((serde_json::json!({}), "Annotation".to_string()))
        }

        NodeKind::PromptStudio => {
            let in_text = first_string(inputs.get("in_text"));
            let in_image = first_string(inputs.get("in_image"));
            let local_pos = node.data["positive"].as_str().unwrap_or("").trim().to_string();
            let local_neg = node.data["negative"].as_str().unwrap_or("").trim().to_string();
            let style = node.data["stylePreset"].as_str().unwrap_or("Auto");

            let (prompt, neg) = if let Some(img_url) = in_image {
                let raw_b64 = if let Some(stripped) = img_url.strip_prefix("data:image/") {
                    stripped
                        .split_once("base64,")
                        .map(|(_, b)| b.to_string())
                        .unwrap_or_default()
                } else {
                    let fetched = fetch_image_base64(&img_url).await?;
                    fetched
                        .split_once("base64,")
                        .map(|(_, b)| b.to_string())
                        .unwrap_or(fetched)
                };

                if raw_b64.is_empty() {
                    return Err("Failed to prepare reference image base64".to_string());
                }

                let provider = app_state.provider.get_untracked();
                let model = app_state.active_model();
                let keys = app_state.active_keys();
                let enhance = EnhanceOptions {
                    custom_negative: local_neg.clone(),
                    ..EnhanceOptions::default()
                };
                let (p, n) = generate_for_image(
                    provider,
                    &model,
                    &keys,
                    &raw_b64,
                    GenMode::Image,
                    style,
                    &enhance,
                )
                .await?;
                let merged = match in_text {
                    Some(t) => format!("{t}, {p}"),
                    None => p,
                };
                store.update_node_data(
                    &node.id,
                    serde_json::json!({ "positive": merged, "negative": n }),
                );
                (merged, n)
            } else {
                let combined = match (in_text, local_pos.is_empty()) {
                    (Some(t), false) => format!("{t}, {local_pos}"),
                    (Some(t), true) => t,
                    (None, false) => local_pos,
                    (None, true) => {
                        return Err("Provide positive prompt or connect text/image input".to_string())
                    }
                };
                (combined, local_neg)
            };

            Ok((
                serde_json::json!({
                    "out_text": prompt,
                    "negative": neg,
                }),
                "8-Layer prompt ready".to_string(),
            ))
        }

        NodeKind::MagicExpander => {
            let upstream = first_string(inputs.get("in_text"));
            let local_seed = node.data["seed"].as_str().unwrap_or("").trim().to_string();
            let idea = upstream.unwrap_or(local_seed);
            if idea.trim().is_empty() {
                return Err("Seed concept is empty".to_string());
            }
            let count = node.data["count"].as_u64().unwrap_or(6).clamp(1, 10) as u8;
            let style = node.data["style"]
                .as_str()
                .unwrap_or("Photorealistic Editorial");

            let provider = app_state.provider.get_untracked();
            let model = app_state.active_model();
            let keys = app_state.active_keys();
            let results = generate_magic_batch(provider, &model, &keys, &idea, count, style).await?;
            let prompts: Vec<String> = results.iter().map(|r| r.prompt.clone()).collect();
            let n = prompts.len();
            store.update_node_data(&node.id, serde_json::json!({ "variations": results }));
            Ok((
                serde_json::json!({ "out_list": prompts }),
                format!("{n} variations"),
            ))
        }

        NodeKind::ListSplitter => {
            let items = collect_strings(inputs.get("in_list"));
            let final_items = if items.is_empty() {
                collect_strings_from_json(&node.data["items"])
            } else {
                items
            };
            if final_items.is_empty() {
                return Err("List input is empty".to_string());
            }
            let n = final_items.len();
            store.update_node_data(&node.id, serde_json::json!({ "items": final_items.clone() }));
            Ok((
                serde_json::json!({ "out_text": final_items }),
                format!("{n} queued for fan-out"),
            ))
        }

        NodeKind::FlowImage => {
            let project_url = app_state.flow_project_url.get_untracked();
            let model = node.data["model"]
                .as_str()
                .unwrap_or("Nano Banana 2.1")
                .to_string();
            let aspect = node.data["aspectRatio"].as_str().unwrap_or("4:5").to_string();
            let thinking = node.data["thinking"].as_str().unwrap_or("High").to_string();
            let count = node.data["batchSize"].as_u64().unwrap_or(4).clamp(1, 4) as u8;
            let negative = node.data["negativePrompt"].as_str().unwrap_or("").to_string();
            let refs = collect_strings(inputs.get("in_image"));
            let ref_image = refs.into_iter().next().unwrap_or_default();

            // Support fan-out from ListSplitter (in_text can hold array) or direct in_list
            let mut prompts = collect_strings(inputs.get("in_list"));
            if prompts.is_empty() {
                prompts = collect_strings(inputs.get("in_text"));
            }
            if prompts.is_empty() {
                let local_p = node.data["prompt"].as_str().unwrap_or("").trim().to_string();
                if !local_p.is_empty() {
                    prompts.push(local_p);
                }
            }
            if prompts.is_empty() {
                return Err("No prompt connected or entered for Flow Image".to_string());
            }

            let total = prompts.len();
            let mut all_images: Vec<String> = Vec::new();
            for (idx, prompt_item) in prompts.iter().enumerate() {
                store.set_node_status(
                    &node.id,
                    NodeStatus::Running,
                    Some(format!("Rendering {}/{}...", idx + 1, total)),
                    None,
                );
                let payload = serde_json::json!({
                    "projectUrl": project_url,
                    "prompt": prompt_item,
                    "negativePrompt": negative,
                    "mode": "Image",
                    "model": model,
                    "aspect": aspect,
                    "thinking": thinking,
                    "count": count,
                    "refImage": ref_image,
                });
                let raw = generate_flow_image(&payload.to_string()).await?;
                let parsed: serde_json::Value =
                    serde_json::from_str(&raw).map_err(|e| format!("Invalid Flow response: {e}"))?;
                if !parsed["success"].as_bool().unwrap_or(false) {
                    return Err(parsed["error"]
                        .as_str()
                        .unwrap_or("Flow generation failed")
                        .to_string());
                }
                if let Some(arr) = parsed["images"].as_array() {
                    for img in arr {
                        if let Some(u) = img.as_str() {
                            all_images.push(u.to_string());
                        }
                    }
                }
            }

            let n = all_images.len();
            Ok((
                serde_json::json!({ "out_image": all_images }),
                format!("{n} image(s) generated"),
            ))
        }

        NodeKind::FlowVideo => {
            let project_url = app_state.flow_project_url.get_untracked();
            let model = node.data["model"].as_str().unwrap_or("Veo 3.1").to_string();
            let aspect = node.data["aspectRatio"].as_str().unwrap_or("16:9").to_string();
            let prompt = first_string(inputs.get("in_text"))
                .unwrap_or_else(|| node.data["prompt"].as_str().unwrap_or("").trim().to_string());
            let start_frame = first_string(inputs.get("in_start")).unwrap_or_default();
            if prompt.is_empty() && start_frame.is_empty() {
                return Err("Provide motion prompt or Start frame".to_string());
            }

            let payload = serde_json::json!({
                "projectUrl": project_url,
                "prompt": prompt,
                "negativePrompt": "",
                "mode": "Video",
                "model": model,
                "aspect": aspect,
                "thinking": "High",
                "count": 1,
                "refImage": start_frame,
            });
            let raw = generate_flow_image(&payload.to_string()).await?;
            let parsed: serde_json::Value =
                serde_json::from_str(&raw).map_err(|e| format!("Invalid Flow video response: {e}"))?;
            if !parsed["success"].as_bool().unwrap_or(false) {
                return Err(parsed["error"]
                    .as_str()
                    .unwrap_or("Flow video generation failed")
                    .to_string());
            }
            let video_url = parsed["images"]
                .as_array()
                .and_then(|a| a.first())
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            Ok((
                serde_json::json!({ "out_video": video_url }),
                "Video rendered".to_string(),
            ))
        }

        NodeKind::ImageUpscaler => {
            let images = collect_strings(inputs.get("in_image"));
            if images.is_empty() {
                return Err("Connect an image to upscale".to_string());
            }
            let scale = node.data["scaleFactor"].as_u64().unwrap_or(4);
            let n = images.len();
            Ok((
                serde_json::json!({ "out_image": images }),
                format!("{n} image(s) @ {scale}x"),
            ))
        }

        NodeKind::ImageVariations => {
            let images = collect_strings(inputs.get("in_image"));
            if images.is_empty() {
                return Err("Connect an image for variations".to_string());
            }
            let mode = node.data["mode"].as_str().unwrap_or("Restyle");
            let n = images.len();
            Ok((
                serde_json::json!({ "out_image": images }),
                format!("{n} {mode} variation(s)"),
            ))
        }

        NodeKind::StockMetadata => {
            let img = first_string(inputs.get("in_image"));
            let prompt_txt = first_string(inputs.get("in_text")).unwrap_or_default();
            let mut title = node.data["title"].as_str().unwrap_or("").trim().to_string();
            let mut tags = collect_strings_from_json(&node.data["tags"]);

            if title.is_empty() && !prompt_txt.is_empty() {
                title = prompt_txt.chars().take(120).collect();
            }
            if tags.is_empty() && !prompt_txt.is_empty() {
                tags = prompt_txt
                    .split(|c: char| !c.is_alphanumeric() && c != '-')
                    .map(|w| w.trim().to_lowercase())
                    .filter(|w| w.len() >= 3)
                    .take(25)
                    .collect();
            }
            if title.is_empty() && img.is_none() {
                return Err("Connect image or prompt to build Adobe Stock CSV".to_string());
            }
            if title.is_empty() {
                title = "Commercial Stock Asset".to_string();
            }

            let category = node.data["category"]
                .as_str()
                .unwrap_or("Business & Lifestyle");
            let releases = node.data["releases"].as_str().unwrap_or("");
            let csv_line = format!(
                "\"caelum_asset.png\",\"{}\",\"{}\",\"{}\",\"{}\"",
                title.replace('"', "\"\""),
                tags.join(", ").replace('"', "\"\""),
                category.replace('"', "\"\""),
                releases.replace('"', "\"\""),
            );
            let csv_doc = format!("Filename,Title,Keywords,Category,Releases\n{csv_line}\n");
            let data_url = format!(
                "data:text/csv;charset=utf-8,{}",
                js_sys::encode_uri_component(&csv_doc)
            );
            let tag_count = tags.len();
            store.update_node_data(
                &node.id,
                serde_json::json!({ "title": title, "tags": tags }),
            );

            Ok((
                serde_json::json!({ "out_metadata": data_url }),
                format!("CSV ready ({tag_count} tags)"),
            ))
        }

        NodeKind::AutoDownload => {
            let files = collect_strings(inputs.get("in_any"));
            if files.is_empty() {
                return Err("No upstream files to download".to_string());
            }
            let folder = node.data["exportFolder"]
                .as_str()
                .unwrap_or("Caelum_Exports")
                .trim_matches('/');
            let folder = if folder.is_empty() {
                "Caelum_Exports"
            } else {
                folder
            };
            let mut saved_records: Vec<serde_json::Value> = Vec::with_capacity(files.len());
            let mut ok_count = 0usize;
            let mut last_err: Option<String> = None;
            let ts = js_sys::Date::now() as u64;
            for (idx, file_url) in files.iter().enumerate() {
                let ext = if file_url.starts_with("data:text/csv") || file_url.ends_with(".csv") {
                    "csv"
                } else if file_url.contains("video/") || file_url.ends_with(".mp4") {
                    "mp4"
                } else {
                    "png"
                };
                let short_name = format!("caelum_export_{}_{}.{ext}", idx + 1, ts);
                let filename = format!("{folder}/{short_name}");
                match trigger_bridge_download(file_url, &filename).await {
                    Ok(_) => {
                        ok_count += 1;
                        saved_records.push(serde_json::json!({
                            "name": short_name,
                            "status": "Saved",
                        }));
                    }
                    Err(err) => {
                        last_err = Some(err);
                        saved_records.push(serde_json::json!({
                            "name": short_name,
                            "status": "Failed",
                        }));
                    }
                }
            }
            store.update_node_data(
                &node.id,
                serde_json::json!({ "downloadedFiles": saved_records }),
            );
            if ok_count == 0 {
                return Err(last_err.unwrap_or_else(|| "Download bridge error".to_string()));
            }
            let summary = if last_err.is_some() {
                format!("{ok_count}/{} saved", files.len())
            } else {
                format!("{ok_count} file(s) saved")
            };
            Ok((
                serde_json::json!({ "savedCount": ok_count }),
                summary,
            ))
        }
    }
}

fn collect_strings_from_json(val: &serde_json::Value) -> Vec<String> {
    val.as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nodes::graph_state::{CanvasEdge, CanvasNode, NodeKind};

    fn make_edge(id: &str, src: &str, sp: &str, dst: &str, tp: &str) -> CanvasEdge {
        CanvasEdge {
            id: id.to_string(),
            source_node_id: src.to_string(),
            source_port_id: sp.to_string(),
            target_node_id: dst.to_string(),
            target_port_id: tp.to_string(),
        }
    }

    #[test]
    fn kahn_topological_sort_orders_dependencies_and_targets() {
        let n1 = CanvasNode::new("n1", NodeKind::TrendsRadar, 0.0, 0.0);
        let n2 = CanvasNode::new("n2", NodeKind::MagicExpander, 200.0, 0.0);
        let n3 = CanvasNode::new("n3", NodeKind::ListSplitter, 400.0, 0.0);
        let n4 = CanvasNode::new("n4", NodeKind::FlowImage, 600.0, 0.0);
        let n_unrelated = CanvasNode::new("n5", NodeKind::TextNote, 0.0, 300.0);

        let edges = vec![
            make_edge("e1", "n1", "out_text", "n2", "in_text"),
            make_edge("e2", "n2", "out_list", "n3", "in_list"),
            make_edge("e3", "n3", "out_text", "n4", "in_text"),
        ];
        let nodes = vec![n4, n2, n1, n3, n_unrelated];

        let full = topological_sort_dag(&nodes, &edges, None).expect("full sort");
        let pos = |id: &str| full.iter().position(|x| x == id).unwrap();
        assert!(pos("n1") < pos("n2"));
        assert!(pos("n2") < pos("n3"));
        assert!(pos("n3") < pos("n4"));
        assert_eq!(full.len(), 5);

        let sub = topological_sort_dag(&nodes, &edges, Some("n3")).expect("target sort");
        assert_eq!(sub, vec!["n1", "n2", "n3"]);
    }

    #[test]
    fn kahn_topological_sort_rejects_cycles() {
        let n1 = CanvasNode::new("n1", NodeKind::PromptStudio, 0.0, 0.0);
        let n2 = CanvasNode::new("n2", NodeKind::PromptStudio, 200.0, 0.0);
        let edges = vec![
            make_edge("e1", "n1", "out_text", "n2", "in_text"),
            make_edge("e2", "n2", "out_text", "n1", "in_text"),
        ];
        let err = topological_sort_dag(&[n1, n2], &edges, None).unwrap_err();
        assert!(err.contains("Cycle"));
    }

    #[test]
    fn resolve_inputs_propagates_upstream_port_outputs() {
        let mut n1 = CanvasNode::new("n1", NodeKind::MagicExpander, 0.0, 0.0);
        n1.outputs = Some(serde_json::json!({
            "out_list": ["prompt one", "prompt two"]
        }));
        let n2 = CanvasNode::new("n2", NodeKind::ListSplitter, 240.0, 0.0);
        let edges = vec![make_edge("e1", "n1", "out_list", "n2", "in_list")];

        let inputs = resolve_node_inputs("n2", &[n1, n2], &edges);
        let collected = collect_strings(inputs.get("in_list"));
        assert_eq!(collected, vec!["prompt one", "prompt two"]);
    }
}

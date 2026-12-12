use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

mod api;
mod bridge;
mod components;
mod image_utils;
mod nodes;
mod prompt_engine;
mod state;

use bridge::{register_ext_message_listener, register_storage_sync_listener, storage_get};
use components::flow_tab::FlowTab;
use components::header_tabs::{BottomDock, TopNavbar};
use components::history_tab::HistoryTab;
use components::magic_tab::MagicTab;
use components::settings_tab::SettingsTab;
use components::studio_tab::StudioTab;
use components::trends_tab::TrendsTab;
use nodes::NodesWorkspace;
use state::{
    ActiveTab, AppState, FlowBatch, HistoryEntry, PersistedHistoryPayload, PersistedSettings,
    FLOW_BATCHES_KEY, FLOW_PROJECT_URL_KEY, HISTORY_STORAGE_KEY,
};

#[derive(Deserialize)]
struct ExtMessage {
    action: String,
    keyword: Option<String>,
}

#[component]
fn App() -> impl IntoView {
    let state = AppState::new();

    // Load persisted settings and history on mount
    Effect::new(move |_| {
        spawn_local(async move {
            let keys = [
                "provider",
                "openrouter_model",
                "gemini_model",
                "groq_model",
                "openrouter_keys",
                "gemini_keys",
                "groq_keys",
                "min_image_size",
                "animated_bg",
                HISTORY_STORAGE_KEY,
                FLOW_PROJECT_URL_KEY,
                FLOW_BATCHES_KEY,
                "pendingMagicKeyword",
                "pendingContextScrape",
            ];
            if let Ok(json_str) = storage_get(&keys).await {
                if let Ok(parsed) = serde_json::from_str::<PersistedSettings>(&json_str) {
                    state.apply_persisted(parsed);
                }
                if let Ok(hist_payload) = serde_json::from_str::<PersistedHistoryPayload>(&json_str)
                {
                    if let Some(entries) = hist_payload.caelum_prompt_history_v1 {
                        state.history.set(entries);
                    }
                }
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&json_str) {
                    if let Some(flow_url) = val.get(FLOW_PROJECT_URL_KEY).and_then(|v| v.as_str()) {
                        state.flow_project_url.set(flow_url.to_string());
                    }
                    if let Some(raw_batches) = val.get(FLOW_BATCHES_KEY) {
                        if let Ok(batches) = serde_json::from_value::<Vec<FlowBatch>>(raw_batches.clone()) {
                            state.flow_batches.set(batches);
                        }
                    }
                    if let Some(kw) = val.get("pendingMagicKeyword").and_then(|v| v.as_str()) {
                        if !kw.trim().is_empty() {
                            state.magic_idea.set(kw.to_string());
                            state.active_tab.set(ActiveTab::Magic);
                            let _ = crate::bridge::storage_set(r#"{"pendingMagicKeyword":""}"#).await;
                        }
                    }
                    if val
                        .get("pendingContextScrape")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false)
                    {
                        state.active_tab.set(ActiveTab::Studio);
                        let _ = crate::bridge::storage_set(r#"{"pendingContextScrape":false}"#).await;
                    }
                }
            }
        });

        register_storage_sync_listener(move |delta_json| {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&delta_json) {
                if let Some(flow_url) = val.get(FLOW_PROJECT_URL_KEY).and_then(|v| v.as_str()) {
                    if state.flow_project_url.try_get_untracked().as_deref() != Some(flow_url) {
                        let _ = state.flow_project_url.try_set(flow_url.to_string());
                    }
                }
                if let Some(raw_batches) = val.get(FLOW_BATCHES_KEY) {
                    if let Ok(batches) = serde_json::from_value::<Vec<FlowBatch>>(raw_batches.clone()) {
                        let _ = state.flow_batches.try_set(batches);
                    }
                }
                if let Some(raw_hist) = val.get(HISTORY_STORAGE_KEY) {
                    if let Ok(entries) = serde_json::from_value::<Vec<HistoryEntry>>(raw_hist.clone()) {
                        let _ = state.history.try_set(entries);
                    }
                }
                if let Some(anim) = val.get("animated_bg").and_then(|v| v.as_bool()) {
                    let _ = state.animated_bg.try_set(anim);
                    crate::bridge::set_velaris_bg_enabled(anim);
                }
            }
        });

        register_ext_message_listener(move |raw| {
            if let Ok(msg) = serde_json::from_str::<ExtMessage>(&raw) {
                match msg.action.as_str() {
                    "fillMagicPrompt" => {
                        if let Some(kw) = msg.keyword {
                            let _ = state.magic_idea.try_set(kw);
                            let _ = state.active_tab.try_set(ActiveTab::Magic);
                            state.notify("Keyword loaded from Trends", false);
                        }
                    }
                    "contextMenuScrape" => {
                        let _ = state.active_tab.try_set(ActiveTab::Studio);
                    }
                    _ => {}
                }
            }
        });
    });

    // Track last desktop tab and sync body class for Nodes Mode
    Effect::new(move |_| {
        let current = state.active_tab.get();
        if !matches!(current, ActiveTab::Nodes | ActiveTab::Settings) {
            state.last_desktop_tab.set(current);
        }
        if let Some(body) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.body())
        {
            let _ = body
                .class_list()
                .toggle_with_force("nodes-mode-active", current == ActiveTab::Nodes);
        }
    });

    view! {
        // Ambient Obsidian-Crimson-Orange Radial Orbs
        <div class="ambient-orbs" aria-hidden="true">
            <div class="orb orb-1"></div>
            <div class="orb orb-2"></div>
        </div>

        <div class="app-shell">
            <TopNavbar state=state />

            <main class="main-stage">
                {move || match state.active_tab.get() {
                    ActiveTab::Nodes => view! { <NodesWorkspace state=state /> }.into_any(),
                    ActiveTab::Studio => view! { <StudioTab state=state /> }.into_any(),
                    ActiveTab::Magic => view! { <MagicTab state=state /> }.into_any(),
                    ActiveTab::Flow => view! { <FlowTab state=state /> }.into_any(),
                    ActiveTab::Trends => view! { <TrendsTab state=state /> }.into_any(),
                    ActiveTab::History => view! { <HistoryTab state=state /> }.into_any(),
                    ActiveTab::Settings => view! { <SettingsTab state=state /> }.into_any(),
                }}
            </main>

            <Show when=move || state.active_tab.get() != ActiveTab::Nodes>
                <BottomDock state=state />
            </Show>

            {move || state.toast.get().map(|(msg, is_err)| view! {
                <div
                    class=if is_err { "toast err" } else { "toast" }
                    on:click=move |_| state.toast.set(None)
                >
                    {msg}
                </div>
            })}
        </div>
    }
}

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

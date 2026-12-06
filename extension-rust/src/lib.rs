use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

mod api;
mod bridge;
mod components;
mod image_utils;
mod prompt_engine;
mod state;

use bridge::{register_ext_message_listener, storage_get};
use components::header_tabs::{BottomDock, TopNavbar};
use components::history_tab::HistoryTab;
use components::magic_tab::MagicTab;
use components::settings_tab::SettingsTab;
use components::studio_tab::StudioTab;
use components::trends_tab::TrendsTab;
use state::{
    ActiveTab, AppState, PersistedHistoryPayload, PersistedSettings, HISTORY_STORAGE_KEY,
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

        register_ext_message_listener(move |raw| {
            if let Ok(msg) = serde_json::from_str::<ExtMessage>(&raw) {
                match msg.action.as_str() {
                    "fillMagicPrompt" => {
                        if let Some(kw) = msg.keyword {
                            state.magic_idea.set(kw);
                            state.active_tab.set(ActiveTab::Magic);
                            state.notify("Keyword loaded from Trends", false);
                        }
                    }
                    "contextMenuScrape" => {
                        state.active_tab.set(ActiveTab::Studio);
                    }
                    _ => {}
                }
            }
        });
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
                    ActiveTab::Studio => view! { <StudioTab state=state /> }.into_any(),
                    ActiveTab::Magic => view! { <MagicTab state=state /> }.into_any(),
                    ActiveTab::Trends => view! { <TrendsTab state=state /> }.into_any(),
                    ActiveTab::History => view! { <HistoryTab state=state /> }.into_any(),
                    ActiveTab::Settings => view! { <SettingsTab state=state /> }.into_any(),
                }}
            </main>

            <BottomDock state=state />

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

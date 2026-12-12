use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::bridge::storage_get;
use crate::state::AppState;

use self::canvas_view::NodesCanvasWorkspace;
use self::graph_state::{GraphStore, PersistedNodesWorkspace, NODES_WORKSPACE_STORAGE_KEY};

pub mod add_catalog;
pub mod canvas_view;
pub mod context_menu;
pub mod dag_runner;
pub mod graph_state;
pub mod nodes_capture;
pub mod nodes_export;
pub mod nodes_flow;
pub mod nodes_prompt;
pub mod nodes_utility;
pub mod overlays;
pub mod wire_svg;

#[component]
pub fn NodesWorkspace(state: AppState) -> impl IntoView {
    let store = GraphStore::new();
    let hydrated = RwSignal::new(false);

    // Auto-load persisted nodes workspace from chrome.storage.local on mount
    Effect::new(move |_| {
        spawn_local(async move {
            let keys = [NODES_WORKSPACE_STORAGE_KEY];
            if let Ok(raw) = storage_get(&keys).await {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                    if let Some(ws_val) = val.get(NODES_WORKSPACE_STORAGE_KEY) {
                        if let Ok(persisted) =
                            serde_json::from_value::<PersistedNodesWorkspace>(ws_val.clone())
                        {
                            store.apply_persisted(persisted);
                        }
                    }
                }
            }
            hydrated.set(true);
        });
    });

    // Auto-save whenever pages, active_page_id, settings, or saved_flows change (after initial hydration)
    Effect::new(move |_| {
        let _pages = store.pages.get();
        let _active_id = store.active_page_id.get();
        let settings = store.settings.get();
        let _flows = store.saved_flows.get();

        if hydrated.get() && settings.auto_save {
            store.persist_to_storage();
        }
    });

    view! {
        <NodesCanvasWorkspace state=state store=store />
    }
}

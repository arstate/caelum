use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::bridge::{close_current_tab, open_fullscreen_tab};
use crate::state::{is_valid_flow_project_url, ActiveTab, AppState};

#[component]
pub fn TopNavbar(state: AppState) -> impl IntoView {
    let tab = state.active_tab;
    let toggle_nodes_drawer = move |kind: &'static str| {
        state.nodes_drawer.update(|cur| {
            if cur.as_deref() == Some(kind) {
                *cur = None;
            } else {
                *cur = Some(kind.to_string());
            }
        });
    };

    view! {
        <header class="top-navbar">
            <div class="brand-group">
                <svg class="brand-cat-logo" viewBox="0 0 512 512" width="36" height="36" aria-hidden="true" focusable="false">
                    <defs>
                        <linearGradient id="catCloseGrad" x1="10%" y1="10%" x2="90%" y2="90%">
                            <stop offset="0%" stop-color="#FFB878" />
                            <stop offset="48%" stop-color="#FF7A1A" />
                            <stop offset="100%" stop-color="#FF0055" />
                        </linearGradient>
                        <mask id="catCloseEyes">
                            <rect width="512" height="512" fill="white" />
                            <ellipse cx="164" cy="304" rx="44" ry="50" fill="black" />
                            <path d="M 292 316 Q 346 254 400 316" fill="none" stroke="black" stroke-width="26" stroke-linecap="round" />
                        </mask>
                    </defs>
                    <path
                        d="M 28 292 C 20 202, 30 78, 66 56 C 100 36, 152 94, 192 138 C 234 126, 278 126, 320 138 C 360 94, 412 36, 446 56 C 482 78, 492 202, 484 292 C 492 368, 464 432, 396 450 C 340 464, 172 464, 116 450 C 48 432, 20 368, 28 292 Z"
                        fill="url(#catCloseGrad)"
                        mask="url(#catCloseEyes)"
                    />
                    <circle cx="148" cy="282" r="15" fill="#EFF8FF" />
                </svg>
                <h1 class="brand-title">"Caelum"</h1>
                <span class="brand-version-pill mono-xs tabular-nums">"v2.2"</span>
            </div>

            <Show when=move || tab.get() == ActiveTab::Nodes>
                <nav class="nodes-mode-switcher" aria-label="Workspace Mode">
                    <div class="nodes-mode-pill-track" role="tablist">
                        <button
                            type="button"
                            role="tab"
                            aria-selected="true"
                            class="nodes-mode-tab active"
                        >
                            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <rect x="16" y="16" width="6" height="6" rx="1"></rect>
                                <rect x="2" y="16" width="6" height="6" rx="1"></rect>
                                <rect x="9" y="2" width="6" height="6" rx="1"></rect>
                                <path d="M5 16v-3a1 1 0 0 1 1-1h12a1 1 0 0 1 1 1v3"></path>
                                <path d="M12 12V8"></path>
                            </svg>
                            <span>"Nodes"</span>
                        </button>
                        <button
                            type="button"
                            role="tab"
                            aria-selected="false"
                            class="nodes-mode-tab"
                            on:click=move |_| {
                                let target = state.last_desktop_tab.get_untracked();
                                let next = if matches!(target, ActiveTab::Nodes | ActiveTab::Settings) {
                                    ActiveTab::Studio
                                } else {
                                    target
                                };
                                tab.set(next);
                            }
                        >
                            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <circle cx="12" cy="12" r="10"></circle>
                                <path d="m14.31 8 5.74 9.94"></path>
                                <path d="M9.69 8h11.48"></path>
                                <path d="m7.38 12 5.74-9.94"></path>
                                <path d="M9.69 16 3.95 6.06"></path>
                                <path d="M14.31 16H2.83"></path>
                                <path d="m16.62 12-5.74 9.94"></path>
                            </svg>
                            <span>"Studio Mode"</span>
                        </button>
                    </div>
                </nav>
            </Show>

            <div class="header-actions">
                <Show when=move || tab.get() == ActiveTab::Nodes>
                    <div class="nodes-top-actions">
                        <button
                            type="button"
                            class="nodes-top-btn run-cta"
                            disabled=move || state.nodes_running.get()
                            title="Run entire DAG pipeline"
                            on:click=move |_| state.nodes_run_seq.update(|n| *n = n.saturating_add(1))
                        >
                            <svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <polygon points="6 3 20 12 6 21 6 3"></polygon>
                            </svg>
                            <span>{move || if state.nodes_running.get() { "Running..." } else { "Run" }}</span>
                        </button>

                        <button
                            type="button"
                            class=move || if state.nodes_drawer.get().as_deref() == Some("flows") { "nodes-top-btn active" } else { "nodes-top-btn" }
                            title="Saved Flows & Templates"
                            on:click=move |_| toggle_nodes_drawer("flows")
                        >
                            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="m12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z"></path>
                                <path d="m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65"></path>
                                <path d="m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65"></path>
                            </svg>
                            <span>"Flows"</span>
                        </button>

                        <button
                            type="button"
                            class=move || if state.nodes_drawer.get().as_deref() == Some("runs") { "nodes-top-btn active" } else { "nodes-top-btn" }
                            title="Pipeline History & Runs"
                            on:click=move |_| toggle_nodes_drawer("runs")
                        >
                            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"></path>
                                <path d="M3 3v5h5"></path>
                                <path d="M12 7v5l4 2"></path>
                            </svg>
                            <span>"Runs"</span>
                        </button>

                        <button
                            type="button"
                            class=move || if state.nodes_drawer.get().as_deref() == Some("share") { "nodes-top-btn active" } else { "nodes-top-btn" }
                            title="Share & Export Flow JSON"
                            on:click=move |_| toggle_nodes_drawer("share")
                        >
                            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <circle cx="18" cy="5" r="3"></circle>
                                <circle cx="6" cy="12" r="3"></circle>
                                <circle cx="18" cy="19" r="3"></circle>
                                <line x1="8.59" x2="15.42" y1="13.51" y2="17.49"></line>
                                <line x1="15.41" x2="8.59" y1="6.51" y2="10.49"></line>
                            </svg>
                            <span>"Share"</span>
                        </button>
                    </div>
                </Show>

                <Show when=move || tab.get() == ActiveTab::Flow>
                    {move || {
                        let linked = is_valid_flow_project_url(&state.flow_project_url.get());
                        view! {
                            <button
                                type="button"
                                class=if linked { "flow-link-pill linked" } else { "flow-link-pill unlinked" }
                                title="Configure Google Flow Project URL"
                                on:click=move |_| {
                                    state.flow_url_drawer_open.update(|v| *v = !*v);
                                }
                            >
                                <span class="flow-link-dot"></span>
                                <span>{if linked { "Linked" } else { "Unlinked" }}</span>
                            </button>
                        }
                    }}
                </Show>

                <button
                    type="button"
                    id="caelum-fullscreen-btn"
                    class="dock-item settings-dock-btn"
                    aria-label="Open Fullscreen Tab"
                    title="Open Fullscreen Tab / Close Tab"
                    on:click=move |_| {
                        let is_wide = web_sys::window()
                            .and_then(|w| w.inner_width().ok())
                            .and_then(|v| v.as_f64())
                            .map(|w| w >= 960.0)
                            .unwrap_or(false);
                        spawn_local(async move {
                            if is_wide {
                                let _ = close_current_tab().await;
                            } else {
                                let _ = open_fullscreen_tab().await;
                            }
                        });
                    }
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <polyline points="15 3 21 3 21 9"></polyline>
                        <polyline points="9 21 3 21 3 15"></polyline>
                        <line x1="21" y1="3" x2="14" y2="10"></line>
                        <line x1="3" y1="21" x2="10" y2="14"></line>
                    </svg>
                    <span class="dock-label-wrap"><span class="dock-label">"Fullscreen"</span></span>
                </button>

                <button
                    type="button"
                    role="tab"
                    aria-label="Settings"
                    title="Settings"
                    aria-selected=move || {
                        if tab.get() == ActiveTab::Settings
                            || (tab.get() == ActiveTab::Nodes
                                && state.nodes_drawer.get().as_deref() == Some("settings"))
                        {
                            "true"
                        } else {
                            "false"
                        }
                    }
                    class=move || {
                        let is_active = tab.get() == ActiveTab::Settings
                            || (tab.get() == ActiveTab::Nodes
                                && state.nodes_drawer.get().as_deref() == Some("settings"));
                        if is_active {
                            "dock-item settings-dock-btn active"
                        } else {
                            "dock-item settings-dock-btn"
                        }
                    }
                    on:click=move |_| {
                        if tab.get_untracked() == ActiveTab::Nodes {
                            toggle_nodes_drawer("settings");
                            return;
                        }
                        if tab.get_untracked() == ActiveTab::Settings {
                            let target = state.last_desktop_tab.get_untracked();
                            let next = if matches!(target, ActiveTab::Nodes | ActiveTab::Settings) {
                                ActiveTab::Studio
                            } else {
                                target
                            };
                            tab.set(next);
                        } else {
                            tab.set(ActiveTab::Settings);
                        }
                    }
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"></path>
                        <circle cx="12" cy="12" r="3"></circle>
                    </svg>
                    <span class="dock-label-wrap"><span class="dock-label">"Settings"</span></span>
                </button>
            </div>
        </header>
    }
}

#[component]
pub fn BottomDock(state: AppState) -> impl IntoView {
    let tab = state.active_tab;

    view! {
        <nav class="dock-wrap" aria-label="Prompt Studio tabs">
            <div class="frosted-bar dock-bar" role="tablist">
                <button
                    type="button"
                    role="tab"
                    aria-label="Nodes"
                    title="Nodes"
                    aria-selected=move || if tab.get() == ActiveTab::Nodes { "true" } else { "false" }
                    class=move || if tab.get() == ActiveTab::Nodes { "dock-item active" } else { "dock-item" }
                    on:click=move |_| tab.set(ActiveTab::Nodes)
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <rect x="16" y="16" width="6" height="6" rx="1"></rect>
                        <rect x="2" y="16" width="6" height="6" rx="1"></rect>
                        <rect x="9" y="2" width="6" height="6" rx="1"></rect>
                        <path d="M5 16v-3a1 1 0 0 1 1-1h12a1 1 0 0 1 1 1v3"></path>
                        <path d="M12 12V8"></path>
                    </svg>
                    <span class="dock-label-wrap"><span class="dock-label">"Nodes"</span></span>
                </button>

                <button
                    type="button"
                    role="tab"
                    aria-label="Studio"
                    title="Studio"
                    aria-selected=move || if tab.get() == ActiveTab::Studio { "true" } else { "false" }
                    class=move || if tab.get() == ActiveTab::Studio { "dock-item active" } else { "dock-item" }
                    on:click=move |_| tab.set(ActiveTab::Studio)
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <rect width="7" height="7" x="3" y="3" rx="2"></rect>
                        <rect width="7" height="7" x="14" y="3" rx="2"></rect>
                        <rect width="7" height="7" x="14" y="14" rx="2"></rect>
                        <rect width="7" height="7" x="3" y="14" rx="2"></rect>
                    </svg>
                    <span class="dock-label-wrap"><span class="dock-label">"Studio"</span></span>
                </button>

                <button
                    type="button"
                    role="tab"
                    aria-label="Magic"
                    title="Magic"
                    aria-selected=move || if tab.get() == ActiveTab::Magic { "true" } else { "false" }
                    class=move || if tab.get() == ActiveTab::Magic { "dock-item active" } else { "dock-item" }
                    on:click=move |_| tab.set(ActiveTab::Magic)
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"></path>
                        <path d="M20 3v4"></path>
                        <path d="M22 5h-4"></path>
                    </svg>
                    <span class="dock-label-wrap"><span class="dock-label">"Magic"</span></span>
                </button>

                <button
                    type="button"
                    role="tab"
                    aria-label="Flow"
                    title="Flow"
                    aria-selected=move || if tab.get() == ActiveTab::Flow { "true" } else { "false" }
                    class=move || if tab.get() == ActiveTab::Flow { "dock-item active" } else { "dock-item" }
                    on:click=move |_| tab.set(ActiveTab::Flow)
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M12 3l1.912 5.813a2 2 0 0 0 1.275 1.275L21 12l-5.813 1.912a2 2 0 0 0-1.275 1.275L12 21l-1.912-5.813a2 2 0 0 0-1.275-1.275L3 12l5.813-1.912a2 2 0 0 0 1.275-1.275L12 3z"></path>
                    </svg>
                    <span class="dock-label-wrap"><span class="dock-label">"Flow"</span></span>
                </button>

                <button
                    type="button"
                    role="tab"
                    aria-label="Trends"
                    title="Trends"
                    aria-selected=move || if tab.get() == ActiveTab::Trends { "true" } else { "false" }
                    class=move || if tab.get() == ActiveTab::Trends { "dock-item active" } else { "dock-item" }
                    on:click=move |_| tab.set(ActiveTab::Trends)
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M3 3v16a2 2 0 0 0 2 2h16"></path>
                        <path d="m19 9-5 5-4-4-3 3"></path>
                    </svg>
                    <span class="dock-label-wrap"><span class="dock-label">"Trends"</span></span>
                </button>

                <button
                    type="button"
                    role="tab"
                    aria-label="History"
                    title="History"
                    aria-selected=move || if tab.get() == ActiveTab::History { "true" } else { "false" }
                    class=move || if tab.get() == ActiveTab::History { "dock-item active" } else { "dock-item" }
                    on:click=move |_| tab.set(ActiveTab::History)
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"></path>
                        <path d="M3 3v5h5"></path>
                        <path d="M12 7v5l3 2"></path>
                    </svg>
                    <span class="dock-label-wrap"><span class="dock-label">"History"</span></span>
                </button>
            </div>
        </nav>
    }
}

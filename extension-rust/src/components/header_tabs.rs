use leptos::prelude::*;

use crate::state::{is_valid_flow_project_url, ActiveTab, AppState};

#[component]
pub fn TopNavbar(state: AppState) -> impl IntoView {
    let tab = state.active_tab;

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
            </div>

            <div class="header-actions">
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
                    role="tab"
                    aria-label="Settings"
                    title="Settings"
                    aria-selected=move || if tab.get() == ActiveTab::Settings { "true" } else { "false" }
                    class=move || {
                        if tab.get() == ActiveTab::Settings {
                            "dock-item settings-dock-btn active"
                        } else {
                            "dock-item settings-dock-btn"
                        }
                    }
                    on:click=move |_| {
                        if tab.get_untracked() == ActiveTab::Settings {
                            tab.set(ActiveTab::Studio);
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

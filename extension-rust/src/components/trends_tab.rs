use leptos::prelude::*;
use serde::Serialize;
use wasm_bindgen_futures::spawn_local;

use crate::bridge::scrape_trends;
use crate::components::morph_dropdown::{DropdownOption, MorphDropdown};
use crate::state::{ActiveTab, AppState, TrendItem};

const PLATFORM_OPTIONS: &[DropdownOption] = &[
    DropdownOption {
        value: "adobe_stock",
        label: "Adobe Stock",
    },
    DropdownOption {
        value: "shutterstock",
        label: "Shutterstock",
    },
];

const REGION_OPTIONS: &[DropdownOption] = &[
    DropdownOption {
        value: "global",
        label: "Global",
    },
    DropdownOption {
        value: "asia",
        label: "Asia",
    },
    DropdownOption {
        value: "europe",
        label: "Europe",
    },
    DropdownOption {
        value: "middle_east",
        label: "Middle East",
    },
    DropdownOption {
        value: "americas",
        label: "Americas",
    },
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ScrapeTrendsPayload {
    platform: String,
    region: String,
    keep_open: bool,
}

#[component]
pub fn TrendsTab(state: AppState) -> impl IntoView {
    let on_harvest = move |_| {
        if state.is_busy.get_untracked() {
            return;
        }
        state.is_busy.set(true);
        state.status_text.set("Harvesting...".to_string());
        state.status_error.set(false);

        let payload = ScrapeTrendsPayload {
            platform: state.trend_platform.get_untracked(),
            region: state.trend_region.get_untracked(),
            keep_open: state.trend_keep_open.get_untracked(),
        };
        let opts_json = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string());

        spawn_local(async move {
            match scrape_trends(&opts_json).await {
                Ok(json_str) => {
                    let parsed: Vec<TrendItem> = serde_json::from_str(&json_str).unwrap_or_default();
                    let n = parsed.len();
                    state.trends.set(parsed);
                    state.status_text.set(format!("{} trends", n));
                    state.notify(format!("Harvested {} trend(s)", n), false);
                }
                Err(e) => {
                    state.status_text.set("Trends error".to_string());
                    state.status_error.set(true);
                    state.notify(e, true);
                }
            }
            state.is_busy.set(false);
        });
    };

    view! {
        <section class="tab-panel tab-panel-enter">
            <section class="surface-card-glow glass-card" aria-label="Realtime Trends">
                <div class="card-header">
                    <div class="title-with-icon">
                        <svg class="crimson-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M3 3v16a2 2 0 0 0 2 2h16"></path>
                            <path d="m19 9-5 5-4-4-3 3"></path>
                        </svg>
                        <h2 class="card-title">"Realtime Trends"</h2>
                    </div>
                    <button
                        type="button"
                        class="tactile btn-glow-glass btn-sm-pill"
                        disabled=move || state.is_busy.get()
                        on:click=on_harvest
                    >
                        <svg class="accent-icon" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"></path>
                            <path d="M3 3v5h5"></path>
                            <path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16"></path>
                            <path d="M16 16h5v5"></path>
                        </svg>
                        <span>{move || if state.is_busy.get() { "Loading..." } else { "Fetch Trends" }}</span>
                    </button>
                </div>

                <div class="row-2">
                    <div class="field-group">
                        <span class="field-label">"Platform"</span>
                        <MorphDropdown
                            options=PLATFORM_OPTIONS
                            value=state.trend_platform.into()
                            on_change=Callback::new(move |val| state.trend_platform.set(val))
                            compact=true
                            aria_label="Select trend platform"
                        />
                    </div>
                    <div class="field-group">
                        <span class="field-label">"Region"</span>
                        <MorphDropdown
                            options=REGION_OPTIONS
                            value=state.trend_region.into()
                            on_change=Callback::new(move |val| state.trend_region.set(val))
                            compact=true
                            aria_label="Select trend region"
                        />
                    </div>
                </div>

                <label class="meta-toggle-pill">
                    <span class="meta-toggle-left">
                        <span class="meta-toggle-title">"Keep Tab Open"</span>
                    </span>
                    <span class="meta-toggle-right">
                        <span class="mono-xs muted">
                            {move || if state.trend_keep_open.get() { "ON" } else { "OFF" }}
                        </span>
                        <input
                            type="checkbox"
                            class="pill-check"
                            prop:checked=move || state.trend_keep_open.get()
                            on:change=move |ev| {
                                state.trend_keep_open.set(event_target_checked(&ev));
                            }
                        />
                    </span>
                </label>

                <p class="card-subcopy">
                    "Select a trending keyword to send it directly to the Magic batch generator."
                </p>

                {move || {
                    let items = state.trends.get();
                    if items.is_empty() {
                        view! {
                            <div class="empty-state">"No trends loaded yet. Click Fetch Trends."</div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="trend-list" role="list">
                                {items.into_iter().enumerate().map(|(idx, item)| {
                                    let kw = item.term.clone();
                                    let item_url = item.url.clone();
                                    let has_url = !item_url.is_empty();
                                    let plat_badge = match item.platform.as_str() {
                                        "shutterstock" => "SS",
                                        "adobe_stock" => "Adobe",
                                        _ => "",
                                    };
                                    let rank = idx + 1;
                                    let is_top = rank == 1;
                                    let has_metrics = !item.growth.is_empty() || !item.demand.is_empty() || !item.results.is_empty();
                                    let sub_text = if !item.growth.is_empty() || !item.demand.is_empty() {
                                        format!("G: {} · D: {}", item.growth, item.demand)
                                    } else {
                                        item.results.clone()
                                    };
                                    let kw_key = kw.clone();
                                    view! {
                                        <div
                                            role="button"
                                            tabindex="0"
                                            class="tactile trend-pill-row"
                                            on:click=move |_| {
                                                state.magic_idea.set(kw.clone());
                                                state.active_tab.set(ActiveTab::Magic);
                                                state.notify(format!("Queued in Magic: {}", kw), false);
                                            }
                                            on:keydown=move |ev| {
                                                if ev.key() == "Enter" || ev.key() == " " {
                                                    ev.prevent_default();
                                                    state.magic_idea.set(kw_key.clone());
                                                    state.active_tab.set(ActiveTab::Magic);
                                                    state.notify(format!("Queued in Magic: {}", kw_key), false);
                                                }
                                            }
                                        >
                                            <span class="trend-term-wrap">
                                                <span class="trend-term">{item.term}</span>
                                                {(has_metrics || !plat_badge.is_empty()).then(|| view! {
                                                    <span class="trend-sub">
                                                        {if !plat_badge.is_empty() && has_metrics {
                                                            format!("{} · {}", plat_badge, sub_text)
                                                        } else if !plat_badge.is_empty() {
                                                            plat_badge.to_string()
                                                        } else {
                                                            sub_text
                                                        }}
                                                    </span>
                                                })}
                                            </span>
                                            <span class="trend-row-actions">
                                                {has_url.then(|| view! {
                                                    <a
                                                        class="tactile btn-mini trend-link-btn"
                                                        href=item_url
                                                        target="_blank"
                                                        rel="noopener noreferrer"
                                                        title="Open source tab"
                                                        on:click=|ev| ev.stop_propagation()
                                                    >
                                                        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                            <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"></path>
                                                            <polyline points="15 3 21 3 21 9"></polyline>
                                                            <line x1="10" y1="14" x2="21" y2="3"></line>
                                                        </svg>
                                                    </a>
                                                })}
                                                <span class=if is_top { "rank-pill rank-top tabular-nums" } else { "rank-pill tabular-nums" }>
                                                    {format!("#{}", rank)}
                                                </span>
                                            </span>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }
                }}
            </section>
        </section>
    }
}

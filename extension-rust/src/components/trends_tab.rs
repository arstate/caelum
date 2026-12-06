use leptos::prelude::*;
use serde::Serialize;
use wasm_bindgen_futures::spawn_local;

use crate::bridge::{close_trends_tabs, scrape_trends};
use crate::components::morph_dropdown::{DropdownOption, MorphDropdown};
use crate::state::{ActiveTab, AppState, QueueItem, TrendItem};

const PLATFORM_OPTIONS: &[DropdownOption] = &[
    DropdownOption {
        value: "adobe_stock",
        label: "Adobe Stock",
    },
    DropdownOption {
        value: "shutterstock",
        label: "Shutterstock",
    },
    DropdownOption {
        value: "all",
        label: "All Platforms",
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

const ASSET_OPTIONS: &[DropdownOption] = &[
    DropdownOption {
        value: "all",
        label: "All Assets",
    },
    DropdownOption {
        value: "photo",
        label: "Images",
    },
    DropdownOption {
        value: "vector",
        label: "Vectors",
    },
    DropdownOption {
        value: "illust",
        label: "Illustrations",
    },
    DropdownOption {
        value: "video",
        label: "Videos",
    },
];

const SORT_OPTIONS: &[DropdownOption] = &[
    DropdownOption {
        value: "downloads",
        label: "Downloads",
    },
    DropdownOption {
        value: "relevance",
        label: "Relevance",
    },
    DropdownOption {
        value: "featured",
        label: "Featured",
    },
    DropdownOption {
        value: "newest",
        label: "Newest",
    },
    DropdownOption {
        value: "undiscovered",
        label: "Undiscovered",
    },
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ScrapeTrendsPayload {
    platform: String,
    region: String,
    asset_type: String,
    sort_by: String,
    keep_open: bool,
}

fn asset_type_badge(asset_type: &str) -> &'static str {
    match asset_type {
        "video" => "VIDEO",
        "vector" => "VECTOR",
        "illust" => "ILLUST",
        _ => "PHOTO",
    }
}

fn platform_short(platform: &str) -> &'static str {
    match platform {
        "shutterstock" => "SS",
        "adobe_stock" => "Adobe",
        _ => "Stock",
    }
}

fn metric_summary(item: &TrendItem) -> (String, bool) {
    if !item.growth.is_empty() && !item.demand.is_empty() {
        (format!("{} · {}", item.growth, item.demand), true)
    } else if !item.growth.is_empty() {
        (item.growth.clone(), true)
    } else if !item.results.is_empty() {
        (item.results.clone(), false)
    } else if !item.demand.is_empty() {
        (item.demand.clone(), false)
    } else {
        ("Trending".to_string(), false)
    }
}

#[component]
pub fn TrendsTab(state: AppState) -> impl IntoView {
    let on_harvest = move |_| {
        if state.is_busy.get_untracked() {
            return;
        }
        state.is_busy.set(true);
        state.busy_source.set(Some("trends"));
        state.status_text.set("Harvesting...".to_string());
        state.status_error.set(false);

        let plat_val = state.trend_platform.get_untracked();
        let reg_val = state.trend_region.get_untracked();
        let asset_val = state.trend_asset_type.get_untracked();
        let sort_val = state.trend_sort.get_untracked();
        let keep_open = state.trend_keep_open.get_untracked();

        spawn_local(async move {
            let platforms: Vec<&str> = if plat_val == "all" {
                vec!["adobe_stock", "shutterstock"]
            } else {
                vec![plat_val.as_str()]
            };

            let mut collected: Vec<TrendItem> = Vec::new();
            let mut last_err: Option<String> = None;

            for plat in platforms {
                let payload = ScrapeTrendsPayload {
                    platform: plat.to_string(),
                    region: reg_val.clone(),
                    asset_type: asset_val.clone(),
                    sort_by: sort_val.clone(),
                    keep_open,
                };
                let opts_json =
                    serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string());
                match scrape_trends(&opts_json).await {
                    Ok(json_str) => {
                        if let Ok(mut parsed) = serde_json::from_str::<Vec<TrendItem>>(&json_str) {
                            collected.append(&mut parsed);
                        }
                    }
                    Err(e) => {
                        last_err = Some(e);
                    }
                }
            }

            if !collected.is_empty() {
                let n = collected.len();
                state.trends.set(collected);
                state.status_text.set(format!("{} trends", n));
                state.notify(format!("Harvested {} trend(s)", n), false);
            } else if let Some(err) = last_err {
                state.status_text.set("Trends error".to_string());
                state.status_error.set(true);
                state.notify(err, true);
            } else {
                state.status_text.set("0 trends".to_string());
                state.notify("No trends found".to_string(), false);
            }
            state.is_busy.set(false);
            state.busy_source.set(None);
        });
    };

    let send_to_studio = move |item: TrendItem| {
        if item.thumb_url.is_empty() {
            state.notify("No thumbnail image on this trend".to_string(), true);
            return;
        }
        let id = format!(
            "trend-{}-{}",
            js_sys::Date::now() as u64,
            item.term.len()
        );
        let q_item = QueueItem {
            id: id.clone(),
            url: item.thumb_url.clone(),
            alt: item.term.clone(),
            width: 800,
            height: 600,
            selected: true,
            is_upload: false,
            base64_jpeg: None,
        };
        state.queue.update(|q| {
            if !q.iter().any(|existing| existing.url == q_item.url) {
                q.insert(0, q_item);
            }
        });
        state.active_tab.set(ActiveTab::Studio);
        state.notify(format!("Sent \"{}\" to Studio", item.term), false);
    };

    let send_to_magic = move |term: String| {
        state.magic_idea.set(term.clone());
        state.active_tab.set(ActiveTab::Magic);
        state.notify(format!("Queued \"{}\" in Magic", term), false);
    };

    view! {
        <section class="tab-panel tab-panel-enter">
            <section class="surface-card-glow glass-card" aria-label="Realtime Trends">
                <div class="card-header">
                    <div class="title-with-icon">
                        <svg class="crimson-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M3 3v16a2 2 0 0 0 2 2h16"></path>
                            <path d="m19 9-5 5-4-4-3 3"></path>
                        </svg>
                        <h2 class="card-title">"Realtime Trends"</h2>
                    </div>
                    <button
                        type="button"
                        class=move || if state.busy_source.get() == Some("trends") { "tactile shiny-btn btn-glow-glass btn-sm-pill is-loading" } else { "tactile shiny-btn btn-glow-glass btn-sm-pill" }
                        disabled=move || state.is_busy.get()
                        on:click=on_harvest
                    >
                        <svg
                            class="accent-icon"
                            width="13"
                            height="13"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.85"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            aria-hidden="true"
                        >
                            <path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"></path>
                            <path d="M3 3v5h5"></path>
                            <path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16"></path>
                            <path d="M16 16h5v5"></path>
                        </svg>
                        <span>{move || if state.busy_source.get() == Some("trends") { "Fetching..." } else { "Fetch Trends" }}</span>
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

                <div class="row-2">
                    <div class="field-group">
                        <span class="field-label">"Asset"</span>
                        <MorphDropdown
                            options=ASSET_OPTIONS
                            value=state.trend_asset_type.into()
                            on_change=Callback::new(move |val| state.trend_asset_type.set(val))
                            compact=true
                            aria_label="Select asset type"
                        />
                    </div>
                    <div class="field-group">
                        <span class="field-label">"Sort By"</span>
                        <MorphDropdown
                            options=SORT_OPTIONS
                            value=state.trend_sort.into()
                            on_change=Callback::new(move |val| state.trend_sort.set(val))
                            compact=true
                            aria_label="Select sort order"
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
                                let checked = event_target_checked(&ev);
                                state.trend_keep_open.set(checked);
                                if !checked {
                                    spawn_local(async move {
                                        let _ = close_trends_tabs().await;
                                    });
                                }
                            }
                        />
                    </span>
                </label>
            </section>

            {move || {
                let active_filter = state.trend_asset_type.get();
                let active_plat = state.trend_platform.get();
                let filtered: Vec<TrendItem> = state.trends.get()
                    .into_iter()
                    .filter(|item| {
                        let type_ok = active_filter == "all"
                            || item.asset_type.is_empty()
                            || item.asset_type == active_filter;
                        let plat_ok = active_plat == "all"
                            || item.platform.is_empty()
                            || item.platform == active_plat;
                        type_ok && plat_ok
                    })
                    .collect();

                if filtered.is_empty() {
                    view! {
                        <section class="surface-card-glow glass-card">
                            <div class="empty-state">
                                {if state.trends.with(|t| t.is_empty()) {
                                    "No trends loaded yet. Click Fetch Trends."
                                } else {
                                    "No trends match the selected asset filter."
                                }}
                            </div>
                        </section>
                    }.into_any()
                } else {
                    let mut iter = filtered.into_iter().enumerate();
                    let hero = iter.next();
                    let rest: Vec<(usize, TrendItem)> = iter.collect();

                    view! {
                        <div class="trend-feed">
                            {hero.map(|(idx, item)| {
                                let item_studio = item.clone();
                                let term_magic = item.term.clone();
                                let item_url = item.url.clone();
                                let has_url = !item_url.is_empty();
                                let has_thumb = !item.thumb_url.is_empty();
                                let thumb = item.thumb_url.clone();
                                let plat = platform_short(&item.platform);
                                let badge = asset_type_badge(&item.asset_type);
                                let (metric_text, highlight) = metric_summary(&item);
                                let rank = idx + 1;

                                view! {
                                    <article class="trend-card trend-hero trend-row-glass">
                                        <div class="trend-hero-media">
                                            {if has_thumb {
                                                view! {
                                                    <img src=thumb alt=item.term.clone() loading="lazy" class="trend-hero-img" />
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <div class="trend-hero-placeholder">
                                                        <svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true">
                                                            <rect x="3" y="3" width="18" height="18" rx="3"></rect>
                                                            <circle cx="8.5" cy="8.5" r="1.5"></circle>
                                                            <path d="m21 15-5-5L5 21"></path>
                                                        </svg>
                                                    </div>
                                                }.into_any()
                                            }}
                                            <div class="trend-hero-scrim"></div>
                                            <span class="trend-rank-badge rank-top tabular-nums">{rank}</span>
                                            <span class=if highlight { "trend-hero-metric highlight tabular-nums" } else { "trend-hero-metric tabular-nums" }>
                                                {metric_text.clone()}
                                            </span>
                                            <div class="trend-hero-footer">
                                                <div class="trend-hero-info">
                                                    <h3 class="trend-hero-title">{item.term}</h3>
                                                    <p class="trend-hero-meta">
                                                        {format!("{} · {} · #1", badge, plat)}
                                                    </p>
                                                </div>
                                                <div class="trend-action-cluster">
                                                    <button
                                                        type="button"
                                                        class="tactile trend-action-btn"
                                                        title="Send thumbnail to Studio"
                                                        aria-label="Send to Studio"
                                                        on:click=move |_| send_to_studio(item_studio.clone())
                                                    >
                                                        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                            <rect width="7" height="7" x="3" y="3" rx="1"></rect>
                                                            <rect width="7" height="7" x="14" y="3" rx="1"></rect>
                                                            <rect width="7" height="7" x="14" y="14" rx="1"></rect>
                                                            <rect width="7" height="7" x="3" y="14" rx="1"></rect>
                                                        </svg>
                                                    </button>
                                                    <button
                                                        type="button"
                                                        class="tactile trend-action-btn accent"
                                                        title="Use keyword in Magic"
                                                        aria-label="Use in Magic"
                                                        on:click=move |_| send_to_magic(term_magic.clone())
                                                    >
                                                        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                            <line x1="21" x2="14" y1="4" y2="4"></line>
                                                            <line x1="10" x2="3" y1="4" y2="4"></line>
                                                            <line x1="21" x2="12" y1="12" y2="12"></line>
                                                            <line x1="8" x2="3" y1="12" y2="12"></line>
                                                            <line x1="21" x2="16" y1="20" y2="20"></line>
                                                            <line x1="12" x2="3" y1="20" y2="20"></line>
                                                            <line x1="14" x2="14" y1="2" y2="6"></line>
                                                            <line x1="8" x2="8" y1="10" y2="14"></line>
                                                            <line x1="16" x2="16" y1="18" y2="22"></line>
                                                        </svg>
                                                    </button>
                                                    {has_url.then(|| view! {
                                                        <a
                                                            href=item_url
                                                            target="_blank"
                                                            rel="noopener noreferrer"
                                                            class="tactile trend-action-btn"
                                                            title="Open source tab"
                                                            aria-label="Open Source"
                                                        >
                                                            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                                <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"></path>
                                                                <polyline points="15 3 21 3 21 9"></polyline>
                                                                <line x1="10" y1="14" x2="21" y2="3"></line>
                                                            </svg>
                                                        </a>
                                                    })}
                                                </div>
                                            </div>
                                        </div>
                                    </article>
                                }
                            })}

                            {(!rest.is_empty()).then(|| view! {
                                <div class="trend-bento-grid">
                                    {rest.into_iter().map(|(idx, item)| {
                                        let item_studio = item.clone();
                                        let term_magic = item.term.clone();
                                        let item_url = item.url.clone();
                                        let has_url = !item_url.is_empty();
                                        let has_thumb = !item.thumb_url.is_empty();
                                        let thumb = item.thumb_url.clone();
                                        let plat = platform_short(&item.platform);
                                        let badge = asset_type_badge(&item.asset_type);
                                        let (metric_text, highlight) = metric_summary(&item);
                                        let rank = idx + 1;
                                        let badge_class = match item.asset_type.as_str() {
                                            "vector" | "illust" => "trend-type-pill warm",
                                            "video" => "trend-type-pill crimson",
                                            _ => "trend-type-pill ice",
                                        };

                                        view! {
                                            <article class="trend-card trend-grid-card trend-row-glass">
                                                <div class="trend-card-thumb-wrap">
                                                    {if has_thumb {
                                                        view! {
                                                            <img src=thumb alt=item.term.clone() loading="lazy" class="trend-card-thumb" />
                                                        }.into_any()
                                                    } else {
                                                        view! {
                                                            <div class="trend-card-placeholder">
                                                                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true">
                                                                    <rect x="3" y="3" width="18" height="18" rx="3"></rect>
                                                                    <circle cx="8.5" cy="8.5" r="1.5"></circle>
                                                                    <path d="m21 15-5-5L5 21"></path>
                                                                </svg>
                                                            </div>
                                                        }.into_any()
                                                    }}
                                                    <span class="trend-rank-badge small tabular-nums">{rank}</span>
                                                    <span class=badge_class>{badge}</span>
                                                </div>
                                                <div class="trend-card-body">
                                                    <h3 class="trend-card-title">{item.term}</h3>
                                                    <span class=if highlight { "trend-card-metric highlight tabular-nums" } else { "trend-card-metric tabular-nums" }>
                                                        {format!("{} · {}", plat, metric_text)}
                                                    </span>
                                                </div>
                                                <div class="trend-card-actions">
                                                    <button
                                                        type="button"
                                                        class="tactile trend-card-btn"
                                                        title="Send thumbnail to Studio"
                                                        aria-label="Send to Studio"
                                                        on:click=move |_| send_to_studio(item_studio.clone())
                                                    >
                                                        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                            <rect width="7" height="7" x="3" y="3" rx="1"></rect>
                                                            <rect width="7" height="7" x="14" y="3" rx="1"></rect>
                                                            <rect width="7" height="7" x="14" y="14" rx="1"></rect>
                                                            <rect width="7" height="7" x="3" y="14" rx="1"></rect>
                                                        </svg>
                                                    </button>
                                                    <button
                                                        type="button"
                                                        class="tactile trend-card-btn accent"
                                                        title="Use keyword in Magic"
                                                        aria-label="Use in Magic"
                                                        on:click=move |_| send_to_magic(term_magic.clone())
                                                    >
                                                        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                            <line x1="21" x2="14" y1="4" y2="4"></line>
                                                            <line x1="10" x2="3" y1="4" y2="4"></line>
                                                            <line x1="21" x2="12" y1="12" y2="12"></line>
                                                            <line x1="8" x2="3" y1="12" y2="12"></line>
                                                            <line x1="21" x2="16" y1="20" y2="20"></line>
                                                            <line x1="12" x2="3" y1="20" y2="20"></line>
                                                            <line x1="14" x2="14" y1="2" y2="6"></line>
                                                            <line x1="8" x2="8" y1="10" y2="14"></line>
                                                            <line x1="16" x2="16" y1="18" y2="22"></line>
                                                        </svg>
                                                    </button>
                                                    {has_url.then(|| view! {
                                                        <a
                                                            href=item_url
                                                            target="_blank"
                                                            rel="noopener noreferrer"
                                                            class="tactile trend-card-btn"
                                                            title="Open source tab"
                                                            aria-label="Open Source"
                                                        >
                                                            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                                <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"></path>
                                                                <polyline points="15 3 21 3 21 9"></polyline>
                                                                <line x1="10" y1="14" x2="21" y2="3"></line>
                                                            </svg>
                                                        </a>
                                                    })}
                                                </div>
                                            </article>
                                        }
                                    }).collect_view()}
                                </div>
                            })}
                        </div>
                    }.into_any()
                }
            }}
        </section>
    }
}

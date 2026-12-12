use std::collections::HashSet;

use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::bridge::{copy_text, storage_set};
use crate::state::{ActiveTab, AppState, HistoryEntry, HISTORY_STORAGE_KEY};

fn clear_persisted_history() {
    let payload = serde_json::json!({
        HISTORY_STORAGE_KEY: Vec::<HistoryEntry>::new()
    });
    if let Ok(json_str) = serde_json::to_string(&payload) {
        spawn_local(async move {
            let _ = storage_set(&json_str).await;
        });
    }
}

#[component]
pub fn HistoryTab(state: AppState) -> impl IntoView {
    let search_query = RwSignal::new(String::new());
    let meta_open_ids = RwSignal::new(HashSet::<String>::new());
    let copied_id = RwSignal::new(Option::<String>::None);

    let filtered_entries = Memo::new(move |_| {
        let q = search_query.get().trim().to_lowercase();
        let all = state.history.get();
        if q.is_empty() {
            return all;
        }
        all.into_iter()
            .filter(|e| {
                e.title.to_lowercase().contains(&q)
                    || e.style.to_lowercase().contains(&q)
                    || e.prompt.to_lowercase().contains(&q)
                    || e.source_label.to_lowercase().contains(&q)
                    || e.tags.iter().any(|t| t.to_lowercase().contains(&q))
            })
            .collect()
    });

    view! {
        <section class="tab-panel tab-panel-enter desktop-split">
            <aside class="desktop-left-rail">
                // Summary & Search Card
                <section class="surface-card glass-card" aria-label="History summary">
                    <div class="card-header">
                        <div class="title-with-icon">
                            <svg class="accent-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"></path>
                                <path d="M3 3v5h5"></path>
                                <path d="M12 7v5l4 2"></path>
                            </svg>
                            <h2 class="card-title tabular-nums">
                                {move || format!("Prompt History ({})", state.history.get().len())}
                            </h2>
                        </div>

                        <button
                            type="button"
                            class="tactile btn-mini btn-mini-danger"
                            on:click=move |_| {
                                state.history.set(Vec::new());
                                clear_persisted_history();
                                state.notify("History cleared", false);
                            }
                        >"Clear"</button>
                    </div>

                    <label class="search-well">
                        <svg class="search-icon" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <circle cx="11" cy="11" r="8"></circle>
                            <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
                        </svg>
                        <input
                            type="search"
                            class="search-input"
                            placeholder="Search title, style, or tags..."
                            prop:value=move || search_query.get()
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                search_query.set(v);
                            }
                        />
                    </label>
                </section>
            </aside>

            // Feed or Empty State Stage
            <section class="desktop-right-stage" aria-label="Prompt history archive stage">
                {move || {
                    let entries = filtered_entries.get();
                    if state.history.get().is_empty() {
                        view! {
                            <section class="surface-card glass-card empty-card desktop-empty-stage">
                                <div class="empty-icon-circle">
                                    <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                        <path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"></path>
                                        <path d="M3 3v5h5"></path>
                                        <path d="M12 7v5l4 2"></path>
                                    </svg>
                                </div>
                                <h3 class="card-title">"No Saved Prompts Yet"</h3>
                                <p class="card-subcopy center">"History saves items automatically when you click Generate Prompts in Studio."</p>
                                <button
                                    type="button"
                                    class="tactile btn-glow-primary btn-sm-pill"
                                    on:click=move |_| state.active_tab.set(ActiveTab::Studio)
                                >"Open Studio"</button>
                            </section>
                        }.into_any()
                    } else if entries.is_empty() {
                        view! {
                            <section class="surface-card glass-card desktop-empty-stage">
                                <div class="empty-state">"No matching history entries."</div>
                            </section>
                        }.into_any()
                    } else {
                        view! {
                            <div class="card-header desktop-stage-header">
                                <h2 class="card-title tabular-nums">{format!("Archive ({})", entries.len())}</h2>
                                <span class="mono-xs muted">"Saved Sessions"</span>
                            </div>
                            <section class="history-feed" aria-label="Saved prompt history entries">
                                {entries.into_iter().map(|entry| {
                                    let eid_tab_p = entry.id.clone();
                                    let eid_tab_m = entry.id.clone();
                                    let eid_chk_p = entry.id.clone();
                                    let eid_chk_m = entry.id.clone();
                                    let eid_panel = entry.id.clone();
                                    let eid_copy_p = format!("{}-hp", entry.id);
                                    let eid_copy_n = format!("{}-hn", entry.id);
                                    let eid_copy_all = format!("{}-ha", entry.id);
                                    let eid_copy_p_chk = eid_copy_p.clone();
                                    let eid_copy_n_chk = eid_copy_n.clone();
                                    let eid_copy_all_chk = eid_copy_all.clone();

                                    let p_text = entry.prompt.clone();
                                    let n_text = entry.negative_prompt.clone();
                                    let all_meta_text = format!(
                                        "TITLE: {}\nSTYLE: {}\nMODE: {}\nKEYWORDS: {}",
                                        entry.title,
                                        entry.style,
                                        entry.mode,
                                        entry.tags.join(", ")
                                    );

                                    let res_label = if entry.width > 0 && entry.height > 0 {
                                        format!("{}x{}", entry.width, entry.height)
                                    } else {
                                        "LOCAL".to_string()
                                    };
                                    let aspect_style = if entry.width > 0 && entry.height > 0 {
                                        format!("aspect-ratio: {} / {};", entry.width, entry.height)
                                    } else {
                                        "aspect-ratio: 4 / 3;".to_string()
                                    };
                                    let style_short = entry.style.split_whitespace().next().unwrap_or("Editorial").to_string();
                                    let tags = entry.tags.clone();
                                    let tag_count = tags.len();

                                    view! {
                                        <article class="surface-card-glow glass-card history-entry">
                                            {(!entry.thumb_url.is_empty()).then(|| view! {
                                                <div class="history-preview" style=aspect_style>
                                                    <img src=entry.thumb_url.clone() alt=entry.title.clone() loading="lazy" />
                                                    <div class="history-preview-grad"></div>
                                                    <div class="history-pill-top">
                                                        <span class="dot-accent"></span>
                                                        <span class="mono-xs">{entry.source_label.clone()}</span>
                                                    </div>
                                                    <span class="history-pill-bl mono-xs tabular-nums">{res_label.clone()}</span>
                                                    <span class="history-pill-br mono-xs">{style_short.clone()}</span>
                                                </div>
                                            })}

                                            <div class="history-title-block">
                                                <div class="history-meta-line">
                                                    <span class="label-xs accent">{entry.source_label.clone()}</span>
                                                    <span class="mono-xs muted tabular-nums">{entry.timestamp.clone()}</span>
                                                </div>
                                                <h3 class="history-entry-title">{entry.title.clone()}</h3>
                                            </div>

                                            <div class="segmented-well compact" role="tablist" aria-label="Entry view">
                                                <button
                                                    type="button"
                                                    role="tab"
                                                    class=move || {
                                                        if !meta_open_ids.get().contains(&eid_chk_p) {
                                                            "tactile seg-pill orange-active"
                                                        } else {
                                                            "tactile seg-pill"
                                                        }
                                                    }
                                                    on:click=move |_| {
                                                        let id = eid_tab_p.clone();
                                                        meta_open_ids.update(|set| {
                                                            set.remove(&id);
                                                        });
                                                    }
                                                >"Prompt"</button>
                                                <button
                                                    type="button"
                                                    role="tab"
                                                    class=move || {
                                                        if meta_open_ids.get().contains(&eid_chk_m) {
                                                            "tactile seg-pill orange-active"
                                                        } else {
                                                            "tactile seg-pill"
                                                        }
                                                    }
                                                    on:click=move |_| {
                                                        let id = eid_tab_m.clone();
                                                        meta_open_ids.update(|set| {
                                                            set.insert(id);
                                                        });
                                                    }
                                                >"Metadata"</button>
                                            </div>

                                            {move || {
                                                let is_meta = meta_open_ids.get().contains(&eid_panel);
                                                if !is_meta {
                                                    let p_copy = p_text.clone();
                                                    let n_copy = n_text.clone();
                                                    let p_key = eid_copy_p.clone();
                                                    let n_key = eid_copy_n.clone();
                                                    let p_chk = eid_copy_p_chk.clone();
                                                    let n_chk = eid_copy_n_chk.clone();
                                                    view! {
                                                        <div class="history-panel-box">
                                                            <div class="prompt-block-clean">
                                                                <div class="prompt-block-head">
                                                                    <span class="prompt-tag">"GENERATED PROMPT"</span>
                                                                    <button
                                                                        type="button"
                                                                        class="tactile btn-copy"
                                                                        on:click=move |_| {
                                                                            let txt = p_copy.clone();
                                                                            let k = p_key.clone();
                                                                            spawn_local(async move {
                                                                                let _ = copy_text(&txt).await;
                                                                                copied_id.try_set(Some(k));
                                                                                state.notify("Prompt copied", false);
                                                                            });
                                                                        }
                                                                    >
                                                                        <span>{move || if copied_id.try_get().flatten().as_deref() == Some(p_chk.as_str()) { "Copied" } else { "Copy" }}</span>
                                                                    </button>
                                                                </div>
                                                                {
                                                                    let expanded = RwSignal::new(false);
                                                                    let p_val = p_text.clone();
                                                                    let needs_toggle = p_val.len() > 180;
                                                                    view! {
                                                                        <div class=move || if needs_toggle && !expanded.try_get().unwrap_or(false) { "prompt-collapse-wrap is-collapsed" } else { "prompt-collapse-wrap" }>
                                                                            <p class="prompt-text">{p_val}</p>
                                                                            {move || (needs_toggle && !expanded.try_get().unwrap_or(false)).then(|| view! {
                                                                                <div class="prompt-collapse-fade" aria-hidden="true"></div>
                                                                            })}
                                                                        </div>
                                                                        {needs_toggle.then(|| view! {
                                                                            <button
                                                                                type="button"
                                                                                class="tactile btn-show-toggle"
                                                                                on:click=move |_| { let _ = expanded.try_update(|v| *v = !*v); }
                                                                            >
                                                                                {move || if expanded.try_get().unwrap_or(false) { "Show less" } else { "Show more" }}
                                                                            </button>
                                                                        })}
                                                                    }
                                                                }
                                                            </div>

                                                            <div class="prompt-block-clean divider-top">
                                                                <div class="prompt-block-head">
                                                                    <span class="prompt-tag neg">"NEGATIVE PROMPT"</span>
                                                                    <button
                                                                        type="button"
                                                                        class="tactile btn-copy"
                                                                        on:click=move |_| {
                                                                            let txt = n_copy.clone();
                                                                            let k = n_key.clone();
                                                                            spawn_local(async move {
                                                                                let _ = copy_text(&txt).await;
                                                                                copied_id.try_set(Some(k));
                                                                                state.notify("Negative prompt copied", false);
                                                                            });
                                                                        }
                                                                    >
                                                                        <span>{move || if copied_id.try_get().flatten().as_deref() == Some(n_chk.as_str()) { "Copied" } else { "Copy" }}</span>
                                                                    </button>
                                                                </div>
                                                                {
                                                                    let expanded = RwSignal::new(false);
                                                                    let n_val = n_text.clone();
                                                                    let needs_toggle = n_val.len() > 140;
                                                                    view! {
                                                                        <div class=move || if needs_toggle && !expanded.try_get().unwrap_or(false) { "prompt-collapse-wrap is-collapsed" } else { "prompt-collapse-wrap" }>
                                                                            <p class="prompt-text neg">{n_val}</p>
                                                                            {move || (needs_toggle && !expanded.try_get().unwrap_or(false)).then(|| view! {
                                                                                <div class="prompt-collapse-fade" aria-hidden="true"></div>
                                                                            })}
                                                                        </div>
                                                                        {needs_toggle.then(|| view! {
                                                                            <button
                                                                                type="button"
                                                                                class="tactile btn-show-toggle"
                                                                                on:click=move |_| { let _ = expanded.try_update(|v| *v = !*v); }
                                                                            >
                                                                                {move || if expanded.try_get().unwrap_or(false) { "Show less" } else { "Show more" }}
                                                                            </button>
                                                                        })}
                                                                    }
                                                                }
                                                            </div>
                                                        </div>
                                                    }.into_any()
                                                } else {
                                                    let all_copy = all_meta_text.clone();
                                                    let all_key = eid_copy_all.clone();
                                                    let all_chk = eid_copy_all_chk.clone();
                                                    let t_list = tags.clone();
                                                    view! {
                                                        <div class="history-meta-stack">
                                                            <button
                                                                type="button"
                                                                class="tactile btn-glow-glass btn-sm-full"
                                                                on:click=move |_| {
                                                                    let txt = all_copy.clone();
                                                                    let k = all_key.clone();
                                                                    spawn_local(async move {
                                                                        let _ = copy_text(&txt).await;
                                                                        copied_id.try_set(Some(k));
                                                                        state.notify("All metadata copied", false);
                                                                    });
                                                                }
                                                            >
                                                                <span>{move || if copied_id.get().as_deref() == Some(all_chk.as_str()) { "Copied All Metadata" } else { "Copy All Metadata" }}</span>
                                                            </button>

                                                            <div class="tags-wrap">
                                                                <span class="field-label">{format!("TAGS ({})", tag_count)}</span>
                                                                <div class="tags-chips">
                                                                    {t_list.into_iter().map(|t| view! {
                                                                        <span class="tag-chip mono-xs">{t}</span>
                                                                    }).collect_view()}
                                                                </div>
                                                            </div>

                                                            <div class="history-panel-box">
                                                                <span class="field-label">"SCRAPED METADATA"</span>
                                                                <div class="meta-grid-2">
                                                                    <div class="meta-cell">
                                                                        <span class="field-label">"STYLE"</span>
                                                                        <span class="meta-val">{entry.style.clone()}</span>
                                                                    </div>
                                                                    <div class="meta-cell">
                                                                        <span class="field-label">"MODE"</span>
                                                                        <span class="meta-val">{entry.mode.clone()}</span>
                                                                    </div>
                                                                    <div class="meta-cell">
                                                                        <span class="field-label">"RESOLUTION"</span>
                                                                        <span class="meta-val mono-xs tabular-nums">{res_label.clone()}</span>
                                                                    </div>
                                                                    <div class="meta-cell">
                                                                        <span class="field-label">"SAVED"</span>
                                                                        <span class="meta-val mono-xs tabular-nums">{entry.timestamp.clone()}</span>
                                                                    </div>
                                                                </div>
                                                            </div>
                                                        </div>
                                                    }.into_any()
                                                }
                                            }}
                                        </article>
                                    }
                                }).collect_view()}
                            </section>
                        }.into_any()
                    }
                }}
            </section>
        </section>
    }
}

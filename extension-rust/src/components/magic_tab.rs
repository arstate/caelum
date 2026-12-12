use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::api::generate_magic_batch;
use crate::bridge::copy_text;
use crate::components::morph_dropdown::{DropdownOption, MorphDropdown};
use crate::state::AppState;

const MAGIC_STYLES: &[DropdownOption] = &[
    DropdownOption { value: "Photorealistic Editorial", label: "Photorealistic Editorial" },
    DropdownOption { value: "Cinematic Film Still", label: "Cinematic Film Still" },
    DropdownOption { value: "Minimalist Studio Product", label: "Minimalist Studio Product" },
    DropdownOption { value: "3D Isometric Illustration", label: "3D Isometric Illustration" },
    DropdownOption { value: "Commercial Stock Lifestyle", label: "Commercial Stock Lifestyle" },
    DropdownOption { value: "Cyberpunk Noir", label: "Cyberpunk Noir" },
];

#[component]
pub fn MagicTab(state: AppState) -> impl IntoView {
    let copied_id = RwSignal::new(Option::<String>::None);

    let on_generate_magic = move |_| {
        if state.is_busy.get_untracked() {
            return;
        }
        let idea = state.magic_idea.get_untracked().trim().to_string();
        if idea.is_empty() {
            state.notify("Enter a concept or keyword first", true);
            return;
        }

        state.is_busy.set(true);
        state.busy_source.set(Some("magic"));
        state.status_text.set("Generating...".to_string());
        state.status_error.set(false);

        spawn_local(async move {
            let provider = state.provider.get_untracked();
            let model = state.active_model();
            let keys = state.active_keys();
            let count = state.magic_count.get_untracked().clamp(1, 10);
            let style = state.magic_style.get_untracked();

            match generate_magic_batch(provider, &model, &keys, &idea, count, &style).await {
                Ok(items) => {
                    let n = items.len();
                    state.magic_results.set(items);
                    state.status_text.set(format!("{} ready", n));
                    state.notify(format!("Generated {} variation(s)", n), false);
                }
                Err(e) => {
                    state.status_text.set("Magic error".to_string());
                    state.status_error.set(true);
                    state.notify(e, true);
                }
            }
            state.is_busy.set(false);
            state.busy_source.set(None);
        });
    };

    view! {
        <section class="tab-panel tab-panel-enter desktop-split">
            <aside class="desktop-left-rail">
                <div class="surface-card glass-card">
                    <div class="card-header">
                        <h2 class="card-title">"Idea-to-Prompt Batch"</h2>
                        <span class="crimson-pill">"ENGLISH OUTPUT"</span>
                    </div>

                    <div class="field-group">
                        <label class="field-label">"CONCEPT / KEYWORD"</label>
                        <textarea
                            class="textarea"
                            rows="3"
                            placeholder="Describe a subject, mood, or paste a trend keyword..."
                            prop:value=move || state.magic_idea.get()
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                state.magic_idea.set(v);
                            }
                        ></textarea>
                    </div>

                    <div class="row-2">
                        <div class="field-group">
                            <label class="field-label">"VARIATIONS (1-10)"</label>
                            <input
                                type="number"
                                min="1"
                                max="10"
                                class="input input-mono tabular-nums"
                                prop:value=move || state.magic_count.get().to_string()
                                on:input=move |ev| {
                                    let v = event_target_value(&ev);
                                    if let Ok(n) = v.parse::<u8>() {
                                        state.magic_count.set(n.clamp(1, 10));
                                    }
                                }
                            />
                        </div>

                        <div class="field-group">
                            <span class="field-label">"STYLE PRESET"</span>
                            <MorphDropdown
                                options=MAGIC_STYLES
                                value=state.magic_style.into()
                                on_change=Callback::new(move |v| state.magic_style.set(v))
                                aria_label="Magic style preset"
                            />
                        </div>
                    </div>

                    <button
                        type="button"
                        class=move || if state.busy_source.get() == Some("magic") { "tactile shiny-btn btn-glow-primary btn-full is-loading" } else { "tactile shiny-btn btn-glow-primary btn-full" }
                        disabled=move || state.is_busy.get()
                        on:click=on_generate_magic
                    >
                        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"></path>
                            <path d="M20 3v4"></path>
                            <path d="M22 5h-4"></path>
                        </svg>
                        <span>{move || if state.busy_source.get() == Some("magic") { "Generating..." } else { "Generate Variations" }}</span>
                    </button>
                </div>
            </aside>

            <section class="desktop-right-stage" aria-label="Generated variations stage">
                {move || {
                    let results = state.magic_results.get();
                    if results.is_empty() {
                        view! {
                            <div class="surface-card glass-card desktop-empty-stage">
                                <div class="empty-state">"Generated variations will appear here."</div>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <section class="surface-card-glow glass-card" aria-label="Generated variations">
                                <div class="card-header desktop-stage-header">
                                    <h2 class="card-title tabular-nums">{format!("Variations ({})", results.len())}</h2>
                                    <span class="card-meta">"English"</span>
                                </div>
                                <div class="results-stack">
                                    {results.into_iter().map(|r| {
                                        let p_id = format!("{}-mp", r.id);
                                        let n_id = format!("{}-mn", r.id);
                                        let p_id_chk = p_id.clone();
                                        let n_id_chk = n_id.clone();
                                        let p_copy = r.prompt.clone();
                                        let n_copy = r.negative_prompt.clone();
                                        view! {
                                            <article class="result-card elevated">
                                                <header class="magic-card-head">
                                                    <span class="result-title">{r.title}</span>
                                                </header>

                                                <div class="prompt-block well">
                                                    <div class="prompt-block-head">
                                                        <span class="prompt-tag">"PROMPT"</span>
                                                        <button
                                                            type="button"
                                                            class="tactile btn-copy"
                                                            on:click=move |_| {
                                                                let txt = p_copy.clone();
                                                                let key = p_id.clone();
                                                                spawn_local(async move {
                                                                    let _ = copy_text(&txt).await;
                                                                    let _ = copied_id.try_set(Some(key));
                                                                    state.notify("Prompt copied", false);
                                                                });
                                                            }
                                                        >
                                                            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                                <rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect>
                                                                <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path>
                                                            </svg>
                                                            <span>{move || if copied_id.try_get().flatten().as_deref() == Some(p_id_chk.as_str()) { "Copied" } else { "Copy" }}</span>
                                                        </button>
                                                    </div>
                                                    {
                                                        let expanded = RwSignal::new(false);
                                                        let needs_toggle = r.prompt.len() > 180;
                                                        view! {
                                                            <div class=move || if needs_toggle && !expanded.try_get().unwrap_or(false) { "prompt-collapse-wrap is-collapsed" } else { "prompt-collapse-wrap" }>
                                                                <p class="prompt-text">{r.prompt}</p>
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

                                                <div class="prompt-block well">
                                                    <div class="prompt-block-head">
                                                        <span class="prompt-tag neg">"NEGATIVE PROMPT"</span>
                                                        <button
                                                            type="button"
                                                            class="tactile btn-copy"
                                                            on:click=move |_| {
                                                                let txt = n_copy.clone();
                                                                let key = n_id.clone();
                                                                spawn_local(async move {
                                                                    let _ = copy_text(&txt).await;
                                                                    let _ = copied_id.try_set(Some(key));
                                                                    state.notify("Negative prompt copied", false);
                                                                });
                                                            }
                                                        >
                                                            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                                <rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect>
                                                                <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path>
                                                            </svg>
                                                            <span>{move || if copied_id.try_get().flatten().as_deref() == Some(n_id_chk.as_str()) { "Copied" } else { "Copy" }}</span>
                                                        </button>
                                                    </div>
                                                    {
                                                        let expanded = RwSignal::new(false);
                                                        let needs_toggle = r.negative_prompt.len() > 140;
                                                        view! {
                                                            <div class=move || if needs_toggle && !expanded.try_get().unwrap_or(false) { "prompt-collapse-wrap is-collapsed" } else { "prompt-collapse-wrap" }>
                                                                <p class="prompt-text neg">{r.negative_prompt}</p>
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
                                            </article>
                                        }
                                    }).collect_view()}
                                </div>
                            </section>
                        }.into_any()
                    }
                }}
            </section>
        </section>
    }
}

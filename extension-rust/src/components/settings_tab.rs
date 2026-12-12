use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

use crate::bridge::{
    apply_native_update, check_native_updater, check_updates, copy_text, get_app_version,
    get_extension_id, get_platform_os, open_extensions_page, storage_set,
};
use crate::components::morph_dropdown::{DropdownOption, MorphDropdown};
use crate::state::{AppState, Provider};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateCheckResponse {
    success: bool,
    #[serde(default)]
    current_version: String,
    #[serde(default)]
    #[allow(dead_code)]
    os: String,
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    download_url: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    error: String,
}

fn os_display_label(os: &str) -> &'static str {
    match os {
        "mac" => "macOS",
        "win" => "Windows",
        "linux" => "Linux",
        "cros" => "ChromeOS",
        _ => "Desktop",
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct NativeUpdateResponse {
    success: bool,
    #[serde(default)]
    native_missing: bool,
    #[serde(default)]
    error: String,
}

#[derive(Clone, Debug)]
struct UpdateInfo {
    tag_name: String,
    notes: String,
    download_url: String,
    html_url: String,
    has_update: bool,
}

pub fn parse_semver(v: &str) -> (u64, u64, u64, bool) {
    let trimmed = v.trim().trim_start_matches(['v', 'V']);
    let no_build = trimmed.split('+').next().unwrap_or("");
    let mut dash_split = no_build.splitn(2, '-');
    let core = dash_split.next().unwrap_or("");
    let is_stable = dash_split.next().is_none();
    let mut parts = core.split('.');
    let major = parts.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    (major, minor, patch, is_stable)
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    parse_semver(latest) > parse_semver(current)
}

fn summarize_notes(body: &str) -> String {
    let cleaned: String = body
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(3)
        .collect::<Vec<_>>()
        .join(" • ");
    if cleaned.chars().count() > 160 {
        let mut s: String = cleaned.chars().take(157).collect();
        s.push_str("...");
        s
    } else {
        cleaned
    }
}

const PROVIDER_OPTIONS: &[DropdownOption] = &[
    DropdownOption { value: "openrouter", label: "OpenRouter (Free VL Default)" },
    DropdownOption { value: "gemini", label: "Google Gemini" },
    DropdownOption { value: "groq", label: "Groq Vision" },
];

fn mask_key(k: &str) -> String {
    let chars: Vec<char> = k.chars().collect();
    if chars.len() <= 12 {
        return "••••••••".to_string();
    }
    let head: String = chars.iter().take(4).collect();
    let tail: String = chars
        .iter()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("{}...{}", head, tail)
}

#[component]
pub fn SettingsTab(state: AppState) -> impl IntoView {
    let new_key_input = RwSignal::new(String::new());
    let app_version = RwSignal::new(get_app_version());
    let detected_os = RwSignal::new(String::from("..."));
    let checking_update = state.checking_update;
    let applying_update = state.applying_update;
    let update_info = RwSignal::new(Option::<UpdateInfo>::None);
    let update_error = state.update_error;
    let native_missing = state.native_missing;
    let ext_id = RwSignal::new(get_extension_id());

    spawn_local(async move {
        let os = get_platform_os().await;
        let _ = detected_os.try_set(os);
        let available = check_native_updater().await;
        let _ = native_missing.try_set(!available);
    });

    spawn_local(async move {
        let os = get_platform_os().await;
        let _ = detected_os.try_set(os);
    });

    let save_all = move || {
        let persisted = state.to_persisted();
        if let Ok(json) = serde_json::to_string(&persisted) {
            spawn_local(async move {
                let _ = storage_set(&json).await;
            });
        }
    };

    let current_model = move || match state.provider.get() {
        Provider::OpenRouter => state.openrouter_model.get(),
        Provider::Gemini => state.gemini_model.get(),
        Provider::Groq => state.groq_model.get(),
    };

    let current_keys = move || match state.provider.get() {
        Provider::OpenRouter => state.openrouter_keys.get(),
        Provider::Gemini => state.gemini_keys.get(),
        Provider::Groq => state.groq_keys.get(),
    };

    let on_add_key = move |_| {
        let k = new_key_input.get_untracked().trim().to_string();
        if k.is_empty() {
            return;
        }
        match state.provider.get_untracked() {
            Provider::OpenRouter => state.openrouter_keys.update(|list| {
                if !list.contains(&k) {
                    list.push(k);
                }
            }),
            Provider::Gemini => state.gemini_keys.update(|list| {
                if !list.contains(&k) {
                    list.push(k);
                }
            }),
            Provider::Groq => state.groq_keys.update(|list| {
                if !list.contains(&k) {
                    list.push(k);
                }
            }),
        }
        new_key_input.set(String::new());
        save_all();
        state.notify("API key saved", false);
    };

    view! {
        <section class="tab-panel tab-panel-enter desktop-settings-shell">
            // Card 1: AI Provider & Model
            <section class="surface-card glass-card" aria-label="AI Provider and Model">
                <div class="title-with-icon">
                    <svg class="accent-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <rect x="4" y="4" width="16" height="16" rx="2"></rect>
                        <rect x="9" y="9" width="6" height="6"></rect>
                        <line x1="9" y1="1" x2="9" y2="4"></line>
                        <line x1="15" y1="1" x2="15" y2="4"></line>
                        <line x1="9" y1="20" x2="9" y2="23"></line>
                        <line x1="15" y1="20" x2="15" y2="23"></line>
                        <line x1="20" y1="9" x2="23" y2="9"></line>
                        <line x1="20" y1="14" x2="23" y2="14"></line>
                        <line x1="1" y1="9" x2="4" y2="9"></line>
                        <line x1="1" y1="14" x2="4" y2="14"></line>
                    </svg>
                    <h2 class="card-title">"AI Provider & Model"</h2>
                </div>

                <div class="field-group">
                    <span class="field-label">"PROVIDER"</span>
                    <MorphDropdown
                        options=PROVIDER_OPTIONS
                        value=Signal::derive(move || state.provider.get().as_str().to_string())
                        on_change=Callback::new(move |val: String| {
                            state.provider.set(Provider::from_str(&val));
                            save_all();
                        })
                        aria_label="AI Provider"
                    />
                </div>

                <div class="field-group">
                    <label class="field-label">"MODEL ID"</label>
                    <input
                        type="text"
                        class="input input-mono"
                        prop:value=current_model
                        on:input=move |ev| {
                            let val = event_target_value(&ev);
                            match state.provider.get_untracked() {
                                Provider::OpenRouter => state.openrouter_model.set(val),
                                Provider::Gemini => state.gemini_model.set(val),
                                Provider::Groq => state.groq_model.set(val),
                            }
                            save_all();
                        }
                    />
                </div>
            </section>

            // Card 2: API Key Rotation
            <section class="surface-card glass-card" aria-label="API Key Rotation">
                <div class="card-header">
                    <div class="title-with-icon">
                        <svg class="crimson-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M2 18v3c0 .6.4 1 1 1h4v-3h3v-3h2l1.4-1.4a6.5 6.5 0 1 0-4-4Z"></path>
                            <circle cx="16.5" cy="7.5" r=".5" fill="currentColor"></circle>
                        </svg>
                        <h2 class="card-title">"API Key Rotation"</h2>
                    </div>
                    <span class="mono-xs muted tabular-nums">
                        {move || {
                            let n = current_keys().len();
                            if n == 1 { "1 Key".to_string() } else { format!("{} Keys", n) }
                        }}
                    </span>
                </div>

                <div class="key-input-row">
                    <input
                        type="password"
                        class="input input-mono"
                        placeholder="Paste API key (sk-or-...)"
                        prop:value=move || new_key_input.get()
                        on:input=move |ev| {
                            let v = event_target_value(&ev);
                            new_key_input.set(v);
                        }
                    />
                    <button type="button" class="tactile btn-glow-glass btn-add-key" on:click=on_add_key>"Add"</button>
                </div>

                <div class="key-list">
                    {move || {
                        let keys = current_keys();
                        if keys.is_empty() {
                            view! { <div class="empty-state">"No keys added for this provider."</div> }.into_any()
                        } else {
                            keys.into_iter().enumerate().map(|(idx, k)| {
                                view! {
                                    <div class="key-chip">
                                        <span class="mono-sm tabular-nums">{mask_key(&k)}</span>
                                        <button
                                            type="button"
                                            class="tactile btn-remove-key"
                                            on:click=move |_| {
                                                match state.provider.get_untracked() {
                                                    Provider::OpenRouter => state.openrouter_keys.update(|list| {
                                                        if idx < list.len() { list.remove(idx); }
                                                    }),
                                                    Provider::Gemini => state.gemini_keys.update(|list| {
                                                        if idx < list.len() { list.remove(idx); }
                                                    }),
                                                    Provider::Groq => state.groq_keys.update(|list| {
                                                        if idx < list.len() { list.remove(idx); }
                                                    }),
                                                }
                                                save_all();
                                            }
                                        >"Remove"</button>
                                    </div>
                                }
                            }).collect_view().into_any()
                        }
                    }}
                </div>
            </section>

            // Card 3: Scraper Filter
            <section class="surface-card glass-card" aria-label="Scraper Filter">
                <div class="title-with-icon">
                    <svg class="accent-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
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
                    <h2 class="card-title">"Scraper Filter"</h2>
                </div>

                <div class="field-group">
                    <label class="field-label">"MINIMUM IMAGE DIMENSION (PX)"</label>
                    <input
                        type="number"
                        min="32"
                        max="2048"
                        class="input input-mono tabular-nums"
                        prop:value=move || state.min_image_size.get().to_string()
                        on:change=move |ev| {
                            let v = event_target_value(&ev);
                            if let Ok(n) = v.parse::<u32>() {
                                state.min_image_size.set(n.clamp(32, 2048));
                                save_all();
                            }
                        }
                    />
                    <span class="card-subcopy">
                        {move || format!("Images smaller than {}px are ignored during tab scans.", state.min_image_size.get())}
                    </span>
                </div>

                <label class="meta-toggle-pill">
                    <span class="meta-toggle-left">
                        <svg class="accent-icon" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"></path>
                        </svg>
                        <span class="meta-toggle-title">"Animated Background"</span>
                    </span>
                    <span class="meta-toggle-right">
                        <span class="mono-xs">{move || if state.animated_bg.get() { "ON" } else { "OFF" }}</span>
                        <input
                            type="checkbox"
                            class="pill-check"
                            prop:checked=move || state.animated_bg.get()
                            on:change=move |ev| {
                                let checked = event_target_checked(&ev);
                                state.animated_bg.set(checked);
                                crate::bridge::set_velaris_bg_enabled(checked);
                                save_all();
                            }
                        />
                    </span>
                </label>
            </section>

            // Card 3.5: Google Flow Project URL
            <section class="surface-card glass-card" aria-label="Google Flow Project">
                <div class="card-header">
                    <div class="title-with-icon">
                        <svg class="accent-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"></path>
                            <path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"></path>
                        </svg>
                        <h2 class="card-title">"Google Flow Project"</h2>
                    </div>
                    <span class=move || {
                        if crate::state::is_valid_flow_project_url(&state.flow_project_url.get()) {
                            "mono-xs accent-text"
                        } else {
                            "mono-xs muted"
                        }
                    }>
                        {move || {
                            if crate::state::is_valid_flow_project_url(&state.flow_project_url.get()) {
                                "Linked"
                            } else {
                                "Unlinked"
                            }
                        }}
                    </span>
                </div>

                <div class="field-group">
                    <label class="field-label">"FLOW PROJECT URL"</label>
                    <input
                        type="url"
                        class="input input-mono"
                        placeholder="https://flow.google.com/project/..."
                        prop:value=move || state.flow_project_url.get()
                        on:input=move |ev| {
                            let val = event_target_value(&ev);
                            state.flow_project_url.set(val.clone());
                            if let Ok(json) = serde_json::to_string(&serde_json::json!({
                                crate::state::FLOW_PROJECT_URL_KEY: val
                            })) {
                                spawn_local(async move {
                                    let _ = crate::bridge::storage_set(&json).await;
                                });
                            }
                        }
                    />
                    <span class="card-subcopy">
                        "Used by the Flow tab to automate image generation in your signed-in Google Flow project tab."
                    </span>
                </div>
            </section>

            // Card 4: App Updates
            <section class="surface-card glass-card" aria-label="App Updates">
                <div class="card-header">
                    <div class="title-with-icon">
                        <svg class="accent-icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"></path>
                            <path d="M3 3v5h5"></path>
                            <path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16"></path>
                            <path d="M16 16h5v5"></path>
                        </svg>
                        <h2 class="card-title">"App Updates"</h2>
                    </div>
                    <span class="mono-xs muted tabular-nums">
                        {move || format!("v{} • {}", app_version.get(), os_display_label(&detected_os.get()))}
                    </span>
                </div>

                <div class="update-row">
                    <span class="card-subcopy">
                        {move || format!("Installed: v{} ({})", app_version.get(), os_display_label(&detected_os.get()))}
                    </span>
                    <button
                        type="button"
                        class="tactile btn-glow-glass btn-sm-pill"
                        disabled=move || checking_update.get() || applying_update.get()
                        on:click=move |_| {
                            checking_update.set(true);
                            update_error.set(None);
                            native_missing.set(false);
                            spawn_local(async move {
                                let available = check_native_updater().await;
                                let _ = native_missing.try_set(!available);
                                match check_updates().await {
                                    Ok(raw) => {
                                        match serde_json::from_str::<UpdateCheckResponse>(&raw) {
                                            Ok(res) if res.success => {
                                                let cur = if res.current_version.is_empty() {
                                                    app_version.try_get_untracked().unwrap_or_else(get_app_version)
                                                } else {
                                                    let _ = app_version.try_set(res.current_version.clone());
                                                    res.current_version
                                                };
                                                let newer = is_newer_version(&cur, &res.tag_name);
                                                let _ = update_info.try_set(Some(UpdateInfo {
                                                    tag_name: res.tag_name,
                                                    notes: summarize_notes(&res.body),
                                                    download_url: res.download_url,
                                                    html_url: res.html_url,
                                                    has_update: newer,
                                                }));
                                                if !newer {
                                                    state.notify("You are on the latest version", false);
                                                }
                                            }
                                            Ok(res) => {
                                                let msg = if res.error.is_empty() {
                                                    "Failed to check updates".to_string()
                                                } else {
                                                    res.error
                                                };
                                                update_error.set(Some(msg.clone()));
                                                state.notify(msg, true);
                                            }
                                            Err(e) => {
                                                let msg = format!("Invalid update response: {e}");
                                                update_error.set(Some(msg.clone()));
                                                state.notify(msg, true);
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        update_error.set(Some(e.clone()));
                                        state.notify(e, true);
                                    }
                                }
                                checking_update.try_set(false);
                            });
                        }
                    >
                        {move || if checking_update.get() { "Checking..." } else { "Check Updates" }}
                    </button>
                </div>

                {move || update_error.get().map(|err| view! {
                    <div class="update-notice err">{err}</div>
                })}

                {move || update_info.get().map(|info| {
                    if !info.has_update {
                        view! {
                            <div class="update-notice">
                                {format!("Up to date ({})", info.tag_name)}
                            </div>
                        }.into_any()
                    } else {
                        let dl_url = info.download_url.clone();
                        let dl_url_disabled = dl_url.clone();
                        let dl_href = if dl_url.is_empty() { info.html_url.clone() } else { dl_url.clone() };
                        view! {
                            <div class="update-panel">
                                <div class="update-panel-head">
                                    <span class="update-badge tabular-nums">{format!("{} available", info.tag_name)}</span>
                                </div>
                                {(!info.notes.is_empty()).then(|| view! {
                                    <p class="update-notes">{info.notes.clone()}</p>
                                })}
                                <div class="update-actions">
                                    <button
                                        type="button"
                                        class="tactile btn-glow-primary btn-full"
                                        disabled=move || applying_update.get() || dl_url_disabled.is_empty()
                                        on:click=move |_| {
                                            let url = dl_url.clone();
                                            applying_update.set(true);
                                            update_error.set(None);
                                            spawn_local(async move {
                                                match apply_native_update(&url).await {
                                                    Ok(raw) => {
                                                        match serde_json::from_str::<NativeUpdateResponse>(&raw) {
                                                            Ok(res) if res.success => {
                                                                state.notify("Update applied. Reloading...", false);
                                                            }
                                                            Ok(res) => {
                                                                if res.native_missing {
                                                                    native_missing.set(true);
                                                                    if let Some(win) = web_sys::window() {
                                                                        let _ = win.open_with_url_and_target(&url, "_blank");
                                                                    }
                                                                    let _ = open_extensions_page().await;
                                                                    state.notify("Opened update .zip & Extensions — run 1x setup below for silent 1-click updates", false);
                                                                } else {
                                                                    let msg = if res.error.is_empty() {
                                                                        "Native update failed".to_string()
                                                                    } else {
                                                                        res.error
                                                                    };
                                                                    update_error.set(Some(msg));
                                                                }
                                                            }
                                                            Err(e) => {
                                                                update_error.set(Some(format!("Invalid updater response: {e}")));
                                                            }
                                                        }
                                                    }
                                                    Err(e) => {
                                                        update_error.set(Some(e));
                                                    }
                                                }
                                                let _ = applying_update.try_set(false);
                                            });
                                        }
                                    >
                                        {move || if applying_update.get() { "Updating & Restarting..." } else { "Update & Restart Now" }}
                                    </button>
                                    <div class="update-fallback-row">
                                        <a
                                            class="tactile btn-mini update-link"
                                            href=dl_href
                                            target="_blank"
                                            rel="noopener noreferrer"
                                        >
                                            "Download .zip"
                                        </a>
                                        <button
                                            type="button"
                                            class="tactile btn-mini"
                                            on:click=move |_| {
                                                spawn_local(async move {
                                                    let _ = open_extensions_page().await;
                                                });
                                            }
                                        >
                                            "Open Extensions"
                                        </button>
                                    </div>
                                </div>
                                {move || native_missing.get().then(|| {
                                    let os = detected_os.get();
                                    let id = ext_id.get();
                                    let cmd = if os == "win" {
                                        if id.is_empty() {
                                            "powershell -ExecutionPolicy Bypass -File updater\\install-updater.ps1".to_string()
                                        } else {
                                            format!("powershell -ExecutionPolicy Bypass -File updater\\install-updater.ps1 -ExtensionId {id}")
                                        }
                                    } else if id.is_empty() {
                                        "bash updater/install-updater.sh".to_string()
                                    } else {
                                        format!("bash updater/install-updater.sh {id}")
                                    };
                                    let cmd_copy = cmd.clone();
                                    view! {
                                        <div class="update-hint">
                                            <div>
                                                {format!("Enable silent 1-click updates ({}) — run once in extension folder: ", os_display_label(&os))}
                                                <code>{cmd}</code>
                                            </div>
                                            <button
                                                type="button"
                                                class="tactile btn-mini"
                                                on:click=move |_| {
                                                    let c = cmd_copy.clone();
                                                    spawn_local(async move {
                                                        if copy_text(&c).await.is_ok() {
                                                            state.notify("Setup command copied", false);
                                                        }
                                                    });
                                                }
                                            >
                                                "Copy Setup Command"
                                            </button>
                                        </div>
                                    }
                                })}
                            </div>
                        }.into_any()
                    }
                })}
            </section>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_handles_v_prefix_and_prerelease() {
        assert!(is_newer_version("2.0.0", "v2.0.1"));
        assert!(is_newer_version("v2.0.0", "2.1.0-beta.1"));
        assert!(is_newer_version("2.0.0", "v3.0.0+build42"));
        assert!(!is_newer_version("2.0.0", "v2.0.0"));
        assert!(!is_newer_version("2.1.0", "v2.0.9"));
    }
}

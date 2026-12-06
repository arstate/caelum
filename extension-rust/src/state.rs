use leptos::prelude::*;
use serde::{Deserialize, Serialize};

pub const DEFAULT_OPENROUTER_MODEL: &str = "nvidia/nemotron-3.5-super-vl:free";
#[allow(dead_code)]
pub const DEFAULT_OPENROUTER_KEY: &str = "";
pub const DEFAULT_GEMINI_MODEL: &str = "gemini-2.0-flash";
pub const DEFAULT_GROQ_MODEL: &str = "llama-3.2-90b-vision-preview";
pub const HISTORY_STORAGE_KEY: &str = "caelum_prompt_history_v1";
pub const MAX_HISTORY_ENTRIES: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActiveTab {
    Studio,
    Magic,
    Trends,
    History,
    Settings,
}

impl ActiveTab {
    #[allow(dead_code)]
    pub fn index(self) -> usize {
        match self {
            ActiveTab::Studio => 0,
            ActiveTab::Magic => 1,
            ActiveTab::Trends => 2,
            ActiveTab::History => 3,
            ActiveTab::Settings => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceMode {
    Scrape,
    Upload,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Provider {
    OpenRouter,
    Gemini,
    Groq,
}

impl Provider {
    pub fn as_str(self) -> &'static str {
        match self {
            Provider::OpenRouter => "openrouter",
            Provider::Gemini => "gemini",
            Provider::Groq => "groq",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "gemini" => Provider::Gemini,
            "groq" => Provider::Groq,
            _ => Provider::OpenRouter,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Provider::OpenRouter => "OpenRouter",
            Provider::Gemini => "Gemini",
            Provider::Groq => "Groq",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GenMode {
    Image,
    Footage,
}

impl GenMode {
    #[allow(dead_code)]
    pub fn as_str(self) -> &'static str {
        match self {
            GenMode::Image => "image",
            GenMode::Footage => "footage",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            GenMode::Image => "Image",
            GenMode::Footage => "Video",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueItem {
    pub id: String,
    pub url: String,
    pub alt: String,
    pub width: u32,
    pub height: u32,
    pub selected: bool,
    pub is_upload: bool,
    pub base64_jpeg: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptResult {
    pub id: String,
    pub thumb_url: String,
    pub title: String,
    pub prompt: String,
    pub negative_prompt: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoryEntry {
    pub id: String,
    pub timestamp: String,
    pub thumb_url: String,
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub style: String,
    pub mode: String,
    pub prompt: String,
    pub negative_prompt: String,
    pub source_label: String,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnhanceOptions {
    pub variation: String,
    pub lighting: String,
    pub lens: String,
    pub custom_negative: String,
}

impl Default for EnhanceOptions {
    fn default() -> Self {
        Self {
            variation: "None".to_string(),
            lighting: "Auto".to_string(),
            lens: "Auto".to_string(),
            custom_negative: String::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrendItem {
    pub term: String,
    pub results: String,
    pub demand: String,
    pub growth: String,
    pub url: String,
    pub platform: String,
    pub asset_type: String,
    pub thumb_url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PersistedSettings {
    pub provider: String,
    pub openrouter_model: String,
    pub gemini_model: String,
    pub groq_model: String,
    pub openrouter_keys: Vec<String>,
    pub gemini_keys: Vec<String>,
    pub groq_keys: Vec<String>,
    pub min_image_size: u32,
    #[serde(default = "default_animated_bg")]
    pub animated_bg: bool,
}

fn default_animated_bg() -> bool {
    true
}

impl Default for PersistedSettings {
    fn default() -> Self {
        Self {
            provider: "openrouter".to_string(),
            openrouter_model: DEFAULT_OPENROUTER_MODEL.to_string(),
            gemini_model: DEFAULT_GEMINI_MODEL.to_string(),
            groq_model: DEFAULT_GROQ_MODEL.to_string(),
            openrouter_keys: Vec::new(),
            gemini_keys: Vec::new(),
            groq_keys: Vec::new(),
            min_image_size: 120,
            animated_bg: true,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct PersistedHistoryPayload {
    pub caelum_prompt_history_v1: Option<Vec<HistoryEntry>>,
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub active_tab: RwSignal<ActiveTab>,
    pub source_mode: RwSignal<SourceMode>,
    pub provider: RwSignal<Provider>,
    pub openrouter_model: RwSignal<String>,
    pub gemini_model: RwSignal<String>,
    pub groq_model: RwSignal<String>,
    pub openrouter_keys: RwSignal<Vec<String>>,
    pub gemini_keys: RwSignal<Vec<String>>,
    pub groq_keys: RwSignal<Vec<String>>,
    pub min_image_size: RwSignal<u32>,
    pub animated_bg: RwSignal<bool>,

    pub gen_mode: RwSignal<GenMode>,
    pub style_preset: RwSignal<String>,
    pub enhance: RwSignal<EnhanceOptions>,
    pub adobe_stock_meta: RwSignal<bool>,

    pub queue: RwSignal<Vec<QueueItem>>,
    pub results: RwSignal<Vec<PromptResult>>,
    pub history: RwSignal<Vec<HistoryEntry>>,
    pub studio_saved_banner: RwSignal<bool>,
    pub is_busy: RwSignal<bool>,
    pub busy_source: RwSignal<Option<&'static str>>,
    pub status_text: RwSignal<String>,
    pub status_error: RwSignal<bool>,

    pub magic_idea: RwSignal<String>,
    pub magic_count: RwSignal<u8>,
    pub magic_style: RwSignal<String>,
    pub magic_results: RwSignal<Vec<PromptResult>>,

    pub trends: RwSignal<Vec<TrendItem>>,
    pub trend_platform: RwSignal<String>,
    pub trend_region: RwSignal<String>,
    pub trend_asset_type: RwSignal<String>,
    pub trend_sort: RwSignal<String>,
    pub trend_limit: RwSignal<String>,
    pub trend_keyword: RwSignal<String>,
    pub trend_keep_open: RwSignal<bool>,
    pub checking_update: RwSignal<bool>,
    pub applying_update: RwSignal<bool>,
    pub update_error: RwSignal<Option<String>>,
    pub native_missing: RwSignal<bool>,
    pub toast: RwSignal<Option<(String, bool)>>,
    pub toast_seq: RwSignal<u64>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            active_tab: RwSignal::new(ActiveTab::Studio),
            source_mode: RwSignal::new(SourceMode::Scrape),
            provider: RwSignal::new(Provider::OpenRouter),
            openrouter_model: RwSignal::new(DEFAULT_OPENROUTER_MODEL.to_string()),
            gemini_model: RwSignal::new(DEFAULT_GEMINI_MODEL.to_string()),
            groq_model: RwSignal::new(DEFAULT_GROQ_MODEL.to_string()),
            openrouter_keys: RwSignal::new(Vec::new()),
            gemini_keys: RwSignal::new(Vec::new()),
            groq_keys: RwSignal::new(Vec::new()),
            min_image_size: RwSignal::new(120),
            animated_bg: RwSignal::new(true),

            gen_mode: RwSignal::new(GenMode::Image),
            style_preset: RwSignal::new("Auto".to_string()),
            enhance: RwSignal::new(EnhanceOptions::default()),
            adobe_stock_meta: RwSignal::new(true),

            queue: RwSignal::new(Vec::new()),
            results: RwSignal::new(Vec::new()),
            history: RwSignal::new(Vec::new()),
            studio_saved_banner: RwSignal::new(false),
            is_busy: RwSignal::new(false),
            busy_source: RwSignal::new(None),
            status_text: RwSignal::new("Ready".to_string()),
            status_error: RwSignal::new(false),

            magic_idea: RwSignal::new(String::new()),
            magic_count: RwSignal::new(4),
            magic_style: RwSignal::new("Photorealistic Editorial".to_string()),
            magic_results: RwSignal::new(Vec::new()),

            trends: RwSignal::new(Vec::new()),
            trend_platform: RwSignal::new("adobe_stock".to_string()),
            trend_region: RwSignal::new("global".to_string()),
            trend_asset_type: RwSignal::new("all".to_string()),
            trend_sort: RwSignal::new("downloads".to_string()),
            trend_limit: RwSignal::new("25".to_string()),
            trend_keyword: RwSignal::new(String::new()),
            trend_keep_open: RwSignal::new(false),
            checking_update: RwSignal::new(false),
            applying_update: RwSignal::new(false),
            update_error: RwSignal::new(None),
            native_missing: RwSignal::new(false),
            toast: RwSignal::new(None),
            toast_seq: RwSignal::new(0),
        }
    }

    pub fn active_keys(&self) -> Vec<String> {
        match self.provider.get_untracked() {
            Provider::OpenRouter => self.openrouter_keys.get_untracked(),
            Provider::Gemini => self.gemini_keys.get_untracked(),
            Provider::Groq => self.groq_keys.get_untracked(),
        }
    }

    pub fn active_model(&self) -> String {
        match self.provider.get_untracked() {
            Provider::OpenRouter => self.openrouter_model.get_untracked(),
            Provider::Gemini => self.gemini_model.get_untracked(),
            Provider::Groq => self.groq_model.get_untracked(),
        }
    }

    pub fn notify(&self, msg: impl Into<String>, is_err: bool) {
        let m = msg.into();
        let next_seq = self.toast_seq.get_untracked().wrapping_add(1);
        self.toast_seq.set(next_seq);
        self.toast.set(Some((m, is_err)));

        let toast_sig = self.toast;
        let seq_sig = self.toast_seq;
        let ms = if is_err { 4200 } else { 2400 };
        wasm_bindgen_futures::spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(ms).await;
            if seq_sig.try_get_untracked() == Some(next_seq) {
                let _ = toast_sig.try_set(None);
            }
        });
    }

    pub fn to_persisted(&self) -> PersistedSettings {
        PersistedSettings {
            provider: self.provider.get_untracked().as_str().to_string(),
            openrouter_model: self.openrouter_model.get_untracked(),
            gemini_model: self.gemini_model.get_untracked(),
            groq_model: self.groq_model.get_untracked(),
            openrouter_keys: self.openrouter_keys.get_untracked(),
            gemini_keys: self.gemini_keys.get_untracked(),
            groq_keys: self.groq_keys.get_untracked(),
            min_image_size: self.min_image_size.get_untracked(),
            animated_bg: self.animated_bg.get_untracked(),
        }
    }

    pub fn apply_persisted(&self, p: PersistedSettings) {
        self.provider.set(Provider::from_str(&p.provider));
        if !p.openrouter_model.is_empty() {
            self.openrouter_model.set(p.openrouter_model);
        }
        if !p.gemini_model.is_empty() {
            self.gemini_model.set(p.gemini_model);
        }
        if !p.groq_model.is_empty() {
            self.groq_model.set(p.groq_model);
        }
        self.openrouter_keys.set(
            p.openrouter_keys
                .into_iter()
                .filter(|k| !k.trim().is_empty())
                .collect(),
        );
        self.gemini_keys.set(
            p.gemini_keys
                .into_iter()
                .filter(|k| !k.trim().is_empty())
                .collect(),
        );
        self.groq_keys.set(
            p.groq_keys
                .into_iter()
                .filter(|k| !k.trim().is_empty())
                .collect(),
        );
        if p.min_image_size >= 32 {
            self.min_image_size.set(p.min_image_size);
        }
        self.animated_bg.set(p.animated_bg);
        crate::bridge::set_velaris_bg_enabled(p.animated_bg);
    }
}

pub fn compact_history_for_storage(entries: &[HistoryEntry]) -> Vec<HistoryEntry> {
    entries
        .iter()
        .take(MAX_HISTORY_ENTRIES)
        .cloned()
        .map(|mut e| {
            if e.thumb_url.starts_with("data:") && e.thumb_url.len() > 100_000 {
                e.thumb_url.clear();
            }
            e
        })
        .collect()
}

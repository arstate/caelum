use gloo_net::http::Request;
use gloo_timers::future::TimeoutFuture;
use serde::Deserialize;
use serde_json::json;

use crate::prompt_engine::{build_image_system_instruction, build_magic_prompt, split_prompt_and_negative};
use crate::state::{EnhanceOptions, GenMode, PromptResult, Provider};

#[derive(Deserialize)]
struct MagicItemJson {
    title: Option<String>,
    prompt: Option<String>,
    negative_prompt: Option<String>,
}

pub async fn generate_for_image(
    provider: Provider,
    model: &str,
    keys: &[String],
    base64_jpeg: &str,
    mode: GenMode,
    style: &str,
    enhance: &EnhanceOptions,
) -> Result<(String, String), String> {
    if keys.is_empty() {
        return Err(format!("No API key configured for {}", provider.label()));
    }
    let instruction = build_image_system_instruction(mode, style, enhance);
    let mut last_err = String::new();

    for key in keys {
        let trimmed_key = key.trim();
        if trimmed_key.is_empty() {
            continue;
        }
        let res = match provider {
            Provider::OpenRouter => {
                call_openrouter_vision(trimmed_key, model, &instruction, base64_jpeg).await
            }
            Provider::Gemini => {
                call_gemini_vision(trimmed_key, model, &instruction, base64_jpeg).await
            }
            Provider::Groq => {
                call_groq_vision(trimmed_key, model, &instruction, base64_jpeg).await
            }
        };

        match res {
            Ok(text) => return Ok(split_prompt_and_negative(&text, &enhance.custom_negative)),
            Err(e) => {
                last_err = e;
            }
        }
    }

    Err(if last_err.is_empty() {
        "All API keys failed".to_string()
    } else {
        last_err
    })
}

pub async fn generate_magic_batch(
    provider: Provider,
    model: &str,
    keys: &[String],
    idea: &str,
    count: u8,
    style: &str,
) -> Result<Vec<PromptResult>, String> {
    if keys.is_empty() {
        return Err(format!("No API key configured for {}", provider.label()));
    }
    let prompt_text = build_magic_prompt(idea, count, style);
    let mut last_err = String::new();

    for key in keys {
        let trimmed_key = key.trim();
        if trimmed_key.is_empty() {
            continue;
        }
        let res = match provider {
            Provider::OpenRouter => call_openrouter_text(trimmed_key, model, &prompt_text).await,
            Provider::Gemini => call_gemini_text(trimmed_key, model, &prompt_text).await,
            Provider::Groq => call_groq_text(trimmed_key, model, &prompt_text).await,
        };

        match res {
            Ok(raw) => return Ok(parse_magic_response(&raw, idea)),
            Err(e) => last_err = e,
        }
    }

    Err(if last_err.is_empty() {
        "All API keys failed".to_string()
    } else {
        last_err
    })
}

fn parse_magic_response(raw: &str, idea: &str) -> Vec<PromptResult> {
    let cleaned = raw
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();

    let json_slice = match (cleaned.find('['), cleaned.rfind(']')) {
        (Some(start), Some(end)) if start < end => &cleaned[start..=end],
        _ => cleaned,
    };

    if let Ok(items) = serde_json::from_str::<Vec<MagicItemJson>>(json_slice) {
        let mapped: Vec<PromptResult> = items
            .into_iter()
            .enumerate()
            .filter_map(|(idx, item)| {
                let p = item.prompt?.trim().to_string();
                if p.is_empty() {
                    return None;
                }
                let n = item
                    .negative_prompt
                    .unwrap_or_else(|| {
                        "blurry, low quality, watermark, text, deformed, bad anatomy".to_string()
                    })
                    .trim()
                    .to_string();
                Some(PromptResult {
                    id: format!("magic-{}", idx + 1),
                    thumb_url: String::new(),
                    title: item
                        .title
                        .filter(|t| !t.trim().is_empty())
                        .unwrap_or_else(|| format!("Variation {}", idx + 1)),
                    prompt: p,
                    negative_prompt: n,
                })
            })
            .collect();
        if !mapped.is_empty() {
            return mapped;
        }
    }

    // Fallback: treat entire output as a single Prompt + Negative Prompt
    let (p, n) = split_prompt_and_negative(raw, "");
    vec![PromptResult {
        id: "magic-fallback-1".to_string(),
        thumb_url: String::new(),
        title: format!("Concept: {}", idea.chars().take(36).collect::<String>()),
        prompt: p,
        negative_prompt: n,
    }]
}

// OpenRouter: intentionally omit `max_tokens` so it auto-fits the model's context/limit.
async fn call_openrouter_vision(
    api_key: &str,
    model: &str,
    instruction: &str,
    base64_jpeg: &str,
) -> Result<String, String> {
    let body = json!({
        "model": model,
        "messages": [{
            "role": "user",
            "content": [
                { "type": "text", "text": instruction },
                {
                    "type": "image_url",
                    "image_url": { "url": format!("data:image/jpeg;base64,{}", base64_jpeg) }
                }
            ]
        }]
    });
    send_openai_compat("https://openrouter.ai/api/v1/chat/completions", api_key, body, true).await
}

async fn call_openrouter_text(api_key: &str, model: &str, prompt: &str) -> Result<String, String> {
    let body = json!({
        "model": model,
        "messages": [{ "role": "user", "content": prompt }]
    });
    send_openai_compat("https://openrouter.ai/api/v1/chat/completions", api_key, body, true).await
}

async fn call_groq_vision(
    api_key: &str,
    model: &str,
    instruction: &str,
    base64_jpeg: &str,
) -> Result<String, String> {
    let body = json!({
        "model": model,
        "messages": [{
            "role": "user",
            "content": [
                { "type": "text", "text": instruction },
                {
                    "type": "image_url",
                    "image_url": { "url": format!("data:image/jpeg;base64,{}", base64_jpeg) }
                }
            ]
        }]
    });
    send_openai_compat("https://api.groq.com/openai/v1/chat/completions", api_key, body, false).await
}

async fn call_groq_text(api_key: &str, model: &str, prompt: &str) -> Result<String, String> {
    let body = json!({
        "model": model,
        "messages": [{ "role": "user", "content": prompt }]
    });
    send_openai_compat("https://api.groq.com/openai/v1/chat/completions", api_key, body, false).await
}

async fn send_openai_compat(
    endpoint: &str,
    api_key: &str,
    body: serde_json::Value,
    is_openrouter: bool,
) -> Result<String, String> {
    let delays_ms = [1500_u32, 3500];
    let mut last_err = String::new();

    for attempt in 0..=delays_ms.len() {
        let mut req = Request::post(endpoint)
            .header("Authorization", &format!("Bearer {}", api_key))
            .header("Content-Type", "application/json");
        if is_openrouter {
            req = req
                .header("HTTP-Referer", "https://chrome-extension.local")
                .header("X-Title", "Scraper Prompt Studio");
        }

        let resp = match req.json(&body) {
            Ok(built) => match built.send().await {
                Ok(r) => r,
                Err(e) => {
                    last_err = format!("Network error: {}", e);
                    if attempt < delays_ms.len() {
                        TimeoutFuture::new(delays_ms[attempt]).await;
                        continue;
                    }
                    return Err(last_err);
                }
            },
            Err(e) => return Err(e.to_string()),
        };

        let status = resp.status();
        let raw_text = resp
            .text()
            .await
            .unwrap_or_else(|_| String::new());

        let json_val: serde_json::Value = match serde_json::from_str(&raw_text) {
            Ok(v) => v,
            Err(_) => {
                if status == 429 || status == 503 {
                    last_err = format!("HTTP {}: Rate limited / busy", status);
                    if attempt < delays_ms.len() {
                        TimeoutFuture::new(delays_ms[attempt]).await;
                        continue;
                    }
                    return Err(last_err);
                }
                return Err(format!("HTTP {} non-JSON response", status));
            }
        };

        let err_code = json_val["error"]["code"].as_u64().unwrap_or(status as u64);
        if status < 200 || status >= 300 || !json_val["error"].is_null() {
            let msg = json_val["error"]["message"]
                .as_str()
                .unwrap_or("API request failed");
            last_err = format!("HTTP {}: {}", err_code, msg);
            if (err_code == 429 || err_code == 503 || status == 429 || status == 503) && attempt < delays_ms.len() {
                TimeoutFuture::new(delays_ms[attempt]).await;
                continue;
            }
            return Err(last_err);
        }

        if let Some(content) = json_val["choices"][0]["message"]["content"].as_str() {
            if !content.trim().is_empty() {
                return Ok(content.to_string());
            }
        }

        let finish_reason = json_val["choices"][0]["finish_reason"]
            .as_str()
            .unwrap_or("unknown");
        return Err(format!("Empty completion content (finish_reason: {})", finish_reason));
    }

    Err(last_err)
}

async fn call_gemini_vision(
    api_key: &str,
    model: &str,
    instruction: &str,
    base64_jpeg: &str,
) -> Result<String, String> {
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        model, api_key
    );
    let body = json!({
        "contents": [{
            "parts": [
                { "text": instruction },
                { "inline_data": { "mime_type": "image/jpeg", "data": base64_jpeg } }
            ]
        }]
    });
    send_gemini(&url, body).await
}

async fn call_gemini_text(api_key: &str, model: &str, prompt: &str) -> Result<String, String> {
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        model, api_key
    );
    let body = json!({
        "contents": [{ "parts": [{ "text": prompt }] }]
    });
    send_gemini(&url, body).await
}

async fn send_gemini(url: &str, body: serde_json::Value) -> Result<String, String> {
    let mut attempt = 0u32;
    let max_attempts = 3u32;
    let mut last_err = String::new();

    while attempt < max_attempts {
        if attempt > 0 {
            let delay_ms = 750 * (1u32 << (attempt - 1));
            gloo_timers::future::TimeoutFuture::new(delay_ms).await;
        }
        attempt += 1;

        let req = match Request::post(url)
            .header("Content-Type", "application/json")
            .json(&body)
        {
            Ok(r) => r,
            Err(e) => return Err(e.to_string()),
        };

        let resp = match req.send().await {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("Network error: {}", e);
                continue;
            }
        };

        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        let json_val: serde_json::Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(_) => {
                last_err = if text.is_empty() {
                    format!("HTTP {} (empty body)", status)
                } else {
                    format!("HTTP {}: {}", status, text.chars().take(160).collect::<String>())
                };
                if status == 429 || status >= 500 {
                    continue;
                }
                return Err(last_err);
            }
        };

        if status < 200 || status >= 300 {
            let msg = json_val["error"]["message"]
                .as_str()
                .unwrap_or("Gemini API failed");
            last_err = format!("HTTP {}: {}", status, msg);
            if status == 429 || status >= 500 {
                continue;
            }
            return Err(last_err);
        }

        if let Some(content) = json_val["candidates"][0]["content"]["parts"][0]["text"].as_str() {
            return Ok(content.to_string());
        }
        last_err = "Empty Gemini response".to_string();
    }

    Err(last_err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_magic_response_json_with_fences() {
        let raw = r#"```json
[
  {
    "title": "Neon Alley",
    "prompt": "Rain-slicked neon alley in Tokyo, 35mm lens",
    "negative_prompt": "blurry, watermark"
  },
  {
    "title": "",
    "prompt": "Cyberpunk rooftop overlooking skyline",
    "negative_prompt": null
  }
]
```"#;
        let res = parse_magic_response(raw, "cyberpunk city");
        assert_eq!(res.len(), 2);
        assert_eq!(res[0].id, "magic-1");
        assert_eq!(res[0].title, "Neon Alley");
        assert_eq!(res[0].prompt, "Rain-slicked neon alley in Tokyo, 35mm lens");
        assert_eq!(res[0].negative_prompt, "blurry, watermark");
        assert_eq!(res[1].id, "magic-2");
        assert_eq!(res[1].title, "Variation 2");
        assert!(res[1].negative_prompt.contains("blurry"));
    }

    #[test]
    fn test_parse_magic_response_reversed_brackets_no_panic() {
        let raw = "Here is ] some weird [ text without valid json";
        let res = parse_magic_response(raw, "mountain lake");
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].id, "magic-fallback-1");
    }

    #[test]
    fn test_parse_magic_response_fallback_non_json() {
        let raw = "Prompt: Sunlit botanical conservatory with glass dome.\nNegative Prompt: dark, blurry, text";
        let res = parse_magic_response(raw, "botanical greenhouse");
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].id, "magic-fallback-1");
        assert_eq!(res[0].title, "Concept: botanical greenhouse");
        assert_eq!(res[0].prompt, "Sunlit botanical conservatory with glass dome.");
        assert_eq!(res[0].negative_prompt, "dark, blurry, text");
    }
}

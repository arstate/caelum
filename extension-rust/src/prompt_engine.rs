use crate::state::{EnhanceOptions, GenMode};

pub fn build_image_system_instruction(
    mode: GenMode,
    style: &str,
    enhance: &EnhanceOptions,
) -> String {
    let mode_focus = match mode {
        GenMode::Image => {
            "Reverse-engineer the reference image with 8-layer forensic precision so the generated image closely matches the original visual:
1) Subject & Surface Micro-Detail: exact subject identity, geometry, pose, expression, skin/surface micro-texture, pores/grain, and subtle imperfections (zero plastic smoothing).
2) Composition & Framing: exact camera angle, focal distance, subject placement, foreground/midground/background layering, aspect framing, and negative space.
3) Materiality & Color Science: exact fabrics/materials, weave/finish, specular sheen, color palette, contrast curve, and film/color grading.
4) Lighting Physics: exact key light direction/azimuth, softness/hardness, fill ratio, rim separation, color temperature (Kelvin), contact shadows, and Ambient Occlusion.
5) Optical & Sensor Feel: inferred focal length, aperture depth-of-field roll-off, lens character, and crisp edge-to-edge clarity."
        }
        GenMode::Footage => {
            "Reverse-engineer the reference image into a 1:1 faithful AI video/footage prompt with forensic visual fidelity:
1) Exact Subject, Materiality & Styling: preserve subject identity, textures, wardrobe/surfaces, and exact color palette from the reference.
2) Camera & Motion Choreography: specify subtle, physically plausible camera movement (slow dolly, gentle pan, handheld micro-drift, or static locked-off shot) and natural subject/environment motion dynamics.
3) Lighting & Atmosphere: preserve exact light direction, Kelvin temperature, rim glow, volumetric depth, and contact shadows.
4) Optical Feel & Pacing: focal length, depth-of-field, shutter cadence, and mood."
        }
    };

    let style_line = if style.eq_ignore_ascii_case("Auto") || style.trim().is_empty() {
        "Style Fidelity: AUTO — strictly preserve and mirror the exact visual style, medium, lighting, color grading, texture, and artistic look of the reference image (do NOT force an unrelated style)."
            .to_string()
    } else {
        format!("Target Style: {style}.")
    };

    let mut mods = Vec::new();
    if enhance.variation != "None" && !enhance.variation.is_empty() {
        mods.push(format!("Variation direction: {}", enhance.variation));
    }
    if enhance.lighting != "Auto" && !enhance.lighting.is_empty() {
        mods.push(format!("Lighting: {}", enhance.lighting));
    }
    if enhance.lens != "Auto" && !enhance.lens.is_empty() {
        mods.push(format!("Camera/Lens: {}", enhance.lens));
    }
    let mods_text = if mods.is_empty() {
        String::new()
    } else {
        format!("\nApply these creative refinements: {}.", mods.join("; "))
    };

    let custom_neg = if enhance.custom_negative.trim().is_empty() {
        String::new()
    } else {
        format!(
            " Also incorporate these custom exclusions into Negative Prompt: {}.",
            enhance.custom_negative.trim()
        )
    };

    format!(
        "You are a Master Commercial Visual Forensic Prompt Engineer (8-Layer Specification). {mode_focus}
{style_line}{mods_text}

STRICT OUTPUT RULES:
1. Respond in ENGLISH ONLY.
2. Output EXACTLY two labeled sections and nothing else:
Prompt: <single dense cohesive paragraph capturing all 8 visual dimensions faithfully—subject, pose/anatomy, materials/textures, environment/grounding, lighting physics, camera/lens optics, colorimetry, and composition—so recreating it yields an almost identical image, no markdown bullets, no preamble>
Negative Prompt: <comma-separated exclusion guard: plastic skin, waxy smoothing, altered composition, wrong style medium, mutated anatomy, extra fingers, gibberish text, watermarks, oversaturated, blurry, low-res artifacts>{custom_neg}"
    )
}

pub fn build_magic_prompt(idea: &str, count: u8, style: &str) -> String {
    format!(
        "You are a Master Commercial Visual Forensic Prompt Engineer (8-Layer Specification). Generate {count} distinct, creative, production-ready English AI image prompts based on this concept: \"{idea}\".
Target Style: {style}.

STRICT OUTPUT RULES:
1. Respond in ENGLISH ONLY.
2. Return ONLY a valid JSON array of {count} objects with keys \"title\", \"prompt\", and \"negative_prompt\".
3. Each \"prompt\" must be a dense, 8-layer forensic English description (subject micro-detail, pose/biomechanics, textile/materiality, environment & contact shadows/AO, lighting direction & Kelvin, camera/lens & aperture, colorimetry, and composition).
4. Each \"negative_prompt\" must be a concise comma-separated exclusion list (plastic skin, waxy face, blurry, watermark, deformed anatomy, extra fingers, gibberish text, lowres, oversaturated).
5. Output raw JSON only, no markdown fences if possible."
    )
}

/// Parse `Prompt:` and `Negative Prompt:` from model text output (UTF-8 safe).
pub fn split_prompt_and_negative(raw: &str, custom_negative: &str) -> (String, String) {
    let trimmed = raw.trim();
    let needle = b"negative prompt:";
    let found = trimmed
        .as_bytes()
        .windows(needle.len())
        .position(|w| w.eq_ignore_ascii_case(needle));

    let (prompt_part, neg_part) = if let Some(idx) = found {
        let p = trimmed[..idx].trim();
        let n = trimmed[idx + needle.len()..].trim();
        (p, n)
    } else {
        (trimmed, "blurry, low quality, watermark, text, deformed, bad anatomy, artifacts")
    };

    let clean_prompt = prompt_part
        .strip_prefix("Prompt:")
        .or_else(|| prompt_part.strip_prefix("prompt:"))
        .unwrap_or(prompt_part)
        .trim()
        .to_string();

    let mut clean_neg = neg_part.trim().to_string();
    let extra = custom_negative.trim();
    if !extra.is_empty() && !clean_neg.to_lowercase().contains(&extra.to_lowercase()) {
        if clean_neg.is_empty() {
            clean_neg = extra.to_string();
        } else {
            clean_neg = format!("{clean_neg}, {extra}");
        }
    }

    (clean_prompt, clean_neg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_prompt_and_negative_basic() {
        let raw = "Prompt: A cinematic cyberpunk street at night.\nNegative Prompt: blurry, watermark, lowres";
        let (prompt, neg) = split_prompt_and_negative(raw, "");
        assert_eq!(prompt, "A cinematic cyberpunk street at night.");
        assert_eq!(neg, "blurry, watermark, lowres");
    }

    #[test]
    fn test_split_prompt_and_negative_custom_merge_and_dedup() {
        let raw = "prompt: Minimalist ceramic vase on oak table.\nnegative prompt: blurry, watermark";
        let (prompt, neg) = split_prompt_and_negative(raw, "oversaturated, blurry");
        assert_eq!(prompt, "Minimalist ceramic vase on oak table.");
        assert_eq!(neg, "blurry, watermark, oversaturated, blurry");

        // Exact substring already present -> no duplicate append
        let (_, neg_dedup) = split_prompt_and_negative(raw, "watermark");
        assert_eq!(neg_dedup, "blurry, watermark");
    }

    #[test]
    fn test_split_prompt_and_negative_fallback_when_missing_negative() {
        let raw = "A golden retriever running through sunlit grass";
        let (prompt, neg) = split_prompt_and_negative(raw, "text");
        assert_eq!(prompt, "A golden retriever running through sunlit grass");
        assert!(neg.contains("blurry"));
        assert!(neg.contains("watermark"));
    }

    #[test]
    fn test_english_only_instruction() {
        let enhance = EnhanceOptions {
            variation: "Subtle".to_string(),
            lighting: "Golden Hour".to_string(),
            lens: "35mm".to_string(),
            custom_negative: "cartoon, 3d render".to_string(),
        };
        let instr = build_image_system_instruction(GenMode::Image, "Editorial", &enhance);
        assert!(instr.contains("Respond in ENGLISH ONLY."));
        assert!(instr.contains("Target Style: Editorial."));
        assert!(instr.contains("cartoon, 3d render"));

        let magic = build_magic_prompt("floating city", 3, "Cyberpunk");
        assert!(magic.contains("Respond in ENGLISH ONLY."));
        assert!(magic.contains("floating city"));
    }

    #[test]
    fn test_split_prompt_and_negative_unicode_safe() {
        let raw = "Prompt: İstanbul café ﬁlm grain ß texture.\nNegative Prompt: blurry, watermark";
        let (prompt, neg) = split_prompt_and_negative(raw, "");
        assert_eq!(prompt, "İstanbul café ﬁlm grain ß texture.");
        assert_eq!(neg, "blurry, watermark");
    }
}

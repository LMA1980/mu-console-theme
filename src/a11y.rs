// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
//! Deterministic APCA perceptual contrast (`Lc`, SA98G), OpenDyslexic
//! typographic pacing tokens, focus-ring tokens, and mobile ergonomics
//! invariants shared across `HtmlCoreSkin` and `WireframeSkin`.

use crate::tokens::{chrome, wireframe};

/// Minimum APCA `|Lc|` for primary body, table, and interactive control text.
pub const APCA_MIN_BODY_TEXT_LC: f64 = 60.0;
/// Minimum APCA `|Lc|` for muted metadata, spot labels, and badge text.
pub const APCA_MIN_SPOT_TEXT_LC: f64 = 45.0;
/// Minimum APCA `|Lc|` for non-text UI indicators, focus rings, and disabled labels.
pub const APCA_MIN_NON_TEXT_LC: f64 = 20.0;
/// Minimum interactive touch-target edge on mobile breakpoints (CSS px).
pub const MIN_MOBILE_TOUCH_TARGET_PX: f64 = 44.0;
/// Minimum form-input font size on mobile breakpoints to prevent iOS Safari zoom (CSS px).
pub const MIN_MOBILE_INPUT_FONT_PX: f64 = 16.0;
/// Standard keyboard focus-ring outline width (CSS px).
pub const FOCUS_RING_WIDTH_PX: f64 = 2.0;
/// Standard keyboard focus-ring outline offset (CSS px).
pub const FOCUS_RING_OFFSET_PX: f64 = 2.0;

/// Typographic pacing tokens for readable console typography.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypographyPacingTokens {
    pub id: &'static str,
    pub letter_spacing_em: f64,
    pub word_spacing_em: f64,
    pub line_height: f64,
    pub max_measure_ch: u32,
}

/// Default Hurmit Nerd Font Mono pacing tokens.
pub const HURMIT_PACING: TypographyPacingTokens = TypographyPacingTokens {
    id: "default",
    letter_spacing_em: 0.0,
    word_spacing_em: 0.0,
    line_height: 1.4,
    max_measure_ch: 96,
};

/// Expanded dyslexia-friendly pacing tokens paired with `OpenDyslexicM Nerd Font Mono`.
pub const OPEN_DYSLEXIC_PACING: TypographyPacingTokens = TypographyPacingTokens {
    id: "wide",
    letter_spacing_em: 0.035,
    word_spacing_em: 0.09,
    line_height: 1.55,
    max_measure_ch: 68,
};

/// Keyboard focus-ring tokens shared across `HtmlCoreSkin` and `WireframeSkin`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FocusRingTokens {
    pub color: &'static str,
    pub width_px: f64,
    pub offset_px: f64,
}

/// Primary high-contrast focus ring rendered on keyboard navigation (`:focus-visible`).
pub const CONSOLE_FOCUS_RING: FocusRingTokens = FocusRingTokens {
    color: chrome::NEON_CYAN,
    width_px: FOCUS_RING_WIDTH_PX,
    offset_px: FOCUS_RING_OFFSET_PX,
};

/// Skin coverage scope for a contrast token audit entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinScope {
    Both,
    Html,
    Wireframe,
}

/// Classification of a foreground/background token pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContrastRole {
    BodyText,
    SpotText,
    NonTextOrDisabled,
}

impl ContrastRole {
    /// Minimum required APCA `|Lc|` magnitude for this role.
    #[must_use]
    pub const fn min_abs_lc(self) -> f64 {
        match self {
            Self::BodyText => APCA_MIN_BODY_TEXT_LC,
            Self::SpotText => APCA_MIN_SPOT_TEXT_LC,
            Self::NonTextOrDisabled => APCA_MIN_NON_TEXT_LC,
        }
    }
}

/// Named foreground/background token pair evaluated by [`audit_palette`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContrastPair {
    pub name: &'static str,
    pub fg: &'static str,
    pub bg: &'static str,
    pub role: ContrastRole,
    pub skin: SkinScope,
}

/// Deterministic audit result for one [`ContrastPair`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContrastFinding {
    pub pair: ContrastPair,
    pub lc: f64,
    pub required_abs_lc: f64,
    pub pass: bool,
}

/// Parse `#rrggbb` hex colour string into `(r, g, b)`.
#[must_use]
pub fn parse_hex_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let bytes = hex.as_bytes();
    if bytes.len() != 7 || bytes[0] != b'#' {
        return None;
    }
    let r = u8::from_str_radix(&hex[1..3], 16).ok()?;
    let g = u8::from_str_radix(&hex[3..5], 16).ok()?;
    let b = u8::from_str_radix(&hex[5..7], 16).ok()?;
    Some((r, g, b))
}

/// Compute APCA SA98G relative screen luminance `Y` for an 8-bit sRGB triple.
#[must_use]
pub fn apca_luminance_y(r: u8, g: u8, b: u8) -> f64 {
    let r_lin = (f64::from(r) / 255.0).powf(2.4);
    let g_lin = (f64::from(g) / 255.0).powf(2.4);
    let b_lin = (f64::from(b) / 255.0).powf(2.4);
    let mut y = 0.212_672_9 * r_lin + 0.715_152_2 * g_lin + 0.072_175_0 * b_lin;
    if y < 0.022 {
        y += (0.022 - y).powf(1.414);
    }
    y
}

/// Compute signed APCA SA98G perceptual lightness contrast `Lc` (`txt` on `bg`).
///
/// Negative values denote light text on dark backgrounds (dark-mode console).
#[must_use]
pub fn apca_lc(fg_hex: &str, bg_hex: &str) -> Option<f64> {
    let (fr, fg, fb) = parse_hex_rgb(fg_hex)?;
    let (br, bg, bb) = parse_hex_rgb(bg_hex)?;
    let y_txt = apca_luminance_y(fr, fg, fb);
    let y_bg = apca_luminance_y(br, bg, bb);

    if (y_bg - y_txt).abs() < 0.000_5 {
        return Some(0.0);
    }

    let raw = if y_bg > y_txt {
        (y_bg.powf(0.56) - y_txt.powf(0.57)) * 1.14
    } else {
        (y_bg.powf(0.65) - y_txt.powf(0.62)) * 1.14
    };

    if raw.abs() < 0.1 {
        Some(0.0)
    } else if raw > 0.0 {
        Some((raw - 0.027) * 100.0)
    } else {
        Some((raw + 0.027) * 100.0)
    }
}

/// Absolute APCA `|Lc|` contrast magnitude (`>= 0.0`).
#[must_use]
pub fn apca_abs_lc(fg_hex: &str, bg_hex: &str) -> Option<f64> {
    apca_lc(fg_hex, bg_hex).map(f64::abs)
}

/// Canonical foreground/background token pairs across `HtmlCoreSkin` and `WireframeSkin`.
#[must_use]
pub fn palette_audit_pairs() -> Vec<ContrastPair> {
    vec![
        // Primary body & control text across all dark surfaces.
        ContrastPair {
            name: "text_primary/bg_canvas",
            fg: wireframe::TEXT_PRIMARY,
            bg: wireframe::BG_CANVAS,
            role: ContrastRole::BodyText,
            skin: SkinScope::Both,
        },
        ContrastPair {
            name: "text_primary/bg_panel",
            fg: wireframe::TEXT_PRIMARY,
            bg: wireframe::BG_PANEL,
            role: ContrastRole::BodyText,
            skin: SkinScope::Both,
        },
        ContrastPair {
            name: "text_primary/bg_screen",
            fg: wireframe::TEXT_PRIMARY,
            bg: wireframe::BG_SCREEN,
            role: ContrastRole::BodyText,
            skin: SkinScope::Both,
        },
        ContrastPair {
            name: "text_primary/bg_control",
            fg: wireframe::TEXT_PRIMARY,
            bg: wireframe::BG_CONTROL,
            role: ContrastRole::BodyText,
            skin: SkinScope::Both,
        },
        // Muted metadata text.
        ContrastPair {
            name: "text_muted/bg_canvas",
            fg: wireframe::TEXT_MUTED,
            bg: wireframe::BG_CANVAS,
            role: ContrastRole::SpotText,
            skin: SkinScope::Both,
        },
        ContrastPair {
            name: "text_muted/bg_panel",
            fg: wireframe::TEXT_MUTED,
            bg: wireframe::BG_PANEL,
            role: ContrastRole::SpotText,
            skin: SkinScope::Both,
        },
        ContrastPair {
            name: "text_muted/bg_screen",
            fg: wireframe::TEXT_MUTED,
            bg: wireframe::BG_SCREEN,
            role: ContrastRole::SpotText,
            skin: SkinScope::Both,
        },
        // Disabled labels (non-interactive contrast tier).
        ContrastPair {
            name: "text_disabled/bg_disabled",
            fg: wireframe::TEXT_DISABLED,
            bg: wireframe::BG_DISABLED,
            role: ContrastRole::NonTextOrDisabled,
            skin: SkinScope::Both,
        },
        // Status semantics across panel/screen surfaces.
        ContrastPair {
            name: "status_pass/bg_panel",
            fg: wireframe::PASS,
            bg: wireframe::BG_PANEL,
            role: ContrastRole::BodyText,
            skin: SkinScope::Both,
        },
        ContrastPair {
            name: "status_warn/bg_panel",
            fg: wireframe::WARN,
            bg: wireframe::BG_PANEL,
            role: ContrastRole::BodyText,
            skin: SkinScope::Both,
        },
        ContrastPair {
            name: "status_fail/bg_screen",
            fg: wireframe::FAIL,
            bg: wireframe::BG_SCREEN,
            role: ContrastRole::SpotText,
            skin: SkinScope::Both,
        },
        ContrastPair {
            name: "status_info/bg_panel",
            fg: wireframe::INFO,
            bg: wireframe::BG_PANEL,
            role: ContrastRole::SpotText,
            skin: SkinScope::Both,
        },
        // Accents & keyboard focus ring.
        ContrastPair {
            name: "neon_cyan_focus/bg_canvas",
            fg: chrome::NEON_CYAN,
            bg: wireframe::BG_CANVAS,
            role: ContrastRole::BodyText,
            skin: SkinScope::Both,
        },
        ContrastPair {
            name: "neon_cyan_focus/bg_panel",
            fg: chrome::NEON_CYAN,
            bg: wireframe::BG_PANEL,
            role: ContrastRole::BodyText,
            skin: SkinScope::Both,
        },
        ContrastPair {
            name: "neon_cyan_focus/bg_control",
            fg: chrome::NEON_CYAN,
            bg: wireframe::BG_CONTROL,
            role: ContrastRole::BodyText,
            skin: SkinScope::Both,
        },
        ContrastPair {
            name: "green_glow/bg_screen",
            fg: chrome::GREEN_GLOW,
            bg: wireframe::BG_SCREEN,
            role: ContrastRole::BodyText,
            skin: SkinScope::Wireframe,
        },
    ]
}

/// Evaluate every canonical token pair against its APCA `|Lc|` threshold.
#[must_use]
pub fn audit_palette() -> Vec<ContrastFinding> {
    palette_audit_pairs()
        .into_iter()
        .map(|pair| {
            let lc = apca_lc(pair.fg, pair.bg).unwrap_or(0.0);
            let required_abs_lc = pair.role.min_abs_lc();
            ContrastFinding {
                pair,
                lc,
                required_abs_lc,
                pass: lc.abs() >= required_abs_lc,
            }
        })
        .collect()
}

/// Verify focus ring tokens satisfy visibility and APCA non-text contrast against key surfaces.
#[must_use]
pub fn verify_focus_ring(ring: FocusRingTokens) -> bool {
    if ring.width_px < 2.0 || ring.offset_px < 1.0 {
        return false;
    }
    [
        wireframe::BG_CANVAS,
        wireframe::BG_PANEL,
        wireframe::BG_CONTROL,
    ]
    .into_iter()
    .all(|bg| apca_abs_lc(ring.color, bg).unwrap_or(0.0) >= APCA_MIN_NON_TEXT_LC)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apca_reference_polarity_and_symmetry() {
        let dark_on_light = apca_lc("#000000", "#ffffff").expect("valid hex");
        let light_on_dark = apca_lc("#ffffff", "#000000").expect("valid hex");
        assert!(dark_on_light > 100.0, "dark on light={dark_on_light}");
        assert!(light_on_dark < -100.0, "light on dark={light_on_dark}");
        assert_eq!(apca_lc("#141922", "#141922"), Some(0.0));
        assert_eq!(apca_lc("invalid", "#000000"), None);
    }

    #[test]
    fn all_console_palette_pairs_pass_apca() {
        let findings = audit_palette();
        assert!(!findings.is_empty());
        let failures: Vec<String> = findings
            .iter()
            .filter(|f| !f.pass)
            .map(|f| {
                format!(
                    "{} ({} on {}): Lc={:.2}, need |Lc|>={:.1}",
                    f.pair.name, f.pair.fg, f.pair.bg, f.lc, f.required_abs_lc
                )
            })
            .collect();
        assert!(
            failures.is_empty(),
            "APCA failures:\n{}",
            failures.join("\n")
        );
    }

    #[test]
    fn focus_ring_and_pacing_tokens_satisfy_ergonomics() {
        assert!(verify_focus_ring(CONSOLE_FOCUS_RING));
        let od = std::hint::black_box(OPEN_DYSLEXIC_PACING);
        let hm = std::hint::black_box(HURMIT_PACING);
        assert!(od.letter_spacing_em > hm.letter_spacing_em);
        assert!(od.word_spacing_em > hm.word_spacing_em);
        assert!(od.line_height > hm.line_height);
        assert!(od.max_measure_ch <= 75);
        assert!((std::hint::black_box(MIN_MOBILE_TOUCH_TARGET_PX) - 44.0).abs() < f64::EPSILON);
        assert!((std::hint::black_box(MIN_MOBILE_INPUT_FONT_PX) - 16.0).abs() < f64::EPSILON);
    }
}

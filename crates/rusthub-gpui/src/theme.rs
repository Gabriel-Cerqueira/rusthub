//! Paleta semântica Slate + Indigo, tipografia e alternância claro/escuro.

use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode};
use gpui_kit::{App, Hsla, Window, px, rgb};

/// Par de cores acessível para badges e tags (fundo suave, texto forte e borda).
#[derive(Debug, Clone, Copy)]
pub struct BadgeColors {
    pub bg: Hsla,
    pub fg: Hsla,
    pub border: Hsla,
}

/// Tokens semânticos do RustHub calibrados para alto contraste nos modos claro e escuro.
#[derive(Debug, Clone, Copy)]
pub struct RustHubPalette {
    pub canvas: Hsla,
    pub surface: Hsla,
    pub surface_subtle: Hsla,
    pub surface_hover: Hsla,
    pub sidebar_bg: Hsla,
    pub sidebar_active_bg: Hsla,
    pub border: Hsla,
    pub border_subtle: Hsla,
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,
    pub brand: Hsla,
    pub success_text: Hsla,
    pub warning_text: Hsla,
    pub danger_text: Hsla,
    pub info_text: Hsla,
    pub badge_brand: BadgeColors,
    pub badge_success: BadgeColors,
    pub badge_warning: BadgeColors,
    pub badge_danger: BadgeColors,
    pub badge_info: BadgeColors,
    pub badge_neutral: BadgeColors,
}

fn hex(value: u32) -> Hsla {
    Hsla::from(rgb(value))
}

/// Retorna a paleta semântica correspondente ao modo claro.
pub fn light_palette() -> RustHubPalette {
    RustHubPalette {
        canvas: hex(0xf8fafc),            // Slate-50
        surface: hex(0xffffff),           // White
        surface_subtle: hex(0xf1f5f9),    // Slate-100
        surface_hover: hex(0xe2e8f0),     // Slate-200
        sidebar_bg: hex(0xf1f5f9),        // Slate-100
        sidebar_active_bg: hex(0xe0e7ff), // Indigo-100
        border: hex(0xcbd5e1),            // Slate-300
        border_subtle: hex(0xe2e8f0),     // Slate-200
        text_primary: hex(0x0f172a),      // Slate-900 (evita preto puro)
        text_secondary: hex(0x334155),    // Slate-700
        text_muted: hex(0x475569),        // Slate-600
        brand: hex(0x4338ca),             // Indigo-700
        success_text: hex(0x047857),      // Emerald-700
        warning_text: hex(0xb45309),      // Amber-700
        danger_text: hex(0xbe123c),       // Rose-700
        info_text: hex(0x1d4ed8),         // Blue-700
        badge_brand: BadgeColors {
            bg: hex(0xeef2ff),
            fg: hex(0x3730a3),
            border: hex(0xc7d2fe),
        },
        badge_success: BadgeColors {
            bg: hex(0xecfdf5),
            fg: hex(0x065f46),
            border: hex(0xa7f3d0),
        },
        badge_warning: BadgeColors {
            bg: hex(0xfffbeb),
            fg: hex(0x92400e),
            border: hex(0xfde68a),
        },
        badge_danger: BadgeColors {
            bg: hex(0xfff1f2),
            fg: hex(0x9f1239),
            border: hex(0xfecdd3),
        },
        badge_info: BadgeColors {
            bg: hex(0xeff6ff),
            fg: hex(0x1e40af),
            border: hex(0xbfdbfe),
        },
        badge_neutral: BadgeColors {
            bg: hex(0xf1f5f9),
            fg: hex(0x334155),
            border: hex(0xcbd5e1),
        },
    }
}

/// Retorna a paleta semântica correspondente ao modo escuro (elevação por luminância).
pub fn dark_palette() -> RustHubPalette {
    RustHubPalette {
        canvas: hex(0x0f172a),            // Slate-900
        surface: hex(0x1e293b),           // Slate-800
        surface_subtle: hex(0x162033),    // Intermediário Slate-900/800
        surface_hover: hex(0x283548),     // Elevação sutil no hover
        sidebar_bg: hex(0x0b1120),        // Slate-950
        sidebar_active_bg: hex(0x312e81), // Indigo-900
        border: hex(0x334155),            // Slate-700
        border_subtle: hex(0x1e293b),     // Slate-800
        text_primary: hex(0xf8fafc),      // Slate-50
        text_secondary: hex(0xcbd5e1),    // Slate-300
        text_muted: hex(0x94a3b8),        // Slate-400
        brand: hex(0x818cf8),             // Indigo-400
        success_text: hex(0x34d399),      // Emerald-400
        warning_text: hex(0xfbbf24),      // Amber-400
        danger_text: hex(0xfb7185),       // Rose-400
        info_text: hex(0x60a5fa),         // Blue-400
        badge_brand: BadgeColors {
            bg: hex(0x312e81).opacity(0.65),
            fg: hex(0xc7d2fe),
            border: hex(0x4338ca),
        },
        badge_success: BadgeColors {
            bg: hex(0x064e3b).opacity(0.65),
            fg: hex(0x6ee7b7),
            border: hex(0x047857),
        },
        badge_warning: BadgeColors {
            bg: hex(0x78350f).opacity(0.65),
            fg: hex(0xfcd34d),
            border: hex(0xb45309),
        },
        badge_danger: BadgeColors {
            bg: hex(0x881337).opacity(0.65),
            fg: hex(0xfda4af),
            border: hex(0xbe123c),
        },
        badge_info: BadgeColors {
            bg: hex(0x1e3a8a).opacity(0.65),
            fg: hex(0x93c5fd),
            border: hex(0x1d4ed8),
        },
        badge_neutral: BadgeColors {
            bg: hex(0x334155).opacity(0.65),
            fg: hex(0xe2e8f0),
            border: hex(0x475569),
        },
    }
}

/// Retorna a paleta semântica correspondente ao tema atualmente ativo.
pub fn palette(cx: &App) -> RustHubPalette {
    if cx.theme().is_dark() {
        dark_palette()
    } else {
        light_palette()
    }
}

/// Aplica um modo de tema sincronizando os tokens do `gpui-component` e a tipografia.
pub fn apply_mode(mode: ThemeMode, window: Option<&mut Window>, cx: &mut App) {
    Theme::change(mode, window, cx);
    let is_dark = mode.is_dark();

    Theme::update(cx, |theme| {
        #[cfg(windows)]
        {
            theme.font_family = "Segoe UI".into();
        }
        theme.font_size = px(14.);
        theme.mono_font_size = px(13.);
        theme.radius = px(6.);
        theme.radius_lg = px(10.);

        let c = &mut theme.colors;
        if is_dark {
            c.background = hex(0x0f172a);
            c.foreground = hex(0xf8fafc);
            c.muted = hex(0x1e293b);
            c.muted_foreground = hex(0x94a3b8);
            c.accent = hex(0x283548);
            c.accent_foreground = hex(0xf8fafc);
            c.primary = hex(0x6366f1);
            c.primary_hover = hex(0x4f46e5);
            c.primary_active = hex(0x4338ca);
            c.primary_foreground = hex(0xffffff);
            c.secondary = hex(0x1e293b);
            c.secondary_foreground = hex(0xf8fafc);
            c.border = hex(0x334155);
            c.input = hex(0x334155);
            c.sidebar = hex(0x0b1120);
            c.sidebar_border = hex(0x1e293b);
            c.sidebar_foreground = hex(0xf8fafc);
            c.table = hex(0x1e293b);
            c.table_head = hex(0x162033);
            c.table_head_foreground = hex(0xcbd5e1);
            c.table_even = hex(0x162033);
            c.table_hover = hex(0x283548);
            c.table_row_border = hex(0x334155);
            c.list = hex(0x1e293b);
            c.list_even = hex(0x162033);
            c.list_hover = hex(0x283548);
            c.success = hex(0x059669);
            c.warning = hex(0xd97706);
            c.danger = hex(0xe11d48);
            c.info = hex(0x2563eb);
        } else {
            c.background = hex(0xf8fafc);
            c.foreground = hex(0x0f172a);
            c.muted = hex(0xf1f5f9);
            c.muted_foreground = hex(0x475569);
            c.accent = hex(0xe2e8f0);
            c.accent_foreground = hex(0x0f172a);
            c.primary = hex(0x4f46e5);
            c.primary_hover = hex(0x4338ca);
            c.primary_active = hex(0x3730a3);
            c.primary_foreground = hex(0xffffff);
            c.secondary = hex(0xe2e8f0);
            c.secondary_foreground = hex(0x0f172a);
            c.border = hex(0xcbd5e1);
            c.input = hex(0xcbd5e1);
            c.sidebar = hex(0xf1f5f9);
            c.sidebar_border = hex(0xe2e8f0);
            c.sidebar_foreground = hex(0x0f172a);
            c.table = hex(0xffffff);
            c.table_head = hex(0xf1f5f9);
            c.table_head_foreground = hex(0x334155);
            c.table_even = hex(0xf8fafc);
            c.table_hover = hex(0xe2e8f0);
            c.table_row_border = hex(0xe2e8f0);
            c.list = hex(0xffffff);
            c.list_even = hex(0xf8fafc);
            c.list_hover = hex(0xe2e8f0);
            c.success = hex(0x059669);
            c.warning = hex(0xb45309);
            c.danger = hex(0xbe123c);
            c.info = hex(0x1d4ed8);
        }
    });
}

/// Aplica o tema escuro padrão ao iniciar a aplicação desktop.
pub fn apply_default_theme(cx: &mut App) {
    apply_mode(ThemeMode::Dark, None, cx);
}

/// Alterna entre os temas escuro e claro em tempo de execução.
pub fn toggle_theme(window: &mut Window, cx: &mut App) {
    let next = if cx.theme().is_dark() {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    };
    apply_mode(next, Some(window), cx);
}

/// Rótulo curto para o botão de alternância de tema conforme o modo atual.
pub fn toggle_theme_label(cx: &App) -> &'static str {
    if cx.theme().is_dark() {
        "Tema claro"
    } else {
        "Tema escuro"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linearize(channel: f32) -> f64 {
        let c = channel as f64;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    fn blend_over(fg: Hsla, bg: Hsla) -> (f32, f32, f32) {
        let f = fg.to_rgb();
        let b = bg.to_rgb();
        let a = f.a;
        (
            f.r * a + b.r * (1.0 - a),
            f.g * a + b.g * (1.0 - a),
            f.b * a + b.b * (1.0 - a),
        )
    }

    fn relative_luminance(rgb: (f32, f32, f32)) -> f64 {
        0.2126 * linearize(rgb.0) + 0.7152 * linearize(rgb.1) + 0.0722 * linearize(rgb.2)
    }

    fn contrast_ratio(fg: Hsla, bg: Hsla) -> f64 {
        let bg_solid = bg.to_rgb();
        let fg_blended = blend_over(fg, bg);
        let l1 = relative_luminance(fg_blended);
        let l2 = relative_luminance((bg_solid.r, bg_solid.g, bg_solid.b));
        let (bright, dark) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
        (bright + 0.05) / (dark + 0.05)
    }

    fn assert_palette_wcag(name: &str, p: RustHubPalette) {
        let text_pairs = [
            ("text_primary/surface", p.text_primary, p.surface),
            ("text_secondary/surface", p.text_secondary, p.surface),
            ("text_muted/surface", p.text_muted, p.surface),
            ("brand/surface", p.brand, p.surface),
            ("success_text/surface", p.success_text, p.surface),
            ("warning_text/surface", p.warning_text, p.surface),
            ("danger_text/surface", p.danger_text, p.surface),
            ("info_text/surface", p.info_text, p.surface),
            ("text_primary/canvas", p.text_primary, p.canvas),
            ("text_secondary/canvas", p.text_secondary, p.canvas),
            ("text_muted/canvas", p.text_muted, p.canvas),
        ];
        for (label, fg, bg) in text_pairs {
            let ratio = contrast_ratio(fg, bg);
            assert!(
                ratio >= 4.5,
                "[{name}] contraste insuficiente para {label}: {ratio:.2}:1"
            );
        }

        let badges = [
            ("badge_brand", p.badge_brand),
            ("badge_success", p.badge_success),
            ("badge_warning", p.badge_warning),
            ("badge_danger", p.badge_danger),
            ("badge_info", p.badge_info),
            ("badge_neutral", p.badge_neutral),
        ];
        for (label, badge) in badges {
            let (r, g, b) = blend_over(badge.bg, p.surface);
            let effective_bg = Hsla::from(gpui_kit::Rgba { r, g, b, a: 1.0 });
            let ratio = contrast_ratio(badge.fg, effective_bg);
            assert!(
                ratio >= 4.5,
                "[{name}] contraste insuficiente para {label}: {ratio:.2}:1"
            );
        }
    }

    #[test]
    fn test_light_and_dark_palettes_meet_wcag_aa() {
        assert_palette_wcag("light", light_palette());
        assert_palette_wcag("dark", dark_palette());
    }
}

use super::bases::{Aspect, Base};

pub struct AspectColors {
    pub base: &'static str,
    pub dark: &'static str,
    pub light: &'static str,
}

pub fn aspect_colors(aspect: Aspect) -> AspectColors {
    match aspect {
        Aspect::Vigilance => AspectColors {
            base: "#2563eb",
            dark: "#0c1f4d",
            light: "#60a5fa",
        },
        Aspect::Command => AspectColors {
            base: "#16a34a",
            dark: "#082e18",
            light: "#4ade80",
        },
        Aspect::Aggression => AspectColors {
            base: "#dc2626",
            dark: "#450a0a",
            light: "#f87171",
        },
        Aspect::Cunning => AspectColors {
            base: "#d97706",
            dark: "#422006",
            light: "#facc15",
        },
        Aspect::Neutral => AspectColors {
            base: "#475569",
            dark: "#1e293b",
            light: "#94a3b8",
        },
    }
}

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// A card-shaped picture in the base's aspect colours, shown when the official image can't load (offline, or a custom link that broke).
pub fn fallback_image(base: &Base) -> String {
    let colors = aspect_colors(base.aspect);
    let name = escape_xml(&base.name.to_uppercase());
    let location = escape_xml(&base.location.clone().unwrap_or_default().to_uppercase());
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 880 630"><defs><linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="{dark}"/><stop offset="52%" stop-color="#0a0f1d"/><stop offset="100%" stop-color="{base}"/></linearGradient><radialGradient id="glow" cx="50%" cy="44%" r="48%"><stop offset="0%" stop-color="{light}" stop-opacity="0.48"/><stop offset="100%" stop-color="#000" stop-opacity="0"/></radialGradient></defs><rect width="880" height="630" fill="url(#bg)"/><circle cx="440" cy="275" r="235" fill="url(#glow)"/><path d="M0,455 Q220,370 440,420 T880,395 L880,630 L0,630 Z" fill="#050811" fill-opacity="0.84"/><text x="440" y="300" text-anchor="middle" fill="#fff" font-family="sans-serif" font-weight="800" font-size="42" letter-spacing="3">{name}</text><text x="440" y="560" text-anchor="middle" fill="#f8fafc" font-family="sans-serif" font-weight="700" font-size="26" letter-spacing="4">{location}</text></svg>"##,
        dark = colors.dark,
        base = colors.base,
        light = colors.light,
    );
    format!(
        "data:image/svg+xml;utf8,{}",
        js_sys::encode_uri_component(&svg)
    )
}

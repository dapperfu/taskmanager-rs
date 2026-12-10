//! Settings labels.
//! Implements: SSS018, SSS026, SSS027

use crate::config::{Settings, ThemeChoice};

pub fn theme_label(theme: ThemeChoice) -> &'static str {
    match theme {
        ThemeChoice::System => "system",
        ThemeChoice::Light => "light",
        ThemeChoice::Dark => "dark",
    }
}

pub fn describe(settings: &Settings) -> String {
    format!(
        "refresh {} ms, theme {}, {}",
        settings.refresh_ms(),
        theme_label(settings.theme),
        settings.cpu_convention.label()
    )
}

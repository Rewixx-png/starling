//! Language selection and UI string translation for Starling's Android launcher (`ha_launcher`),
//! touch-control HUD editor, and Starling Control Hub (`android_control_ui`).
//!
//! Uses an English-to-target table (`ha_launcher/lang/ru.json`) matching Horizon's desktop launcher
//! pattern (`tr` / `trf`), returning `&'static str` for static keys with zero per-frame allocations.
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{
        OnceLock,
        atomic::{AtomicU8, Ordering},
    },
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LauncherLanguage {
    #[default]
    English,
    Russian,
}

impl LauncherLanguage {
    pub const ALL: [Self; 2] = [Self::English, Self::Russian];

    /// The Minecraft / Horizon `options.txt` language code synced with the active profile.
    pub const fn game_code(self) -> &'static str {
        match self {
            Self::English => "en_us",
            Self::Russian => "ru_ru",
        }
    }

    /// Name of the language in itself so the user can always find and switch back to it.
    pub const fn native_name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Russian => "Русский",
        }
    }

    /// Short description shown in the language chooser.
    pub const fn description(self) -> &'static str {
        match self {
            Self::English => "English interface and game language (en_us)",
            Self::Russian => "Русский интерфейс и язык игры (ru_ru)",
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// Sets the active Android UI language without touching the game's `lang`.
pub fn set(language: LauncherLanguage) {
    let idx = match language {
        LauncherLanguage::English => 0,
        LauncherLanguage::Russian => 1,
    };
    CURRENT.store(idx, Ordering::Relaxed);
}

/// Sets the active Android UI language and loads the matching bundled `lang`
/// so shared Starling restart and account messages match immediately.
pub fn apply(language: LauncherLanguage) {
    set(language);
    crate::lang::set(crate::lang::Language::load(&[], language.game_code()));
}

pub fn current() -> LauncherLanguage {
    match CURRENT.load(Ordering::Relaxed) {
        1 => LauncherLanguage::Russian,
        _ => LauncherLanguage::English,
    }
}

fn ru_table() -> &'static HashMap<String, String> {
    static RU: OnceLock<HashMap<String, String>> = OnceLock::new();
    RU.get_or_init(|| {
        serde_json::from_str(include_str!("ha_launcher/lang/ru.json")).unwrap_or_default()
    })
}

/// Returns `en` translated into the current launcher language, or `en` itself if missing.
pub fn tr(en: &str) -> &str {
    match current() {
        LauncherLanguage::English => en,
        LauncherLanguage::Russian => match ru_table().get(en) {
            Some(translated) => translated.as_str(),
            None => en,
        },
    }
}

/// Translates `en` and replaces `{name}` placeholders with the provided arguments.
pub fn trf(en: &str, args: &[(&str, &str)]) -> String {
    let mut out = tr(en).to_owned();
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ru_table_parses_and_translates_basic_strings() {
        assert!(!ru_table().is_empty());
        set(LauncherLanguage::Russian);
        assert_eq!(tr("Settings"), "Настройки");
        assert_eq!(tr("Language"), "Язык");
        assert_eq!(trf("Profile {n}", &[("n", "2")]), "Профиль 2");
        set(LauncherLanguage::English);
        assert_eq!(tr("Settings"), "Settings");
        assert_eq!(trf("Profile {n}", &[("n", "2")]), "Profile 2");
    }

    #[test]
    fn launcher_language_serde_roundtrip() {
        let ru = serde_json::to_string(&LauncherLanguage::Russian).unwrap();
        assert_eq!(ru, "\"russian\"");
        assert_eq!(
            serde_json::from_str::<LauncherLanguage>(&ru).unwrap(),
            LauncherLanguage::Russian
        );
        let en = serde_json::to_string(&LauncherLanguage::English).unwrap();
        assert_eq!(en, "\"english\"");
        assert_eq!(
            serde_json::from_str::<LauncherLanguage>(&en).unwrap(),
            LauncherLanguage::English
        );
    }
}

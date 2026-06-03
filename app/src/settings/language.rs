use enum_iterator::Sequence;
use serde::{Deserialize, Serialize};
use warp_core::settings::macros::define_settings_group;
use warp_core::settings::{SupportedPlatforms, SyncToCloud};

#[derive(
    Default,
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Sequence,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(
    description = "The language used for the Warp UI.",
    rename_all = "snake_case"
)]
pub enum Language {
    #[default]
    #[schemars(description = "English")]
    English,
    #[schemars(description = "简体中文")]
    SimplifiedChinese,
}

impl Language {
    pub fn locale_code(&self) -> &'static str {
        match self {
            Language::English => "en",
            Language::SimplifiedChinese => "zh-CN",
        }
    }
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Language::English => write!(f, "English"),
            Language::SimplifiedChinese => write!(f, "简体中文"),
        }
    }
}

define_settings_group!(LanguageSettings, settings: [
    language: LanguageSetting {
        type: Language,
        default: Language::English,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Never,
        private: false,
        storage_key: "Language",
        toml_path: "general.language",
        description: "The language used for the Warp UI.",
    },
]);

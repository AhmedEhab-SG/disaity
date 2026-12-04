use std::{fs, path::Path};

use rand::seq::IndexedRandom;
use serde::{Deserialize, Serialize};
use strum::VariantArray;
use toml::Value;

use super::utils::{ConfigError, Merge};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Persona {
    pub name: String,
    pub summary: String,
    pub personality: Personality,
    pub interactions: Interactions,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Personality {
    pub system: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Interactions {
    pub events: Events,
    pub colors: Colors,
    pub status: Vec<Status>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Events {
    pub lifecycle: Lifecycle,
    pub guild: Guild,
    pub dm: Dm,
    pub ai: Ai,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EventValues(Vec<String>);

impl EventValues {
    pub fn get_random_res(&self) -> Option<&str> {
        self.0.choose(&mut rand::rng()).map(|c| c.as_str())
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Lifecycle {
    pub on_ready: EventValues,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Guild {
    pub on_welcome: EventValues,
    pub on_join_vc: EventValues,
    pub on_leave_vc: EventValues,
    pub on_error: EventValues,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Dm {
    pub on_error: EventValues,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Ai {
    pub on_done: EventValues,
    pub on_no_answer: EventValues,
    pub on_content_filter: EventValues,
    pub on_max_tokens: EventValues,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Colors {
    pub primary: u32,
    pub success: u32,
    pub warning: u32,
    pub error: u32,
    pub accent: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Status {
    pub name: String,
    pub activity_type: ActivityType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ActivityType {
    Playing,
    Listening,
    Watching,
    Competing,
    Streaming,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, VariantArray)]
pub enum Preset {
    #[default]
    Bot,
    Emilia,
    Rem,
    Ram,
    Beatrice,
}

impl Preset {
    pub fn raw(self) -> &'static str {
        match self {
            Self::Bot => include_str!("../default/personas/bot.toml"),
            Self::Emilia => include_str!("../default/personas/emilia.toml"),
            Self::Rem => include_str!("../default/personas/rem.toml"),
            Self::Ram => include_str!("../default/personas/ram.toml"),
            Self::Beatrice => include_str!("../default/personas/beatrice.toml"),
        }
    }
}

impl Default for Persona {
    fn default() -> Self {
        Self::new(Preset::default())
    }
}

impl Merge for Persona {}

impl Persona {
    pub fn new(base: Preset) -> Self {
        toml::from_str(base.raw()).expect("malformed default persona")
    }

    /// persona from a file, nothing fallback to preset default
    pub fn from_file(path: &Path) -> Result<Self, ConfigError> {
        Ok(toml::from_str(&fs::read_to_string(path)?)?)
    }

    /// merge a file over this persona, keys you leave out keep their value
    pub fn from_file_over(self, path: &Path) -> Result<Self, ConfigError> {
        let mut base = Value::try_from(&self)?;

        let user_val: Value = toml::from_str(&fs::read_to_string(path)?)?;

        Self::safe_merge(&mut base, user_val);

        Ok(base.try_into()?)
    }
}

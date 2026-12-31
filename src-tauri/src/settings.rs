use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

use crate::error::{AppError, Result};

/// Keep in sync with `Settings` in `src/types/app.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Whether touches on the phone move and click the mouse.
    pub touch_control: bool,
    /// Whether the phone can type and use shortcuts.
    pub keyboard_control: bool,
    /// Whether the phone can play, pause and change the volume.
    pub media_control: bool,
    /// Whether the phone can lock the computer.
    pub lock_control: bool,
    pub quality: Quality,
    /// The language of the app and of the phone's page.
    pub language: Language,
    /// The screen to show. The main screen is used when it is not set.
    pub display_id: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            touch_control: true,
            keyboard_control: true,
            media_control: true,
            lock_control: true,
            quality: Quality::Balanced,
            language: Language::En,
            display_id: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    Smooth,
    Balanced,
    Sharp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Ar,
}

impl Quality {
    /// The longest side of the video, in pixels.
    pub fn max_side(self) -> u32 {
        match self {
            Self::Smooth => 1280,
            Self::Balanced => 1920,
            Self::Sharp => 2560,
        }
    }

    /// The most bits per second to use on a good network.
    pub fn max_bitrate(self) -> u32 {
        match self {
            Self::Smooth => 6_000_000,
            Self::Balanced => 12_000_000,
            Self::Sharp => 25_000_000,
        }
    }
}

/// Reads the settings, or returns the defaults when there are none to read.
pub fn load(file: &Path) -> Settings {
    fs::read(file)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn save(file: &Path, settings: &Settings) -> Result<()> {
    let json =
        serde_json::to_vec_pretty(settings).map_err(AppError::system("save the settings"))?;
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder).map_err(AppError::system("save the settings"))?;
    }
    // Writing beside the file first means a crash cannot leave half a file.
    let draft = file.with_extension("tmp");
    fs::write(&draft, json)
        .and_then(|()| fs::rename(&draft, file))
        .map_err(AppError::system("save the settings"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_and_unknown_fields_use_defaults() {
        let settings: Settings = serde_json::from_str(r#"{"touchControl":false,"old":1}"#).unwrap();
        assert!(!settings.touch_control);
        assert_eq!(settings.quality, Quality::Balanced);
    }

    #[test]
    fn saved_settings_load_again() {
        let file = std::env::temp_dir().join(format!("duoview-{}.json", std::process::id()));
        let settings = Settings {
            touch_control: false,
            quality: Quality::Sharp,
            display_id: Some("a".into()),
            ..Settings::default()
        };
        save(&file, &settings).unwrap();
        assert_eq!(load(&file), settings);
        fs::remove_file(&file).unwrap();
        assert_eq!(load(&file), Settings::default());
    }
}

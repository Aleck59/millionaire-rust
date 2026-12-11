use eframe::egui::Color32;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeKind {
    ClassicTv,
    MidnightNeon,
    EmeraldStudio,
    LightPaper,
}

impl ThemeKind {
    pub const ALL: [ThemeKind; 4] = [
        ThemeKind::ClassicTv,
        ThemeKind::MidnightNeon,
        ThemeKind::EmeraldStudio,
        ThemeKind::LightPaper,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemeKind::ClassicTv => "Классика ТВ",
            ThemeKind::MidnightNeon => "Ночной неон",
            ThemeKind::EmeraldStudio => "Изумруд",
            ThemeKind::LightPaper => "Светлая",
        }
    }

    pub fn is_light(self) -> bool {
        matches!(self, ThemeKind::LightPaper)
    }

    pub fn palette(self) -> ThemePalette {
        match self {
            ThemeKind::ClassicTv => ThemePalette {
                bg: Color32::from_rgb(7, 46, 92),
                bg_dark: Color32::from_rgb(4, 28, 60),
                box_fill: Color32::from_rgb(0, 0, 0),
                box_hover: Color32::from_rgb(16, 38, 72),
                border: Color32::from_rgb(154, 182, 214),
                border_dim: Color32::from_rgb(78, 98, 124),
                accent: Color32::from_rgb(245, 188, 36),
                accent_bar: Color32::from_rgb(246, 192, 42),
                accent_dim: Color32::from_rgb(150, 118, 38),
                text: Color32::from_rgb(246, 248, 255),
                text_muted: Color32::from_rgb(165, 186, 212),
                text_on_accent: Color32::from_rgb(0, 0, 0),
                locked: Color32::from_rgb(235, 146, 24),
                correct: Color32::from_rgb(32, 168, 76),
                wrong: Color32::from_rgb(208, 44, 52),
                lifeline_fill: Color32::from_rgb(42, 66, 98),
                lifeline_inner: Color32::from_rgb(84, 108, 138),
            },
            ThemeKind::MidnightNeon => ThemePalette {
                bg: Color32::from_rgb(11, 16, 38),
                bg_dark: Color32::from_rgb(7, 10, 26),
                box_fill: Color32::from_rgb(18, 24, 54),
                box_hover: Color32::from_rgb(28, 38, 82),
                border: Color32::from_rgb(78, 198, 245),
                border_dim: Color32::from_rgb(56, 70, 110),
                accent: Color32::from_rgb(255, 206, 68),
                accent_bar: Color32::from_rgb(78, 198, 245),
                accent_dim: Color32::from_rgb(122, 144, 186),
                text: Color32::from_rgb(240, 246, 255),
                text_muted: Color32::from_rgb(144, 166, 208),
                text_on_accent: Color32::from_rgb(8, 12, 28),
                locked: Color32::from_rgb(245, 152, 36),
                correct: Color32::from_rgb(34, 196, 118),
                wrong: Color32::from_rgb(230, 62, 78),
                lifeline_fill: Color32::from_rgb(24, 38, 78),
                lifeline_inner: Color32::from_rgb(46, 74, 126),
            },
            ThemeKind::EmeraldStudio => ThemePalette {
                bg: Color32::from_rgb(10, 52, 46),
                bg_dark: Color32::from_rgb(6, 34, 30),
                box_fill: Color32::from_rgb(8, 20, 20),
                box_hover: Color32::from_rgb(16, 44, 42),
                border: Color32::from_rgb(124, 198, 178),
                border_dim: Color32::from_rgb(60, 96, 88),
                accent: Color32::from_rgb(244, 198, 82),
                accent_bar: Color32::from_rgb(244, 198, 82),
                accent_dim: Color32::from_rgb(156, 134, 72),
                text: Color32::from_rgb(242, 250, 248),
                text_muted: Color32::from_rgb(156, 194, 186),
                text_on_accent: Color32::from_rgb(6, 20, 18),
                locked: Color32::from_rgb(232, 146, 38),
                correct: Color32::from_rgb(40, 184, 96),
                wrong: Color32::from_rgb(214, 58, 66),
                lifeline_fill: Color32::from_rgb(20, 74, 66),
                lifeline_inner: Color32::from_rgb(56, 118, 108),
            },
            ThemeKind::LightPaper => ThemePalette {
                bg: Color32::from_rgb(236, 240, 247),
                bg_dark: Color32::from_rgb(220, 227, 238),
                box_fill: Color32::from_rgb(255, 255, 255),
                box_hover: Color32::from_rgb(235, 243, 255),
                border: Color32::from_rgb(82, 112, 156),
                border_dim: Color32::from_rgb(176, 186, 202),
                accent: Color32::from_rgb(184, 112, 8),
                accent_bar: Color32::from_rgb(245, 188, 36),
                accent_dim: Color32::from_rgb(148, 122, 82),
                text: Color32::from_rgb(20, 28, 44),
                text_muted: Color32::from_rgb(92, 106, 128),
                text_on_accent: Color32::from_rgb(18, 22, 32),
                locked: Color32::from_rgb(240, 160, 40),
                correct: Color32::from_rgb(30, 152, 74),
                wrong: Color32::from_rgb(206, 52, 58),
                lifeline_fill: Color32::from_rgb(202, 214, 232),
                lifeline_inner: Color32::from_rgb(232, 238, 248),
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub bg: Color32,
    pub bg_dark: Color32,
    pub box_fill: Color32,
    pub box_hover: Color32,
    pub border: Color32,
    pub border_dim: Color32,
    pub accent: Color32,
    pub accent_bar: Color32,
    pub accent_dim: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub text_on_accent: Color32,
    pub locked: Color32,
    pub correct: Color32,
    pub wrong: Color32,
    pub lifeline_fill: Color32,
    pub lifeline_inner: Color32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: ThemeKind,
    pub sound_enabled: bool,
    pub games_played: u32,
    pub best_prize: u32,
    pub total_answered: u32,
    pub total_correct: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemeKind::ClassicTv,
            sound_enabled: true,
            games_played: 0,
            best_prize: 0,
            total_answered: 0,
            total_correct: 0,
        }
    }
}

impl AppSettings {
    pub fn settings_path() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let dir = PathBuf::from(appdata).join("MillionaireProgramming");
            let _ = std::fs::create_dir_all(&dir);
            return dir.join("settings.json");
        }
        PathBuf::from("settings.json")
    }

    pub fn load() -> Self {
        let path = Self::settings_path();
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = Self::settings_path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}

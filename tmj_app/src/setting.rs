use std::{fs, path::PathBuf, sync::LazyLock};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tmj_core::pathes;

fn default_window_title() -> String {
    "TermAVG".into()
}

#[derive(Serialize, Deserialize, Clone)]
pub struct MainMenuSessionBgMapItem {
    pub session_id_min: usize,
    pub session_id_max: usize,
    pub bg_img: PathBuf,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct GameSetting {
    pub resolution: (u16, u16),
    pub preprogress_script: Vec<String>, // 需要预处理的脚本路径
    pub is_force_skipable: bool,
    pub save_dir: PathBuf,
    pub gallery_dir: PathBuf,
    pub about_file: Option<PathBuf>,
    pub entre_script: PathBuf,
    pub mainmenu_title_file: Option<PathBuf>,
    pub mainmenu_default_bg_img: PathBuf,
    pub mainmenu_session_bg_map: Vec<MainMenuSessionBgMapItem>,
    pub mainmenu_default_bgm: PathBuf,
    pub default_bg_img: PathBuf,
    pub default_face_img: PathBuf,
    pub max_history_ls: usize,
    #[serde(default = "default_window_title")]
    pub window_title: String,
}

impl GameSetting {
    pub fn abs_save_dir(&self) -> Result<PathBuf, std::io::Error> {
        let slot_dir = self.save_dir.clone();
        let slot_dir = pathes::path(slot_dir);
        pathes::ensure_dir(slot_dir)
    }

    pub fn entre_script_path(&self) -> Result<PathBuf, std::io::Error> {
        let script_path = self.entre_script.clone();
        let script_path = pathes::path(script_path);
        pathes::ensure_file(script_path)
    }
}

fn read_setting_file() -> anyhow::Result<GameSetting> {
    let path = pathes::path("setting.toml");
    let setting = if fs::exists(&path)? {
        tracing::info!("read setting file: {:?}", path);
        let cnt = fs::read_to_string(path).context("current setting file unreadable!")?;
        let game_setting = toml::from_str::<GameSetting>(&cnt)?;
        game_setting
    } else {
        tracing::error!("{:?} setting file not found", path);
        let game_setting = GameSetting::default();
        let cnt = toml::to_string(&game_setting)?;
        fs::write(path, cnt)?;
        game_setting
    };
    Ok(setting)
}

pub static SETTING: LazyLock<GameSetting> = LazyLock::new(|| {
    // try build cfg dir and read from file/or create default cfg file
    match read_setting_file() {
        Ok(setting) => setting,
        Err(e) => {
            tracing::error!("when try load or create setting file: {:?}", e);
            GameSetting::default()
        }
    }
});

impl Default for GameSetting {
    fn default() -> Self {
        let resolution = (240, 67);
        Self {
            resolution: resolution,
            is_force_skipable: false,
            save_dir: "save".into(),
            gallery_dir: "resource/gallery".into(),
            about_file: Some("resource/about.txt".into()),
            preprogress_script: Vec::new(),
            entre_script: "resource/script.fs".into(),
            mainmenu_title_file: None,
            mainmenu_default_bg_img: "".into(),
            mainmenu_default_bgm: "".into(),
            mainmenu_session_bg_map: Vec::new(),
            default_bg_img: "resource/default_background_img.png".into(),
            default_face_img: "resource/default_face_img.png".into(),
            max_history_ls: 60,
            window_title: default_window_title(),
        }
    }
}

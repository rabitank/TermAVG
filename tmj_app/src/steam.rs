use std::{
    sync::{Mutex, OnceLock},
};

pub use steamworks;
use steamworks::{AppId, Client};

static INSTANCE: OnceLock<Mutex<SteamManager>> = OnceLock::new();

/// TerminalLove 的 Steam AppID（见 steam/app_build.vdf）。
const DEFAULT_APPID: u32 = 5845400;

fn app_id() -> u32 {
    std::env::var("TMJ_STEAM_APPID")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_APPID)
}

pub struct SteamManager {
    client: Client,
}

impl SteamManager {
    pub fn init() {
        match Client::init() {
            Ok(client) => {
                let _ = INSTANCE.set(Mutex::new(SteamManager { client }));
            }
            Err(err) => {
                // 非 Steam 环境（本地开发、deb/arch 包）不应该因此崩溃。
                tracing::warn!("Steam init failed, running without Steam: {err:?}");
            }
        }
    }

    pub fn with_client<F>(f: F)
    where
        F: FnOnce(&mut Client),
    {
        INSTANCE.get().map(|mutex| {
            let mut guard = mutex.lock().unwrap();
            f(&mut guard.client);
        });
    }

    pub fn restart_if_necessary() -> bool {
        // 本地开发：有 steam_appid.txt 时直接运行，不交给 Steam 重启。
        if std::path::Path::new("steam_appid.txt").exists() {
            return false;
        }
        steamworks::restart_app_if_necessary(AppId(app_id()))
    }
}

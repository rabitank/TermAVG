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
                // 拉取当前用户的统计/成就；UserStatsReceived 会在主循环的
                // run_callbacks() 里被处理。
                client
                    .user_stats()
                    .request_user_stats(client.user().steam_id().raw());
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
        if let Some(mutex) = INSTANCE.get() {
            let mut guard = mutex.lock().unwrap();
            f(&mut guard.client);
        }
    }

    pub fn restart_if_necessary() -> bool {
        // 本地开发：有 steam_appid.txt 时直接运行，不交给 Steam 重启。
        if std::path::Path::new("steam_appid.txt").exists() {
            return false;
        }
        steamworks::restart_app_if_necessary(AppId(app_id()))
    }

    /// 解锁一个 Steam 成就，参数是 Steamworks 后台里的 API Name。
    ///
    /// `set()` 只修改内存状态，必须再调用 `store_stats()` 才会同步到
    /// Steam 服务器并触发 Overlay 提示，所以这里两步都做。
    ///
    /// 返回 `true` 表示成就已解锁（或之前就解锁过）；Steam 不可用、
    /// 成就名不存在时返回 `false`，不会 panic。
    pub fn unlock_achievement(api: impl AsRef<str>) -> bool {
        let name = api.as_ref();

        if INSTANCE.get().is_none() {
            tracing::debug!("Steam not initialized, skip achievement: {name}");
            return false;
        }

        let mut unlocked = false;
        Self::with_client(|client| {
            unlocked = unlock_now(client, name);
        });
        unlocked
    }
}

fn unlock_now(client: &mut Client, name: &str) -> bool {
    let stats = client.user_stats();
    let achievement = stats.achievement(name);

    match achievement.get() {
        // 已经解锁过就不用再 store，避免重复的 Overlay 提示。
        Ok(true) => return true,
        Ok(false) => {}
        // 统计还没同步完成时 get 会失败，仍然尝试 set。
        Err(()) => {
            tracing::debug!("achievement state unavailable, attempting unlock: {name}");
        }
    }

    if achievement.set().is_err() {
        tracing::warn!("Steam rejected achievement (unknown API name?): {name}");
        return false;
    }

    match stats.store_stats() {
        Ok(()) => {
            tracing::info!("Steam achievement unlocked: {name}");
            true
        }
        Err(()) => {
            tracing::warn!("Steam achievement set but store_stats failed: {name}");
            false
        }
    }
}

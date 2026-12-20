use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex, OnceLock,
};

pub use steamworks;
use steamworks::{AppId, CallbackHandle, Client};

static INSTANCE: OnceLock<Mutex<SteamManager>> = OnceLock::new();

/// `UserStatsReceived` 是否已经成功回调过。
static STATS_READY: AtomicBool = AtomicBool::new(false);
/// 在统计就绪前触发的成就，先记下来，等回调后补发。
static PENDING_ACHIEVEMENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());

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
    /// 保持回调注册；drop 掉这个 handle 回调就没了。
    _stats_callback: CallbackHandle,
}

impl SteamManager {
    pub fn init() {
        match Client::init() {
            Ok(client) => {
                let own_id = client.user().steam_id().raw();

                let stats_callback = client.register_callback(
                    move |val: steamworks::UserStatsReceived| {
                        if val.steam_id.raw() == own_id && val.result.is_ok() {
                            STATS_READY.store(true, Ordering::Relaxed);
                            tracing::debug!("Steam user stats received");
                        }
                    },
                );

                // 拉取当前用户的统计/成就；UserStatsReceived 会在主循环的
                // run_callbacks() 里被处理。
                client.user_stats().request_user_stats(own_id);
                let _ = INSTANCE.set(Mutex::new(SteamManager {
                    client,
                    _stats_callback: stats_callback,
                }));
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
        // 已经由 Steam 启动（Steam 会设置这些环境变量），不要再次触发重启检查。
        if std::env::var_os("SteamAppId").is_some()
            || std::env::var_os("SteamGameId").is_some()
            || std::env::var_os("SteamClientLaunch").is_some()
        {
            return false;
        }
        steamworks::restart_app_if_necessary(AppId(app_id()))
    }

    /// 每帧调用：处理 Steam 回调，并补发统计就绪前排队的成就。
    pub fn tick() {
        Self::with_client(|client| client.run_callbacks());
        Self::flush_pending_achievements();
        Self::maybe_test_achievement();
    }

    /// 开发用：`TMJ_TEST_ACHIEVEMENT=ACH_NAME` 时，在统计就绪后自动解锁一次。
    fn maybe_test_achievement() {
        static DONE: AtomicBool = AtomicBool::new(false);

        if DONE.load(Ordering::Relaxed) {
            return;
        }
        let Ok(name) = std::env::var("TMJ_TEST_ACHIEVEMENT") else {
            return;
        };
        if name.is_empty() || !STATS_READY.load(Ordering::Relaxed) {
            return;
        }

        DONE.store(true, Ordering::Relaxed);
        tracing::info!("test achievement requested: {name}");
        if !Self::unlock_achievement(&name) {
            tracing::warn!("test achievement failed: {name}");
        }
    }

    /// 解锁一个 Steam 成就，参数是 Steamworks 后台里的 API Name。
    ///
    /// `set()` 只修改内存状态，必须再调用 `store_stats()` 才会同步到
    /// Steam 服务器并触发 Overlay 提示，所以这里两步都做。
    ///
    /// 如果 `UserStatsReceived` 还没到，会先排队，等 `tick()` 里回调处理完
    /// 再自动补发。返回 `true` 表示当前已经解锁成功。
    pub fn unlock_achievement(api: impl AsRef<str>) -> bool {
        let name = api.as_ref();

        if INSTANCE.get().is_none() {
            tracing::debug!("Steam not initialized, skip achievement: {name}");
            return false;
        }

        if !STATS_READY.load(Ordering::Relaxed) {
            let mut pending = PENDING_ACHIEVEMENTS.lock().unwrap();
            if !pending.iter().any(|n| n == name) {
                tracing::debug!("queue achievement until Steam stats are ready: {name}");
                pending.push(name.to_owned());
                // Steam 一直不可用时避免无限增长。
                if pending.len() > 64 {
                    pending.remove(0);
                }
            }
            return false;
        }

        let mut unlocked = false;
        Self::with_client(|client| {
            unlocked = unlock_now(client, name);
        });
        unlocked
    }

    fn flush_pending_achievements() {
        if !STATS_READY.load(Ordering::Relaxed) {
            return;
        }

        let pending: Vec<String> = {
            let mut guard = PENDING_ACHIEVEMENTS.lock().unwrap();
            std::mem::take(&mut *guard)
        };

        for name in pending {
            let mut unlocked = false;
            Self::with_client(|client| {
                unlocked = unlock_now(client, &name);
            });
            if !unlocked {
                // 统计已就绪还失败，通常说明后台没有这个 API Name，不再重试。
                tracing::warn!("Steam achievement still failed after stats ready: {name}");
            }
        }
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

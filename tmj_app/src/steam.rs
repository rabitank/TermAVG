use std::{
    sync::{Mutex, OnceLock},
};

pub use steamworks;
use steamworks::{AppId, Client};

static INSTANCE: OnceLock<Mutex<SteamManager>> = OnceLock::new();

const APPID: u32 = 480;

pub struct SteamManager {
    client: Client,
}

impl SteamManager {
    pub fn init() {
        let client = Client::init().expect("Boot SteamClient Failed.");
        let _ = INSTANCE.set(Mutex::new(SteamManager { client }));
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
        let appid: AppId = AppId(APPID);
        steamworks::restart_app_if_necessary(appid)
    }
}

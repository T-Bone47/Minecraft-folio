use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

pub const ADVANCEMENT_STORAGE_KEY: &str = "asish_world_advancements_unlocked";
pub const TIME_OF_DAY_STORAGE_KEY: &str = "asish_world_time_of_day";

/// Minimal storage abstraction so `AppState` persistence can be tested natively
/// against simulated `SecurityError` denials as well as browser storage.
pub trait StorageBackend {
    fn get_item(&self, key: &str) -> Result<Option<String>, String>;
    fn set_item(&self, key: &str, value: &str) -> Result<(), String>;
    fn remove_item(&self, key: &str) -> Result<(), String>;
}

/// In-memory storage backend for tests and non-WASM contexts.
#[derive(Debug, Default)]
pub struct MemoryStorage {
    entries: RefCell<BTreeMap<String, String>>,
}

impl StorageBackend for MemoryStorage {
    fn get_item(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self.entries.borrow().get(key).cloned())
    }

    fn set_item(&self, key: &str, value: &str) -> Result<(), String> {
        self.entries
            .borrow_mut()
            .insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn remove_item(&self, key: &str) -> Result<(), String> {
        self.entries.borrow_mut().remove(key);
        Ok(())
    }
}

/// Browser `localStorage` backend catching all JS errors (including DOM `SecurityError`).
#[derive(Debug, Default)]
pub struct BrowserLocalStorage;

impl StorageBackend for BrowserLocalStorage {
    #[cfg(target_arch = "wasm32")]
    fn get_item(&self, key: &str) -> Result<Option<String>, String> {
        let storage = web_sys::window()
            .ok_or_else(|| "window unavailable".to_string())?
            .local_storage()
            .map_err(|e| format!("{e:?}"))?
            .ok_or_else(|| "localStorage unavailable".to_string())?;
        storage.get_item(key).map_err(|e| format!("{e:?}"))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn get_item(&self, _key: &str) -> Result<Option<String>, String> {
        Ok(None)
    }

    #[cfg(target_arch = "wasm32")]
    fn set_item(&self, key: &str, value: &str) -> Result<(), String> {
        let storage = web_sys::window()
            .ok_or_else(|| "window unavailable".to_string())?
            .local_storage()
            .map_err(|e| format!("{e:?}"))?
            .ok_or_else(|| "localStorage unavailable".to_string())?;
        storage.set_item(key, value).map_err(|e| format!("{e:?}"))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn set_item(&self, _key: &str, _value: &str) -> Result<(), String> {
        Ok(())
    }

    #[cfg(target_arch = "wasm32")]
    fn remove_item(&self, key: &str) -> Result<(), String> {
        let storage = web_sys::window()
            .ok_or_else(|| "window unavailable".to_string())?
            .local_storage()
            .map_err(|e| format!("{e:?}"))?
            .ok_or_else(|| "localStorage unavailable".to_string())?;
        storage.remove_item(key).map_err(|e| format!("{e:?}"))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn remove_item(&self, _key: &str) -> Result<(), String> {
        Ok(())
    }
}

/// Browser `sessionStorage` backend catching all JS errors (including DOM `SecurityError`).
#[derive(Debug, Default)]
pub struct BrowserSessionStorage;

impl StorageBackend for BrowserSessionStorage {
    #[cfg(target_arch = "wasm32")]
    fn get_item(&self, key: &str) -> Result<Option<String>, String> {
        let storage = web_sys::window()
            .ok_or_else(|| "window unavailable".to_string())?
            .session_storage()
            .map_err(|e| format!("{e:?}"))?
            .ok_or_else(|| "sessionStorage unavailable".to_string())?;
        storage.get_item(key).map_err(|e| format!("{e:?}"))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn get_item(&self, _key: &str) -> Result<Option<String>, String> {
        Ok(None)
    }

    #[cfg(target_arch = "wasm32")]
    fn set_item(&self, key: &str, value: &str) -> Result<(), String> {
        let storage = web_sys::window()
            .ok_or_else(|| "window unavailable".to_string())?
            .session_storage()
            .map_err(|e| format!("{e:?}"))?
            .ok_or_else(|| "sessionStorage unavailable".to_string())?;
        storage.set_item(key, value).map_err(|e| format!("{e:?}"))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn set_item(&self, _key: &str, _value: &str) -> Result<(), String> {
        Ok(())
    }

    #[cfg(target_arch = "wasm32")]
    fn remove_item(&self, key: &str) -> Result<(), String> {
        let storage = web_sys::window()
            .ok_or_else(|| "window unavailable".to_string())?
            .session_storage()
            .map_err(|e| format!("{e:?}"))?
            .ok_or_else(|| "sessionStorage unavailable".to_string())?;
        storage.remove_item(key).map_err(|e| format!("{e:?}"))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn remove_item(&self, _key: &str) -> Result<(), String> {
        Ok(())
    }
}

/// Panic-free storage wrapper that absorbs `SecurityError`, `QuotaExceededError`,
/// and missing Web Storage APIs.
#[derive(Clone)]
pub struct SafeStorage {
    backend: Rc<Box<dyn StorageBackend>>,
}

impl SafeStorage {
    pub fn new(backend: Box<dyn StorageBackend>) -> Self {
        Self {
            backend: Rc::new(backend),
        }
    }

    pub fn local() -> Self {
        Self::new(Box::new(BrowserLocalStorage))
    }

    pub fn session() -> Self {
        Self::new(Box::new(BrowserSessionStorage))
    }

    pub fn get_item(&self, key: &str) -> Option<String> {
        self.backend.get_item(key).ok().flatten()
    }

    pub fn set_item(&self, key: &str, value: &str) -> bool {
        self.backend.set_item(key, value).is_ok()
    }

    pub fn remove_item(&self, key: &str) -> bool {
        self.backend.remove_item(key).is_ok()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TimeOfDay {
    #[default]
    Day,
    Sunset,
    Night,
}

impl TimeOfDay {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Sunset => "sunset",
            Self::Night => "night",
        }
    }

    pub fn from_storage(raw: &str) -> Self {
        match raw {
            "sunset" => Self::Sunset,
            "night" => Self::Night,
            _ => Self::Day,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderStats {
    pub draw_calls: u32,
    pub triangles: u32,
    pub geometries: u32,
    pub textures: u32,
    pub texture_bytes_estimate: u64,
}

/// Shared reactive application state replacing Zustand stores in `frontier-web`.
#[derive(Clone, Copy)]
pub struct AppState {
    pub cli_open: RwSignal<bool>,
    pub show_performance_hud: RwSignal<bool>,
    pub show_controls_help: RwSignal<bool>,
    pub directory_open: RwSignal<bool>,
    pub minimap_open: RwSignal<bool>,
    pub time_of_day: RwSignal<TimeOfDay>,
    pub render_stats: RwSignal<RenderStats>,
    pub unlocked_advancements: RwSignal<Vec<String>>,
}

impl AppState {
    pub fn new_with_storage(local: &SafeStorage) -> Self {
        let initial_advancements = local
            .get_item(ADVANCEMENT_STORAGE_KEY)
            .and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok())
            .unwrap_or_default();

        let initial_time = local
            .get_item(TIME_OF_DAY_STORAGE_KEY)
            .map(|raw| TimeOfDay::from_storage(&raw))
            .unwrap_or_default();

        Self {
            cli_open: RwSignal::new(false),
            show_performance_hud: RwSignal::new(false),
            show_controls_help: RwSignal::new(true),
            directory_open: RwSignal::new(false),
            minimap_open: RwSignal::new(false),
            time_of_day: RwSignal::new(initial_time),
            render_stats: RwSignal::new(RenderStats::default()),
            unlocked_advancements: RwSignal::new(initial_advancements),
        }
    }

    pub fn unlock_advancement(&self, id: &str) {
        let mut updated = None;
        self.unlocked_advancements.update(|list| {
            if !list.iter().any(|existing| existing == id) {
                list.push(id.to_string());
                updated = Some(list.clone());
            }
        });
        if let Some(items) = updated
            && let Ok(json) = serde_json::to_string(&items)
        {
            let _ = SafeStorage::local().set_item(ADVANCEMENT_STORAGE_KEY, &json);
        }
    }

    pub fn set_time_of_day(&self, time: TimeOfDay) {
        self.time_of_day.set(time);
        let _ = SafeStorage::local().set_item(TIME_OF_DAY_STORAGE_KEY, time.as_str());
    }
}

pub fn provide_app_state() -> AppState {
    let local = SafeStorage::local();
    let state = AppState::new_with_storage(&local);
    provide_context(state);
    state
}

pub fn use_app_state() -> AppState {
    expect_context::<AppState>()
}

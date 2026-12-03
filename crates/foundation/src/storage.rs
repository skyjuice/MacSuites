//! Crash-safe atomic JSON settings persistence in `~/Library/Application Support/<App>/`.

use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fs;
use std::marker::PhantomData;
use std::path::PathBuf;

pub struct JsonStore<T> {
    path: PathBuf,
    _marker: PhantomData<T>,
}

impl<T> JsonStore<T>
where
    T: Serialize + DeserializeOwned + Default,
{
    pub fn for_app(app_dir: &str, filename: &str) -> Self {
        let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
        Self {
            path: base.join(app_dir).join(filename),
            _marker: PhantomData,
        }
    }

    pub fn from_path(path: PathBuf) -> Self {
        Self {
            path,
            _marker: PhantomData,
        }
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub fn load(&self) -> T {
        let Ok(raw) = fs::read_to_string(&self.path) else {
            return T::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save(&self, value: &T) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create settings dir: {e}"))?;
        }
        let json = serde_json::to_string_pretty(value)
            .map_err(|e| format!("serialize settings: {e}"))?;
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, json).map_err(|e| format!("write temp settings: {e}"))?;
        fs::rename(&tmp, &self.path).map_err(|e| format!("commit settings: {e}"))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
    struct Sample {
        count: u32,
        name: String,
    }

    #[test]
    fn round_trip_atomic_save() {
        let dir = std::env::temp_dir().join(format!("macsuites-store-test-{}", std::process::id()));
        let store = JsonStore::<Sample>::from_path(dir.join("prefs.json"));
        let sample = Sample {
            count: 7,
            name: "liquid".into(),
        };
        store.save(&sample).expect("save should succeed");
        assert_eq!(store.load(), sample);
        let _ = fs::remove_dir_all(&dir);
    }
}

use crate::error::AppResult;
use crate::services::paths::app_data_dir;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct SetupStore {
    github_key_added: bool,
}

fn store_path() -> AppResult<std::path::PathBuf> {
    Ok(app_data_dir()?.join("setup.json"))
}

fn load() -> AppResult<SetupStore> {
    let path = store_path()?;
    if !path.exists() {
        return Ok(SetupStore::default());
    }
    Ok(serde_json::from_str(&fs::read_to_string(path)?)?)
}

fn save(store: &SetupStore) -> AppResult<()> {
    let path = store_path()?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_string_pretty(store)?)?;
    fs::rename(tmp, path)?;
    Ok(())
}

pub fn is_github_key_added() -> bool {
    load().map(|s| s.github_key_added).unwrap_or(false)
}

pub fn mark_github_key_added(added: bool) -> AppResult<()> {
    let mut store = load()?;
    store.github_key_added = added;
    save(&store)
}

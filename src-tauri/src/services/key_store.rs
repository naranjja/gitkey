use crate::error::{AppError, AppResult};
use crate::services::paths::app_data_dir;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct KeyLabelEntry {
    label: String,
    updated_at: String,
}

fn labels_file() -> AppResult<std::path::PathBuf> {
    Ok(app_data_dir()?.join("key-labels.json"))
}

fn load_store() -> AppResult<BTreeMap<String, KeyLabelEntry>> {
    let path = labels_file()?;
    if !path.exists() {
        return Ok(BTreeMap::new());
    }
    let content = fs::read_to_string(&path)?;
    Ok(serde_json::from_str(&content)?)
}

fn save_store(store: &BTreeMap<String, KeyLabelEntry>) -> AppResult<()> {
    let path = labels_file()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_string_pretty(store)?)?;
    fs::rename(tmp, path)?;
    Ok(())
}

pub fn get_label(filename: &str) -> Option<String> {
    load_store()
        .ok()
        .and_then(|store| store.get(filename).map(|e| e.label.clone()))
}

pub fn set_label(filename: &str, label: &str) -> AppResult<()> {
    let trimmed = label.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidInput("Label cannot be empty".into()));
    }
    let mut store = load_store()?;
    store.insert(
        filename.to_string(),
        KeyLabelEntry {
            label: trimmed.to_string(),
            updated_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        },
    );
    save_store(&store)
}

pub fn remove_label(filename: &str) -> AppResult<()> {
    let mut store = load_store()?;
    store.remove(filename);
    save_store(&store)
}

pub fn apply_label(filename: &str, fallback: &str) -> String {
    get_label(filename).unwrap_or_else(|| fallback.to_string())
}

pub fn suggest_filename_from_label(label: &str) -> String {
    let slug: String = label
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else if c.is_whitespace() {
                '_'
            } else {
                '_'
            }
        })
        .collect();
    let slug = slug.trim_matches('_');
    if slug.is_empty() {
        "id_ed25519_gitkey".to_string()
    } else if slug.starts_with("id_") {
        slug.to_string()
    } else {
        format!("id_ed25519_{slug}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggest_filename_from_label_slug() {
        assert_eq!(
            suggest_filename_from_label("github_naranjja"),
            "id_ed25519_github_naranjja"
        );
    }
}

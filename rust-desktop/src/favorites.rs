//! Favoritos persistidos em JSON (~/.config/vistara-muralis/favorites.json).

use crate::models::WallpaperItem;
use std::path::PathBuf;

pub fn favorites_path() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("vistara-muralis").join("favorites.json")
}

pub fn load() -> Vec<WallpaperItem> {
    let p = favorites_path();
    if let Ok(text) = std::fs::read_to_string(&p) {
        if let Ok(list) = serde_json::from_str::<Vec<WallpaperItem>>(&text) {
            return list;
        }
    }
    Vec::new()
}

pub fn save(list: &[WallpaperItem]) {
    let p = favorites_path();
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string_pretty(list) {
        let _ = std::fs::write(&p, text);
    }
}

/// Liga/desliga o favorito. Retorna true se agora está favoritado.
pub fn toggle(list: &mut Vec<WallpaperItem>, item: &WallpaperItem) -> bool {
    if let Some(pos) = list.iter().position(|f| f.id == item.id && f.source == item.source) {
        list.remove(pos);
        save(list);
        false
    } else {
        list.push(item.clone());
        save(list);
        true
    }
}

pub fn is_favorite(list: &[WallpaperItem], item: &WallpaperItem) -> bool {
    list.iter().any(|f| f.id == item.id && f.source == item.source)
}

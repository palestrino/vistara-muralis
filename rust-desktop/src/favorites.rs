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
        // Migração: favoritos antigos podem ser de fontes removidas
        // (Reddit/Openverse/Unsplash/Pexels) — a variante desconhecida
        // quebra o parse do vetor inteiro. Mantém só os itens válidos
        // e regrava o arquivo, em vez de esvaziar os favoritos.
        if let Ok(values) = serde_json::from_str::<Vec<serde_json::Value>>(&text) {
            let kept = migrate_favorites(values);
            save(&kept);
            return kept;
        }
    }
    Vec::new()
}

/// Mantém só os favoritos que ainda desserializam (descarta os de
/// fontes removidas) — usado na migração de arquivos antigos.
fn migrate_favorites(values: Vec<serde_json::Value>) -> Vec<WallpaperItem> {
    values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrate_drops_removed_source_favorites() {
        let old = serde_json::json!([
            {"id": "1", "title": "A", "author": "", "source": "Wallhaven", "source_label": "Wallhaven", "thumb_url": "", "full_url": "", "width": 1, "height": 1, "page_url": ""},
            {"id": "2", "title": "B", "author": "", "source": "Reddit", "source_label": "r/x", "thumb_url": "", "full_url": "", "width": 1, "height": 1, "page_url": ""}
        ]);
        let values: Vec<serde_json::Value> = serde_json::from_value(old).unwrap();
        let kept = migrate_favorites(values);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].id, "1");
    }
}

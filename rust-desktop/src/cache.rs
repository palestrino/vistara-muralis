//! Cache em disco das miniaturas (~/.cache/vistara-muralis/thumbs).
//!
//! A chave é um hash simples (FNV-1a) da URL, com a extensão original
//! preservada quando dá para identificar.

use crate::models::thumb_cache_dir;
use std::path::PathBuf;

/// Hash FNV-1a 64 bits, estável entre execuções.
fn fnv1a(text: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in text.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn cache_path_for(url: &str) -> PathBuf {
    let ext = url
        .split('?')
        .next()
        .unwrap_or(url)
        .rsplit('.')
        .next()
        .filter(|e| e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or("jpg");
    thumb_cache_dir().join(format!("{:016x}.{}", fnv1a(url), ext))
}

pub fn read_cached(url: &str) -> Option<Vec<u8>> {
    let p = cache_path_for(url);
    std::fs::read(p).ok()
}

pub fn write_cached(url: &str, bytes: &[u8]) {
    let p = cache_path_for(url);
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(p, bytes);
}

//! Qualidade máxima permitida pelo dispositivo.
//!
//! Detecta a resolução física do monitor principal (via eframe/egui:
//! `screen_rect` em pontos × `pixels_per_point`) e, para cada item,
//! escolhe a maior variante de URL disponível que cubra essa resolução.

use crate::models::WallpaperItem;

/// Resolução física do monitor principal.
#[derive(Clone, Copy, Debug)]
pub struct DeviceInfo {
    pub width: u32,
    pub height: u32,
}

impl DeviceInfo {
    /// Detecta a resolução a partir do contexto egui (monitor principal).
    pub fn detect(ctx: &egui::Context) -> DeviceInfo {
        let rect = ctx.screen_rect();
        let ppp = ctx.pixels_per_point();
        let w = (rect.width() * ppp).round() as u32;
        let h = (rect.height() * ppp).round() as u32;
        // Se o egui ainda não souber o tamanho (janela minimizada etc.),
        // cai para Full HD como piso honesto.
        if w == 0 || h == 0 {
            DeviceInfo { width: 1920, height: 1080 }
        } else {
            DeviceInfo { width: w, height: h }
        }
    }

    pub fn label(&self) -> String {
        format!("{}x{}", self.width, self.height)
    }

    #[allow(dead_code)]
    pub fn pixels(&self) -> u64 {
        self.width as u64 * self.height as u64
    }
}

/// A imagem cobre a tela? (largura e altura >= resolução do dispositivo)
pub fn covers(item: &WallpaperItem, device: &DeviceInfo) -> bool {
    item.width >= device.width && item.height >= device.height
}

/// Dentre candidatos `(largura, altura, url)`, escolhe a maior variante
/// que cubra a resolução do dispositivo; se nenhuma cobrir, a maior que houver.
#[allow(dead_code)]
pub fn pick_best_url<'a>(
    candidates: &'a [(u32, u32, String)],
    device: &DeviceInfo,
) -> Option<&'a str> {
    if candidates.is_empty() {
        return None;
    }
    let mut sorted: Vec<&(u32, u32, String)> = candidates.iter().collect();
    sorted.sort_by_key(|(w, h, _)| w * h);
    for (w, h, url) in sorted.iter().rev() {
        if *w >= device.width && *h >= device.height {
            return Some(url.as_str());
        }
    }
    // Nenhuma cobre a tela: usa a maior disponível.
    sorted.last().map(|(_, _, url)| url.as_str())
}

/// Texto de qualidade exibido no card: resolução + selo.
/// (A UI atual compõe esse texto inline no card/detalhe; mantido como
/// utilitário para outros usos.)
#[allow(dead_code)]
pub fn quality_badge(item: &WallpaperItem, device: &DeviceInfo) -> String {
    if item.width == 0 || item.height == 0 {
        return "qualidade original".to_string();
    }
    if covers(item, device) {
        format!("{} • cobre sua tela {}", item.resolution(), device.label())
    } else {
        format!(
            "{} • abaixo da sua tela {} (será esticada)",
            item.resolution(),
            device.label()
        )
    }
}

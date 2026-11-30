//! Modelos de dados do Vistara Muralis: item de wallpaper, fontes, estilos e configurações.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Fonte de wallpapers — só três: Wallhaven, Bing e NASA APOD.
/// Nenhuma precisa de chave obrigatória (a NASA aceita chave própria,
/// mas funciona com a DEMO_KEY).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum SourceKind {
    Wallhaven,
    Bing,
    Nasa,
}

impl SourceKind {
    pub fn label(&self) -> &'static str {
        match self {
            SourceKind::Wallhaven => "Wallhaven",
            SourceKind::Bing => "Bing do dia",
            SourceKind::Nasa => "NASA APOD",
        }
    }

    pub fn all() -> &'static [SourceKind] {
        &[SourceKind::Wallhaven, SourceKind::Bing, SourceKind::Nasa]
    }
}

/// Fonte da troca automática diária de wallpaper.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum DailySource {
    Bing,
    Nasa,
    Alternate,
}

impl DailySource {
    pub fn label(&self) -> &'static str {
        match self {
            DailySource::Bing => "Bing do dia",
            DailySource::Nasa => "NASA APOD",
            DailySource::Alternate => "Alternar Bing e NASA",
        }
    }

    pub fn all() -> &'static [DailySource] {
        &[DailySource::Bing, DailySource::Nasa, DailySource::Alternate]
    }
}

impl Default for DailySource {
    fn default() -> Self {
        DailySource::Alternate
    }
}

/// Um wallpaper encontrado em alguma fonte.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WallpaperItem {
    pub id: String,
    pub title: String,
    pub author: String,
    /// Nome da fonte, ex. "Wallhaven" ou "r/wallpapers".
    pub source: SourceKind,
    pub source_label: String,
    /// URL da miniatura (baixa resolução, para a grade).
    pub thumb_url: String,
    /// URL da imagem em alta qualidade (a maior variante disponível).
    pub full_url: String,
    pub width: u32,
    pub height: u32,
    /// Página de origem (para crédito / abrir no navegador).
    pub page_url: String,
    /// Tags do item (Wallhaven; vazio nas outras fontes).
    #[serde(default)]
    pub tags: Vec<String>,
}

impl WallpaperItem {
    pub fn resolution(&self) -> String {
        if self.width > 0 && self.height > 0 {
            format!("{}x{}", self.width, self.height)
        } else {
            "resolução desconhecida".to_string()
        }
    }

    pub fn display_title(&self) -> String {
        if self.title.trim().is_empty() {
            format!("Wallpaper {}", self.id)
        } else {
            self.title.clone()
        }
    }

    /// Texto honesto de licença por fonte. O app não inventa licença:
    /// no Wallhaven a licença está na página de origem do wallpaper.
    pub fn license_label(&self) -> &'static str {
        match self.source {
            SourceKind::Wallhaven => "Wallhaven — veja a licença na página de origem",
            SourceKind::Bing => "Imagem do Bing — uso pessoal",
            SourceKind::Nasa => "Domínio público (NASA)",
        }
    }
}

/// Estilos de navegação. Cada estilo mapeia para query/tags por fonte.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    All,
    Nature,
    City,
    Abstract,
    Space,
    Minimal,
    Anime,
    Animals,
    Cars,
    Beach,
    Mountains,
    Amoled,
    Flowers,
    Architecture,
    Tech,
}

impl Style {
    pub fn all() -> &'static [Style] {
        &[
            Style::All,
            Style::Nature,
            Style::City,
            Style::Abstract,
            Style::Space,
            Style::Minimal,
            Style::Anime,
            Style::Animals,
            Style::Cars,
            Style::Beach,
            Style::Mountains,
            Style::Amoled,
            Style::Flowers,
            Style::Architecture,
            Style::Tech,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Style::All => "Todos",
            Style::Nature => "Natureza",
            Style::City => "Cidade",
            Style::Abstract => "Abstrato",
            Style::Space => "Espaço",
            Style::Minimal => "Minimalista",
            Style::Anime => "Anime",
            Style::Animals => "Animais",
            Style::Cars => "Carros",
            Style::Beach => "Praia e Mar",
            Style::Mountains => "Montanhas",
            Style::Amoled => "AMOLED",
            Style::Flowers => "Flores",
            Style::Architecture => "Arquitetura",
            Style::Tech => "Tecnologia",
        }
    }

    /// Termo de busca genérico (Wallhaven q=).
    pub fn query(&self) -> &'static str {
        match self {
            Style::All => "",
            Style::Nature => "nature landscape",
            Style::City => "city skyline",
            Style::Abstract => "abstract",
            Style::Space => "space stars galaxy",
            Style::Minimal => "minimal",
            Style::Anime => "anime",
            Style::Animals => "animals wildlife",
            Style::Cars => "cars",
            Style::Beach => "beach ocean sea",
            Style::Mountains => "mountains",
            Style::Amoled => "black dark amoled",
            Style::Flowers => "flowers",
            Style::Architecture => "architecture building",
            Style::Tech => "technology",
        }
    }
}

/// Ajuste do papel de parede ao aplicar: preencher corta a imagem
/// para cobrir a tela; ajustar mostra a imagem inteira; centralizar
/// usa o tamanho original no centro; estender espalha pelos monitores.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ApplyFit {
    Fill,
    Fit,
    Center,
    Span,
}

impl ApplyFit {
    pub fn label(&self) -> &'static str {
        match self {
            ApplyFit::Fill => "Preencher",
            ApplyFit::Fit => "Ajustar",
            ApplyFit::Center => "Centralizar",
            ApplyFit::Span => "Estender",
        }
    }

    pub fn desc(&self) -> &'static str {
        match self {
            ApplyFit::Fill => "Corta a imagem para cobrir a tela inteira.",
            ApplyFit::Fit => "Mostra a imagem inteira, com bordas se preciso.",
            ApplyFit::Center => "Imagem no tamanho original, no centro da tela.",
            ApplyFit::Span => "Espalha a imagem por todos os monitores.",
        }
    }

    pub fn all() -> &'static [ApplyFit] {
        &[ApplyFit::Fill, ApplyFit::Fit, ApplyFit::Center, ApplyFit::Span]
    }
}

impl Default for ApplyFit {
    fn default() -> Self {
        ApplyFit::Fill
    }
}

/// Configurações persistidas em JSON (`~/.config/vistara-muralis/settings.json`).
/// `#[serde(default)]` faz arquivos antigos (sem os campos da troca
/// diária) carregarem com os valores padrão, sem perder o resto.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub download_dir: String,
    /// true = OLED puro (#000000); false = fundo escuro #0B0B0F.
    pub oled_pure: bool,
    /// Ajuste usado ao aplicar o papel de parede.
    pub apply_fit: ApplyFit,
    pub enabled_sources: Vec<SourceKind>,
    /// Troca automática diária de wallpaper (Bing / NASA).
    pub daily_enabled: bool,
    pub daily_source: DailySource,
    /// Chave da API da NASA; padrão DEMO_KEY (gratuita, limitada a
    /// 30 req/hora — crie a sua em https://api.nasa.gov).
    pub nasa_api_key: String,
    /// Ícone na bandeja do sistema (padrão ligado).
    #[serde(default = "default_true")]
    pub tray_enabled: bool,
    /// Fechar a janela minimiza para a bandeja em vez de encerrar (padrão ligado).
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
    /// Iniciar o app com o sistema (padrão desligado).
    pub start_with_system: bool,
}

/// Remove de um settings.json antigo as entradas que não existem mais:
/// fontes removidas em `enabled_sources` e `daily_source` antiga.
/// Devolve o JSON limpo; se nenhuma fonte válida restar, usa todas.
fn sanitize_settings_json(mut v: serde_json::Value) -> serde_json::Value {
    if let Some(obj) = v.as_object_mut() {
        if let Some(srcs) = obj.get_mut("enabled_sources").and_then(|s| s.as_array_mut()) {
            srcs.retain(|s| serde_json::from_value::<SourceKind>(s.clone()).is_ok());
            if srcs.is_empty() {
                *srcs = SourceKind::all()
                    .iter()
                    .map(|k| serde_json::to_value(k).unwrap_or(serde_json::Value::Null))
                    .collect();
            }
        }
        if let Some(ds) = obj.get("daily_source") {
            if serde_json::from_value::<DailySource>(ds.clone()).is_err() {
                obj.remove("daily_source");
            }
        }
    }
    v
}

/// Padrão `true` para campos booleanos novos (o `#[serde(default)]` do
/// struct usaria `false` sem isso, e quebraria o comportamento de quem
/// já tem um settings.json antigo sem esses campos).
fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        let dl = default_download_dir().to_string_lossy().to_string();
        Self {
            download_dir: dl,
            oled_pure: true,
            apply_fit: ApplyFit::Fill,
            enabled_sources: SourceKind::all().to_vec(),
            daily_enabled: false,
            daily_source: DailySource::Alternate,
            nasa_api_key: "DEMO_KEY".into(),
            tray_enabled: true,
            minimize_to_tray: true,
            start_with_system: false,
        }
    }
}

impl Settings {
    pub fn path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("vistara-muralis").join("settings.json")
    }

    pub fn load() -> Settings {
        let p = Self::path();
        if let Ok(text) = std::fs::read_to_string(&p) {
            if let Ok(s) = serde_json::from_str::<Settings>(&text) {
                return s;
            }
            // Migração: settings.json de versões antigas pode listar
            // fontes removidas (Reddit/Openverse/Unsplash/Pexels) em
            // enabled_sources ou uma daily_source antiga — a variante
            // desconhecida quebra o parse inteiro. Remove só as
            // entradas inválidas e mantém o resto.
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Ok(s) = serde_json::from_value::<Settings>(sanitize_settings_json(v)) {
                    s.save();
                    return s;
                }
            }
        }
        Settings::default()
    }

    pub fn save(&self) {
        let p = Self::path();
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(&p, text);
        }
    }

    pub fn source_enabled(&self, kind: SourceKind) -> bool {
        self.enabled_sources.contains(&kind)
    }

    pub fn set_source_enabled(&mut self, kind: SourceKind, enabled: bool) {
        if enabled {
            if !self.enabled_sources.contains(&kind) {
                self.enabled_sources.push(kind);
            }
        } else {
            self.enabled_sources.retain(|k| *k != kind);
        }
    }
}

/// Pasta padrão de download: ~/Pictures/Vistara Muralis (Windows: Pictures\Vistara Muralis).
pub fn default_download_dir() -> PathBuf {
    let base = dirs::picture_dir().unwrap_or_else(|| {
        dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
    });
    base.join("Vistara Muralis")
}

/// Pasta de cache de miniaturas: ~/.cache/vistara-muralis/thumbs
/// (Windows: %LOCALAPPDATA%\vistara-muralis\thumbs via dirs::cache_dir).
pub fn thumb_cache_dir() -> PathBuf {
    let base = dirs::cache_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("vistara-muralis").join("thumbs")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_keeps_valid_sources_and_drops_removed_ones() {
        let old = serde_json::json!({
            "download_dir": "/tmp",
            "oled_pure": true,
            "enabled_sources": ["Wallhaven", "Reddit", "Openverse", "Bing"],
            "daily_source": "Alternate",
            "nasa_api_key": "DEMO_KEY"
        });
        let clean = sanitize_settings_json(old);
        let s: Settings = serde_json::from_value(clean).expect("sanitized settings parse");
        assert_eq!(s.enabled_sources, vec![SourceKind::Wallhaven, SourceKind::Bing]);
        assert_eq!(s.daily_source, DailySource::Alternate);
    }

    #[test]
    fn sanitize_empty_sources_falls_back_to_all() {
        let old = serde_json::json!({
            "enabled_sources": ["Reddit", "Pexels"],
            "daily_source": "Reddit"
        });
        let clean = sanitize_settings_json(old);
        let s: Settings = serde_json::from_value(clean).expect("sanitized settings parse");
        assert_eq!(s.enabled_sources, SourceKind::all().to_vec());
        assert_eq!(s.daily_source, DailySource::Alternate);
    }
}

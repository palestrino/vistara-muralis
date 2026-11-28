//! Modelos de dados do Vistara Muralis: item de wallpaper, fontes, estilos e configurações.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Fonte de wallpapers.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum SourceKind {
    Wallhaven,
    Reddit,
    Openverse,
    Unsplash,
    Pexels,
    Bing,
    Nasa,
}

impl SourceKind {
    pub fn label(&self) -> &'static str {
        match self {
            SourceKind::Wallhaven => "Wallhaven",
            SourceKind::Reddit => "Reddit",
            SourceKind::Openverse => "Openverse",
            SourceKind::Unsplash => "Unsplash",
            SourceKind::Pexels => "Pexels",
            SourceKind::Bing => "Bing do dia",
            SourceKind::Nasa => "NASA APOD",
        }
    }

    /// true quando a fonte só funciona com API key configurada.
    /// Bing não precisa de chave; a NASA funciona com a DEMO_KEY
    /// (limitada) e aceita chave própria em Configurações.
    pub fn needs_key(&self) -> bool {
        matches!(self, SourceKind::Unsplash | SourceKind::Pexels)
    }

    pub fn all() -> &'static [SourceKind] {
        &[
            SourceKind::Wallhaven,
            SourceKind::Reddit,
            SourceKind::Openverse,
            SourceKind::Unsplash,
            SourceKind::Pexels,
            SourceKind::Bing,
            SourceKind::Nasa,
        ]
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

    /// Termo de busca genérico (Wallhaven q=, Openverse q=, Unsplash, Pexels).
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

    /// Subreddit sugerido para o estilo (usado na aba Reddit / fonte Reddit).
    pub fn reddit_sub(&self) -> &'static str {
        match self {
            Style::All => "wallpapers",
            Style::Nature => "EarthPorn",
            Style::City => "CityPorn",
            Style::Abstract => "wallpapers",
            Style::Space => "spaceporn",
            Style::Minimal => "MinimalWallpaper",
            Style::Anime => "Animewallpaper",
            Style::Animals => "AnimalPorn",
            Style::Cars => "carporn",
            Style::Beach => "BeachPorn",
            Style::Mountains => "EarthPorn",
            Style::Amoled => "amoledbackgrounds",
            Style::Flowers => "BotanicalPorn",
            Style::Architecture => "ArchitecturePorn",
            Style::Tech => "wallpapers",
        }
    }
}

/// Configurações persistidas em JSON (`~/.config/vistara-muralis/settings.json`).
/// `#[serde(default)]` faz arquivos antigos (sem os campos da troca
/// diária) carregarem com os valores padrão, sem perder o resto.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub download_dir: String,
    pub unsplash_key: String,
    pub pexels_key: String,
    /// true = OLED puro (#000000); false = dark #121212.
    pub oled_pure: bool,
    pub subreddits: Vec<String>,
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
            unsplash_key: String::new(),
            pexels_key: String::new(),
            oled_pure: true,
            subreddits: vec![
                "wallpapers".into(),
                "wallpaper".into(),
                "EarthPorn".into(),
                "Animewallpaper".into(),
                "MobileWallpaper".into(),
                "amoledbackgrounds".into(),
                "DesktopWallpaper".into(),
                "wallpapers4k".into(),
            ],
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

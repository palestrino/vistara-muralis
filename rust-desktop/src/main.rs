//! Vistara Muralis — aplicativo desktop (Windows e Linux) para baixar e aplicar
//! wallpapers em alta qualidade, com tema dark OLED.
//!
//! UI em pt-BR. Fontes: Wallhaven, Reddit, Openverse, Unsplash e Pexels.
//! O sistema visual vive em `theme.rs` (paleta OLED, cards, selos, toggle).

// No Windows, o app em release não abre a janela do terminal junto
// (só a janela do app). Em debug o terminal continua aparecendo, para
// ver os logs. No Linux este atributo é ignorado.
#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod apply;
mod cache;
mod daily;
mod favorites;
mod models;
mod quality;
mod sources;
mod theme;
mod tray;

use models::{DailySource, Settings, SourceKind, Style, WallpaperItem};
use quality::DeviceInfo;
use sources::RedditSort;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tab {
    Browse,
    Reddit,
    Favorites,
    Settings,
}

impl Tab {
    fn label(&self) -> &'static str {
        match self {
            Tab::Browse => "Explorar",
            Tab::Reddit => "Reddit",
            Tab::Favorites => "Favoritos",
            Tab::Settings => "Configurações",
        }
    }
}

/// Qual busca o botão "Tentar novamente" deve repetir.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RetryKind {
    Browse,
    Reddit,
    None,
}

enum Msg {
    SearchDone {
        items: Vec<WallpaperItem>,
        errors: Vec<String>,
    },
    ThumbDone {
        key: String,
        bytes: Vec<u8>,
    },
    FullDone {
        key: String,
        bytes: Vec<u8>,
    },
    JobDone {
        label: String,
        path: Option<PathBuf>,
        applied_via: Option<String>,
        error: Option<String>,
    },
    DailyDone {
        message: String,
        applied: bool,
    },
}

struct App {
    settings: Settings,
    favorites: Vec<WallpaperItem>,
    tab: Tab,
    items: Vec<WallpaperItem>,
    search_text: String,
    style: Style,
    source_filter: Option<SourceKind>,
    reddit_sub: String,
    reddit_sort: RedditSort,
    reddit_query: String,
    new_subreddit: String,
    selected: Option<WallpaperItem>,
    show_detail: bool,
    textures: HashMap<String, egui::TextureHandle>,
    pending_thumbs: HashSet<String>,
    pending_full: HashSet<String>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    log: Vec<String>,
    status: String,
    searching: bool,
    last_error: Option<String>,
    last_was_reddit: bool,
    device: DeviceInfo,
    daily_state: daily::DailyState,
    daily_busy: bool,
    last_daily_check: Instant,
    /// Ícone da bandeja (None quando desligado ou sem suporte no ambiente).
    tray: Option<tray::Tray>,
    /// true quando o "Sair" da bandeja foi clicado: o fechar da janela
    /// pode encerrar de verdade, sem minimizar para a bandeja.
    really_quit: bool,
    /// Última mensagem do autostart (para mostrar em Configurações).
    tray_status: String,
    /// Última mensagem do lançador do menu de aplicativos (Linux).
    #[cfg(target_os = "linux")]
    launcher_status: String,
    /// Pedido de "Minimizar para a bandeja agora" (botão em Configurações).
    minimize_now: bool,
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        let (tx, rx) = channel();
        let settings = Settings::load();
        let favorites = favorites::load();
        let device = DeviceInfo::detect(&cc.egui_ctx);
        // Ícone da bandeja, se ativado. Se a criação falhar (ambiente
        // sem suporte a bandeja), o app segue normal, só sem o ícone.
        let tray = if settings.tray_enabled {
            tray::create()
        } else {
            None
        };
        let start_minimized = std::env::args().any(|a| a == "--minimized");
        if start_minimized && tray.is_none() {
            // Sem bandeja não há como reabrir a janela: mostra mesmo assim.
            cc.egui_ctx
                .send_viewport_cmd(egui::ViewportCommand::Visible(true));
        }
        let tray_status = if settings.tray_enabled && tray.is_none() {
            "Bandeja: não foi possível criar o ícone neste ambiente.".into()
        } else if settings.tray_enabled {
            "Bandeja: ícone ativo.".into()
        } else {
            "Bandeja: desligada em Configurações.".into()
        };
        #[cfg(target_os = "linux")]
        let launcher_status = if tray::launcher_installed() {
            "Lançador instalado no menu de aplicativos.".into()
        } else {
            "O Vistara Muralis ainda não está no menu de aplicativos.".into()
        };
        let mut app = App {
            reddit_sub: settings.subreddits.first().cloned().unwrap_or_else(|| "wallpapers".into()),
            settings,
            favorites,
            tab: Tab::Browse,
            items: Vec::new(),
            search_text: String::new(),
            style: Style::All,
            source_filter: None,
            reddit_sort: RedditSort::Hot,
            reddit_query: String::new(),
            new_subreddit: String::new(),
            selected: None,
            show_detail: false,
            textures: HashMap::new(),
            pending_thumbs: HashSet::new(),
            pending_full: HashSet::new(),
            tx,
            rx,
            log: vec!["Vistara Muralis iniciado.".into()],
            status: "Buscando wallpapers populares…".into(),
            searching: true,
            last_error: None,
            last_was_reddit: false,
            device,
            daily_state: daily::DailyState::load(),
            daily_busy: false,
            last_daily_check: Instant::now(),
            tray,
            really_quit: false,
            tray_status,
            #[cfg(target_os = "linux")]
            launcher_status,
            minimize_now: false,
        };
        app.start_search();
        // Verificação da troca diária na abertura (em thread, sem travar a UI).
        app.spawn_daily_check(false);
        app
    }

    /// (Re)cria ou remove o ícone da bandeja conforme `tray_enabled`.
    fn apply_tray_setting(&mut self) {
        if self.settings.tray_enabled {
            if self.tray.is_none() {
                match tray::create() {
                    Some(t) => {
                        self.tray = Some(t);
                        self.tray_status = "Bandeja: ícone ativo.".into();
                        self.log("Ícone da bandeja ativado.".to_string());
                    }
                    None => {
                        self.tray_status =
                            "Bandeja: não foi possível criar o ícone neste ambiente.".into();
                        self.log("Falha ao criar o ícone da bandeja.".to_string());
                    }
                }
            }
        } else {
            self.tray = None;
            self.tray_status = "Bandeja: desligada em Configurações.".into();
            self.log("Ícone da bandeja desativado.".to_string());
        }
    }

    /// Mostra a janela (usado pelo clique no ícone e pelo menu "Abrir").
    fn show_window(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    /// Lê os eventos da bandeja: clique no ícone e itens do menu.
    fn poll_tray(&mut self, ctx: &egui::Context) {
        if self.tray.is_none() {
            return;
        }
        // Clique no ícone: botão esquerdo (ao soltar) ou duplo abre a janela.
        while let Ok(event) = tray_icon::TrayIconEvent::receiver().try_recv() {
            use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};
            match event {
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
                | TrayIconEvent::DoubleClick { .. } => self.show_window(ctx),
                _ => {}
            }
        }
        // Itens do menu da bandeja.
        while let Ok(event) = tray_icon::menu::MenuEvent::receiver().try_recv() {
            match event.id.as_ref() {
                tray::MENU_OPEN => self.show_window(ctx),
                tray::MENU_DAILY => {
                    self.settings.save();
                    self.spawn_daily_check(true);
                }
                tray::MENU_QUIT => {
                    self.really_quit = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                _ => {}
            }
        }
    }

    /// Dispara a verificação/aplicação da troca diária em segundo plano.
    /// `force` = botão "Aplicar o de hoje agora" (aplica mesmo que já
    /// tenha sido aplicada hoje).
    fn spawn_daily_check(&mut self, force: bool) {
        if self.daily_busy {
            return;
        }
        self.daily_busy = true;
        let tx = self.tx.clone();
        let settings = self.settings.clone();
        std::thread::spawn(move || {
            let mut state = daily::DailyState::load();
            let outcome = if force {
                daily::apply_today_now(&settings, &mut state)
            } else {
                daily::maybe_apply_daily(&settings, &mut state)
            };
            let _ = tx.send(Msg::DailyDone {
                message: outcome.message,
                applied: outcome.applied,
            });
        });
    }

    fn log(&mut self, msg: impl Into<String>) {
        self.log.push(msg.into());
        if self.log.len() > 200 {
            self.log.drain(..self.log.len() - 200);
        }
    }

    fn save_settings(&mut self) {
        self.settings.save();
        // Aplica o autostart conforme o toggle (idempotente: liga ou
        // remove a entrada/arquivo conforme o valor atual).
        match tray::set_autostart(self.settings.start_with_system) {
            Ok(msg) => {
                self.tray_status = msg.clone();
                self.log(msg);
            }
            Err(e) => {
                self.tray_status = format!("Autostart: falhou — {e}");
                self.log(format!("Autostart: ERRO — {e}"));
            }
        }
        self.status = "✓ Configurações salvas.".into();
        self.log("Configurações salvas.".to_string());
    }

    // ------------------------------------------------------------ buscas ---

    fn start_search(&mut self) {
        self.searching = true;
        self.last_error = None;
        self.last_was_reddit = false;
        self.status = "Buscando wallpapers…".into();
        let tx = self.tx.clone();
        let settings = self.settings.clone();
        let query = self.search_text.clone();
        let style = self.style;
        let source = self.source_filter;
        std::thread::spawn(move || {
            let (items, errors) = match source {
                Some(kind) => match sources::search_source(kind, &query, style, &settings, style.reddit_sub()) {
                    Ok(items) => (items, Vec::new()),
                    Err(e) => (Vec::new(), vec![format!("{}: {e}", kind.label())]),
                },
                None => sources::search_all(&query, style, &settings),
            };
            let _ = tx.send(Msg::SearchDone { items, errors });
        });
    }

    fn start_reddit_search(&mut self) {
        self.searching = true;
        self.last_error = None;
        self.last_was_reddit = true;
        self.status = format!("Buscando r/{}…", self.reddit_sub);
        let tx = self.tx.clone();
        let sub = self.reddit_sub.clone();
        let sort = self.reddit_sort;
        let query = self.reddit_query.clone();
        std::thread::spawn(move || {
            let (items, errors) = match sources::fetch_reddit(&sub, sort, &query) {
                Ok(items) => (items, Vec::new()),
                Err(e) => (Vec::new(), vec![format!("Reddit r/{sub}: {e}")]),
            };
            let _ = tx.send(Msg::SearchDone { items, errors });
        });
    }

    fn retry_last_search(&mut self) {
        if self.last_was_reddit {
            self.start_reddit_search();
        } else {
            self.start_search();
        }
    }

    // ---------------------------------------------------------- miniaturas ---

    fn request_thumb(&mut self, url: &str) {
        if self.textures.contains_key(url) || self.pending_thumbs.contains(url) {
            return;
        }
        self.pending_thumbs.insert(url.to_string());
        let tx = self.tx.clone();
        let url = url.to_string();
        std::thread::spawn(move || {
            if let Ok(bytes) = sources::fetch_thumb_bytes(&url) {
                let _ = tx.send(Msg::ThumbDone { key: url, bytes });
            }
        });
    }

    fn request_full(&mut self, item: &WallpaperItem) {
        let key = format!("full:{}", item.id);
        if self.textures.contains_key(&key) || self.pending_full.contains(&key) {
            return;
        }
        self.pending_full.insert(key.clone());
        let tx = self.tx.clone();
        let url = item.full_url.clone();
        std::thread::spawn(move || {
            if let Ok(bytes) = sources::fetch_thumb_bytes(&url) {
                let _ = tx.send(Msg::FullDone { key, bytes });
            }
        });
    }

    fn decode_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<egui::TextureHandle> {
        let img = image::load_from_memory(bytes).ok()?;
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        let color = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
        Some(ctx.load_texture(name, color, egui::TextureOptions::default()))
    }

    // ------------------------------------------------------ baixar/aplicar ---

    /// Baixa (e opcionalmente aplica) em thread, para não travar a UI.
    fn run_job(&mut self, item: WallpaperItem, apply_after: bool) {
        let tx = self.tx.clone();
        let dir = PathBuf::from(self.settings.download_dir.clone());
        let label = if apply_after {
            format!("Aplicando {}", item.display_title())
        } else {
            format!("Baixando {}", item.display_title())
        };
        self.status = label.clone();
        std::thread::spawn(move || {
            let result = (|| -> Result<(PathBuf, Option<String>), String> {
                let path = sources::download_full(&item, &dir)?;
                if apply_after {
                    let via = apply::apply_wallpaper(&path)?;
                    Ok((path, Some(via)))
                } else {
                    Ok((path, None))
                }
            })();
            match result {
                Ok((path, applied_via)) => {
                    let _ = tx.send(Msg::JobDone {
                        label,
                        path: Some(path),
                        applied_via,
                        error: None,
                    });
                }
                Err(e) => {
                    let _ = tx.send(Msg::JobDone {
                        label,
                        path: None,
                        applied_via: None,
                        error: Some(e),
                    });
                }
            }
        });
    }

    // ------------------------------------------------------------- mensagens ---

    fn drain_messages(&mut self, ctx: &egui::Context) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::SearchDone { items, errors } => {
                    self.searching = false;
                    self.items = items;
                    self.last_error = if errors.is_empty() {
                        None
                    } else {
                        Some(errors.join(" "))
                    };
                    if self.items.is_empty() && !errors.is_empty() {
                        self.status = "Não foi possível carregar os wallpapers.".into();
                    } else if self.items.is_empty() {
                        self.status = "Nenhum wallpaper encontrado.".into();
                    } else {
                        self.status = format!("{} wallpaper(s) encontrado(s).", self.items.len());
                    }
                    if let Some(e) = &self.last_error {
                        self.log(e.clone());
                    }
                }
                Msg::ThumbDone { key, bytes } => {
                    self.pending_thumbs.remove(&key);
                    if let Some(tex) = Self::decode_texture(ctx, &key, &bytes) {
                        self.textures.insert(key, tex);
                    }
                }
                Msg::FullDone { key, bytes } => {
                    self.pending_full.remove(&key);
                    if let Some(tex) = Self::decode_texture(ctx, &key, &bytes) {
                        self.textures.insert(key, tex);
                    }
                }
                Msg::JobDone { label, path, applied_via, error } => {
                    match (path, applied_via, error) {
                        (_, Some(via), _) => {
                            self.status = format!("✓ Wallpaper aplicado ({via}).");
                            self.log(format!("{label}: aplicado via {via}."));
                        }
                        (Some(p), None, _) => {
                            self.status = format!("✓ Baixado em {}.", p.display());
                            self.log(format!("{label}: salvo em {}.", p.display()));
                        }
                        (_, _, Some(e)) => {
                            self.status = format!("Falhou: {e}");
                            self.log(format!("{label}: ERRO — {e}"));
                        }
                        _ => {}
                    }
                }
                Msg::DailyDone { message, applied } => {
                    self.daily_busy = false;
                    // O estado foi atualizado pela thread em disco.
                    self.daily_state = daily::DailyState::load();
                    self.log(format!("Troca diária: {message}"));
                    if applied {
                        self.status = message.clone();
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------------- UI ---

    /// Um card da grade, igual ao mockup: só a imagem 16:9, com o selo
    /// da fonte (topo-esquerda), o selo da resolução (base-esquerda) e o
    /// coração de favorito (topo-direita) pintados SOBRE a imagem.
    /// Clicar na imagem seleciona o item (borda violeta) e abre o detalhe.
    fn show_card(&mut self, ui: &mut egui::Ui, item: &WallpaperItem, img_w: f32, img_h: f32) {
        let selected = self
            .selected
            .as_ref()
            .map(|s| s.id == item.id)
            .unwrap_or(false);
        let mut frame = theme::card_frame();
        if selected {
            frame = frame.stroke(egui::Stroke::new(2.0_f32, theme::ACCENT));
        }
        // Hover: a borda violeta é pintada por cima depois do frame,
        // usando o `Response` do frame (que tem `Sense::hover`).
        let inner = frame.show(ui, |ui| {
            // CORREÇÃO DO BUG DO PRINT: o conteúdo do card é sempre
            // vertical, mesmo quando o card é criado dentro de um
            // `ui.horizontal()` da grade — sem isso a imagem, o título e
            // os botões ficavam lado a lado, um card largo por linha.
            ui.vertical(|ui| {
                ui.set_width(img_w);
                let tex = self.textures.get(&item.thumb_url).cloned();
                match tex {
                    Some(tex) => {
                        let img = egui::Image::new(&tex)
                            .fit_to_exact_size(egui::vec2(img_w, img_h))
                            .rounding(egui::Rounding::same(12.0));
                        let resp = ui.add_sized(
                            egui::vec2(img_w, img_h),
                            egui::ImageButton::new(img),
                        );
                        if resp.clicked() {
                            self.selected = Some(item.clone());
                            self.show_detail = true;
                            self.request_full(item);
                        }
                        // Selos sobre a imagem: fonte (topo) e resolução (base).
                        let rect = resp.rect;
                        theme::paint_badge(
                            ui,
                            rect.min + egui::vec2(8.0, 8.0),
                            &item.source_label,
                            egui::Color32::from_black_alpha(170),
                        );
                        let covers = quality::covers(item, &self.device);
                        let res_bg = if item.width == 0 {
                            egui::Color32::from_black_alpha(170)
                        } else if covers {
                            egui::Color32::from_rgba_unmultiplied(0x16, 0x65, 0x2D, 210)
                        } else {
                            egui::Color32::from_black_alpha(170)
                        };
                        theme::paint_badge(
                            ui,
                            egui::pos2(rect.min.x + 8.0, rect.max.y - 28.0),
                            &item.resolution(),
                            res_bg,
                        );
                        // Coração de favorito SOBRE a imagem (topo-direita):
                        // círculo escuro semi-transparente, clicável, sem
                        // abrir o detalhe.
                        let fav = favorites::is_favorite(&self.favorites, item);
                        let heart_rect = egui::Rect::from_min_size(
                            egui::pos2(rect.max.x - 40.0, rect.min.y + 8.0),
                            egui::vec2(32.0, 32.0),
                        );
                        let heart = ui.put(
                            heart_rect,
                            egui::Button::new(
                                egui::RichText::new(if fav { "♥" } else { "♡" })
                                    .size(16.0)
                                    .color(if fav {
                                        theme::ERROR
                                    } else {
                                        theme::TEXT
                                    }),
                            )
                            .fill(egui::Color32::from_black_alpha(170))
                            .rounding(egui::Rounding::same(16.0)),
                        );
                        if heart.clicked() {
                            favorites::toggle(&mut self.favorites, item);
                        }
                    }
                    None => {
                        self.request_thumb(&item.thumb_url);
                        theme::loading_rect(ui, egui::vec2(img_w, img_h));
                    }
                }
            });
        });
        // Hover no card: borda violeta de 1,5 px; o selecionado já tem
        // a borda violeta de 2 px e não muda.
        if !selected && inner.response.hovered() {
            ui.painter().rect_stroke(
                inner.response.rect,
                egui::Rounding::same(14.0),
                egui::Stroke::new(1.5_f32, theme::ACCENT),
            );
        }
    }

    /// Grade de cards com estados de carregamento, vazio e erro.
    /// `bottom_reserve` é a altura reservada abaixo da grade para o
    /// botão "Aplicar como papel de parede" (Explorar/Favoritos); 0
    /// quando não há botão abaixo (Reddit).
    fn show_grid(
        &mut self,
        ui: &mut egui::Ui,
        items: Vec<WallpaperItem>,
        empty_icon: &str,
        empty_title: &str,
        empty_hint: &str,
        retry: RetryKind,
        bottom_reserve: f32,
    ) {
        // Carregando: grade de placeholders escuros + texto.
        if self.searching && items.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(24.0);
                ui.spinner();
                ui.add_space(8.0);
                ui.label(egui::RichText::new("Buscando wallpapers…").strong());
                ui.label(
                    egui::RichText::new("Isso pode levar alguns segundos.")
                        .small()
                        .color(theme::MUTED),
                );
            });
            let avail = ui.available_width();
            let gap = 16.0;
            // Cards com largura máxima: numa janela larga eles ficavam
            // altos demais e a primeira fileira (com o selo da resolução)
            // não cabia na tela — ver print 2026-11-17.
            let card_w = ((avail - gap) / 2.0).floor().min(520.0).max(200.0);
            let row_pad = ((avail - (card_w * 2.0 + gap)) / 2.0).max(0.0);
            let img_w = card_w - 20.0;
            let img_h = img_w * 9.0 / 16.0;
            ui.add_space(12.0);
            let max_h = (ui.available_height() - bottom_reserve).max(120.0);
            egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
                for _ in 0..2 {
                    ui.horizontal(|ui| {
                        if row_pad > 0.0 {
                            ui.add_space(row_pad);
                        }
                        for j in 0..2 {
                            if j > 0 {
                                ui.add_space(gap);
                            }
                            theme::loading_rect(ui, egui::vec2(img_w, img_h));
                        }
                    });
                    ui.add_space(gap);
                }
            });
            return;
        }
        // Erro: mensagem legível + retry.
        if items.is_empty() {
            if let Some(err) = self.last_error.clone() {
                if theme::error_state(
                    ui,
                    "Não foi possível carregar os wallpapers",
                    &format!("{err}\nVerifique a conexão e tente de novo."),
                ) && retry != RetryKind::None
                {
                    self.retry_last_search();
                }
                return;
            }
            // Vazio: ícone, texto e retry.
            theme::empty_state(ui, empty_icon, empty_title, empty_hint);
            if retry != RetryKind::None {
                ui.vertical_centered(|ui| {
                    if theme::primary_button(ui, "↻  Tentar novamente").clicked() {
                        self.retry_last_search();
                    }
                });
            }
            return;
        }

        let avail = ui.available_width();
        let gap = 16.0;
        // Cards com largura máxima (ver comentário no estado de
        // carregamento): sem o teto, a primeira fileira não cabia na
        // tela e o selo da resolução ficava escondido abaixo da dobra.
        let card_w = ((avail - gap) / 2.0).floor().min(520.0).max(200.0);
        let row_pad = ((avail - (card_w * 2.0 + gap)) / 2.0).max(0.0);
        let img_w = card_w - 20.0;
        let img_h = img_w * 9.0 / 16.0;
        // A grade não ocupa a altura toda: reserva espaço para o botão
        // "Aplicar como papel de parede" abaixo dela (Explorar/Favoritos).
        let max_h = (ui.available_height() - bottom_reserve).max(120.0);
        egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
            for chunk in items.chunks(2) {
                ui.horizontal(|ui| {
                    if row_pad > 0.0 {
                        ui.add_space(row_pad);
                    }
                    for (j, item) in chunk.iter().enumerate() {
                        if j > 0 {
                            ui.add_space(gap);
                        }
                        self.show_card(ui, item, img_w, img_h);
                    }
                });
                ui.add_space(gap);
            }
        });
    }

    /// Botão grande "Aplicar como papel de parede" no fim da aba
    /// (Explorar e Favoritos, igual ao mockup): aplica o item
    /// selecionado, ou o primeiro da grade quando nada está
    /// selecionado; desabilitado com a grade vazia.
    fn show_apply_bar(&mut self, ui: &mut egui::Ui, items: &[WallpaperItem]) {
        ui.add_space(8.0);
        let target = self
            .selected
            .clone()
            .or_else(|| items.first().cloned());
        ui.vertical_centered(|ui| {
            let w = (ui.available_width() - 32.0).min(560.0).max(220.0);
            let btn = ui.add_enabled(
                target.is_some(),
                egui::Button::new(
                    egui::RichText::new("🖼  Aplicar como papel de parede")
                        .size(17.0)
                        .strong()
                        .color(theme::TEXT),
                )
                .fill(theme::ACCENT)
                .rounding(egui::Rounding::same(24.0))
                .min_size(egui::vec2(w, 48.0)),
            );
            if btn.clicked() {
                if let Some(item) = target {
                    self.run_job(item, true);
                }
            }
        });
    }

    fn show_browse(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Fonte:").strong());
            let current = match self.source_filter {
                None => "Todas as fontes".to_string(),
                Some(k) => k.label().to_string(),
            };
            egui::ComboBox::from_id_salt("source_filter")
                .selected_text(current)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.source_filter, None, "Todas as fontes");
                    for kind in SourceKind::all() {
                        ui.selectable_value(&mut self.source_filter, Some(*kind), kind.label());
                    }
                });
            if ui.button("⚙ Gerenciar fontes").clicked() {
                self.tab = Tab::Settings;
            }
            if ui.button("↻ Recarregar").clicked() {
                self.start_search();
            }
        });
        ui.add_space(2.0);
        // Estilos como pílulas (mockup): a selecionada com fundo violeta,
        // as outras só com contorno escuro.
        ui.horizontal_wrapped(|ui| {
            for style in Style::all() {
                let selected = self.style == *style;
                let mut chip_text = egui::RichText::new(style.label())
                    .size(13.0)
                    .color(if selected { theme::TEXT } else { theme::MUTED });
                if selected {
                    chip_text = chip_text.strong();
                }
                let chip = egui::Button::new(chip_text)
                .fill(if selected {
                    theme::ACCENT
                } else {
                    egui::Color32::TRANSPARENT
                })
                .stroke(egui::Stroke::new(
                    1.0_f32,
                    if selected { theme::ACCENT } else { theme::BORDER },
                ))
                .rounding(egui::Rounding::same(16.0))
                .min_size(egui::vec2(0.0, 28.0));
                if ui.add(chip).clicked() {
                    self.style = *style;
                    self.start_search();
                }
            }
        });
        ui.add_space(4.0);
        ui.separator();
        let items = self.items.clone();
        self.show_grid(
            ui,
            items.clone(),
            "🔍",
            "Nenhum wallpaper por aqui",
            "Tente outra busca, outro estilo ou outra fonte — ou recarregue.",
            RetryKind::Browse,
            68.0,
        );
        self.show_apply_bar(ui, &items);
    }

    /// Cartões de fontes (antes era a aba "Fontes", agora é uma seção
    /// de Configurações — a navegação ficou com 4 abas).
    fn show_sources_section(&mut self, ui: &mut egui::Ui) {
        ui.label("Wallhaven, Reddit, Openverse e Bing funcionam sem chave. Unsplash e Pexels precisam de API key (grátis) — configure na seção abaixo. A NASA funciona com a DEMO_KEY, mas a chave própria é recomendada.");
        ui.add_space(8.0);
        let descriptions: [(SourceKind, &str, &str); 7] = [
            (SourceKind::Wallhaven, "API pública, sem chave.", "wallhaven.cc/api/v1/search"),
            (SourceKind::Reddit, "JSON público dos subreddits, sem login.", "reddit.com/r/<sub>/hot.json"),
            (SourceKind::Openverse, "Imagens com licença aberta, sem chave.", "api.openverse.org/v1/images/"),
            (SourceKind::Unsplash, "Precisa de Access Key (grátis em unsplash.com/developers).", "api.unsplash.com"),
            (SourceKind::Pexels, "Precisa de API key (grátis em pexels.com/api).", "api.pexels.com"),
            (SourceKind::Bing, "Imagem do dia do Bing, sem chave (últimos 8 dias).", "bing.com/HPImageArchive.aspx"),
            (SourceKind::Nasa, "Foto astronômica do dia (APOD). DEMO_KEY por padrão; chave própria recomendada.", "api.nasa.gov/planetary/apod"),
        ];
        for (kind, desc, endpoint) in descriptions {
            theme::card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let mut enabled = self.settings.source_enabled(kind);
                    if ui.checkbox(&mut enabled, kind.label()).changed() {
                        self.settings.set_source_enabled(kind, enabled);
                        self.settings.save();
                    }
                    if kind.needs_key() {
                        let has_key = match kind {
                            SourceKind::Unsplash => !self.settings.unsplash_key.trim().is_empty(),
                            _ => !self.settings.pexels_key.trim().is_empty(),
                        };
                        if has_key {
                            ui.label(
                                egui::RichText::new("✓ chave configurada").color(theme::SUCCESS),
                            );
                        } else {
                            ui.label(
                                egui::RichText::new("⚠ sem API key — fonte desabilitada até configurar")
                                    .color(theme::WARN),
                            );
                        }
                    } else {
                        ui.label(
                            egui::RichText::new("✓ sem chave").color(theme::SUCCESS),
                        );
                    }
                });
                ui.label(egui::RichText::new(desc).small().color(theme::MUTED));
                ui.label(
                    egui::RichText::new(format!("Endpoint: {endpoint}"))
                        .small()
                        .color(theme::MUTED),
                );
                ui.add_space(4.0);
                if ui.small_button(format!("Buscar só em {}", kind.label())).clicked() {
                    self.source_filter = Some(kind);
                    self.tab = Tab::Browse;
                    self.start_search();
                }
            });
            ui.add_space(8.0);
        }
    }

    fn show_reddit(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        theme::heading(ui, "Wallpapers do Reddit");
        theme::muted(
            ui,
            "Posts só com imagem (jpg/png/webp) de subreddits de wallpapers. Clique num post para ver a prévia em alta e aplicar.",
        );
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Subreddit:").strong());
            egui::ComboBox::from_id_salt("reddit_sub")
                .selected_text(format!("r/{}", self.reddit_sub))
                .show_ui(ui, |ui| {
                    for sub in self.settings.subreddits.clone() {
                        ui.selectable_value(&mut self.reddit_sub, sub.clone(), format!("r/{sub}"));
                    }
                });
            ui.label(egui::RichText::new("Ordem:").strong());
            for sort in RedditSort::all() {
                if ui
                    .selectable_label(self.reddit_sort == *sort, sort.label())
                    .clicked()
                {
                    self.reddit_sort = *sort;
                    self.start_reddit_search();
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label("Buscar no subreddit:");
            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.reddit_query)
                    .hint_text("termo (opcional)")
                    .desired_width(220.0),
            );
            if (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                || ui.button("Buscar").clicked()
            {
                self.start_reddit_search();
            }
        });

        ui.add_space(4.0);
        ui.label(egui::RichText::new("Meus subreddits:").strong());
        ui.horizontal_wrapped(|ui| {
            for sub in self.settings.subreddits.clone() {
                if ui
                    .selectable_label(self.reddit_sub == sub, format!("r/{sub}"))
                    .clicked()
                {
                    self.reddit_sub = sub.clone();
                    self.start_reddit_search();
                }
                if ui.small_button("✕").clicked() {
                    self.settings.subreddits.retain(|s| s != &sub);
                    if self.reddit_sub == sub {
                        self.reddit_sub = self
                            .settings
                            .subreddits
                            .first()
                            .cloned()
                            .unwrap_or_else(|| "wallpapers".into());
                    }
                    self.settings.save();
                }
            }
        });
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.new_subreddit)
                    .hint_text("novo subreddit (sem r/)")
                    .desired_width(220.0),
            );
            if theme::primary_button(ui, "＋ Adicionar subreddit").clicked() {
                let name = self.new_subreddit.trim().trim_start_matches("r/").to_string();
                if !name.is_empty() && !self.settings.subreddits.contains(&name) {
                    self.settings.subreddits.push(name.clone());
                    self.new_subreddit.clear();
                    self.settings.save();
                    self.reddit_sub = name;
                    self.start_reddit_search();
                }
            }
        });

        ui.add_space(6.0);
        ui.separator();
        let items = self.items.clone();
        self.show_grid(
            ui,
            items,
            "🤖",
            "Nenhum post com imagem por aqui",
            "Tente outro subreddit, outra ordem ou outro termo de busca.",
            RetryKind::Reddit,
            0.0,
        );
    }

    fn show_favorites(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            theme::heading(ui, "Favoritos");
            ui.label(
                egui::RichText::new(format!("{} salvo(s)", self.favorites.len()))
                    .small()
                    .color(theme::MUTED),
            );
        });
        theme::muted(ui, "Seus wallpapers marcados com ♥. Clique num card para ver em alta e aplicar.");
        ui.add_space(6.0);
        ui.separator();
        let items = self.favorites.clone();
        self.show_grid(
            ui,
            items.clone(),
            "♥",
            "Nenhum favorito ainda",
            "Toque no ♥ de um wallpaper para guardá-lo aqui.",
            RetryKind::None,
            68.0,
        );
        self.show_apply_bar(ui, &items);
    }

    fn show_settings(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            theme::heading(ui, "Configurações");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::primary_button(ui, "💾 Salvar configurações").clicked() {
                    self.save_settings();
                }
            });
        });
        ui.add_space(8.0);

        egui::ScrollArea::vertical().show(ui, |ui| {
            theme::section_card(
                ui,
                "Aparência",
                "Tema escuro do aplicativo. O OLED puro usa fundo #000000, ideal para telas AMOLED.",
                |ui| {
                    theme::toggle(ui, &mut self.settings.oled_pure, "OLED puro (fundo #000000)");
                    ui.label(
                        egui::RichText::new(if self.settings.oled_pure {
                            "Ativo: fundo #000000, cards #161616, acento #7C5CFF."
                        } else {
                            "Desligado: fundo dark #121212, cards #161616, acento #7C5CFF."
                        })
                        .small()
                        .color(theme::MUTED),
                    );
                },
            );

            theme::section_card(
                ui,
                "Downloads",
                "Os wallpapers baixados vão para esta pasta antes de serem aplicados.",
                |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.settings.download_dir)
                            .desired_width(480.0),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "Pasta atual: {}",
                            self.settings.download_dir
                        ))
                        .small()
                        .color(theme::MUTED),
                    );
                    if ui.button("Restaurar pasta padrão").clicked() {
                        self.settings.download_dir =
                            models::default_download_dir().to_string_lossy().to_string();
                    }
                },
            );

            theme::section_card(
                ui,
                "API keys",
                "Opcional — sem chave a fonte fica desabilitada. O app nunca inventa uma chave.",
                |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Unsplash Access Key:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.settings.unsplash_key)
                                .hint_text("Cole sua Access Key da Unsplash…")
                                .password(true)
                                .desired_width(320.0),
                        );
                    });
                    ui.label(
                        egui::RichText::new("Crie grátis em unsplash.com/developers")
                            .small()
                            .color(theme::MUTED),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Pexels API Key:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.settings.pexels_key)
                                .hint_text("Cole sua API key da Pexels…")
                                .password(true)
                                .desired_width(320.0),
                        );
                    });
                    ui.label(
                        egui::RichText::new("Crie grátis em pexels.com/api")
                            .small()
                            .color(theme::MUTED),
                    );
                },
            );

            theme::section_card(
                ui,
                "Fontes",
                "Ative ou desative cada fonte e veja se ela precisa de API key.",
                |ui| {
                    self.show_sources_section(ui);
                },
            );

            theme::section_card(
                ui,
                "🗓 Papel de parede automático",
                "Troca o papel de parede uma vez por dia (Bing do dia e/ou NASA APOD) enquanto o app está aberto. A troca é verificada na abertura e a cada 60 minutos.",
                |ui| {
                    theme::toggle(ui, &mut self.settings.daily_enabled, "Troca automática diária");
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Fonte do dia:").strong());
                        egui::ComboBox::from_id_salt("daily_source")
                            .selected_text(self.settings.daily_source.label())
                            .show_ui(ui, |ui| {
                                for src in DailySource::all() {
                                    ui.selectable_value(
                                        &mut self.settings.daily_source,
                                        *src,
                                        src.label(),
                                    );
                                }
                            });
                    });
                    ui.label(
                        egui::RichText::new(match self.settings.daily_source {
                            DailySource::Bing => "Todo dia, a imagem do Bing do dia.",
                            DailySource::Nasa => "Todo dia, a foto astronômica do dia (APOD).",
                            DailySource::Alternate => "Dia par do mês: Bing. Dia ímpar: NASA APOD.",
                        })
                        .small()
                        .color(theme::MUTED),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label("Chave da NASA:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.settings.nasa_api_key)
                                .hint_text("DEMO_KEY (limitada) — crie a sua em api.nasa.gov")
                                .desired_width(320.0),
                        );
                    });
                    if self.settings.nasa_api_key.trim().is_empty()
                        || self.settings.nasa_api_key.trim() == "DEMO_KEY"
                    {
                        ui.label(
                            egui::RichText::new("Usando DEMO_KEY (limitada a 30 requisições/hora). Crie a sua grátis em api.nasa.gov — é só um cadastro, sem cartão.")
                                .small()
                                .color(theme::WARN),
                        );
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let busy = self.daily_busy;
                        if theme::primary_button(ui, "🗓  Aplicar o de hoje agora").clicked() && !busy
                        {
                            self.settings.save();
                            self.spawn_daily_check(true);
                        }
                        if busy {
                            ui.spinner();
                            ui.label(
                                egui::RichText::new("Aplicando o de hoje…")
                                    .small()
                                    .color(theme::MUTED),
                            );
                        }
                    });
                    ui.add_space(6.0);
                    if self.daily_state.last_date.is_empty() {
                        ui.label(
                            egui::RichText::new("Última troca: nunca trocado ainda.")
                                .small()
                                .color(theme::MUTED),
                        );
                    } else {
                        ui.label(
                            egui::RichText::new(format!(
                                "Última troca: {} • {} — {}",
                                self.daily_state.last_date,
                                self.daily_state.last_source,
                                self.daily_state.last_title
                            ))
                            .small()
                            .color(theme::SUCCESS),
                        );
                    }
                    if let Some(err) = self.daily_state.last_error.clone() {
                        ui.label(
                            egui::RichText::new(format!("Última tentativa falhou: {err}"))
                                .small()
                                .color(theme::ERROR),
                        );
                    }
                    ui.label(
                        egui::RichText::new("As imagens do dia ficam em Pictures/Vistara Muralis/daily/. A troca só acontece com o app aberto — para trocar com o app fechado, agende o app com --daily-once (ver README).")
                            .small()
                            .color(theme::MUTED),
                    );
                },
            );

            theme::section_card(
                ui,
                "🖥 Rodar em 2º plano",
                "Com a bandeja ativa, fechar a janela não encerra o app: ele continua rodando no ícone da bandeja e a troca diária continua acontecendo.",
                |ui| {
                    let before = self.settings.tray_enabled;
                    theme::toggle(ui, &mut self.settings.tray_enabled, "Ativar ícone na bandeja");
                    if self.settings.tray_enabled != before {
                        self.apply_tray_setting();
                    }
                    theme::toggle(
                        ui,
                        &mut self.settings.minimize_to_tray,
                        "Fechar minimiza para a bandeja",
                    );
                    ui.label(
                        egui::RichText::new(
                            "Com isso ligado, o ✕ da janela esconde o app na bandeja em vez de encerrar. Para sair de verdade, use \"Sair\" no menu da bandeja.",
                        )
                        .small()
                        .color(theme::MUTED),
                    );
                    ui.add_space(4.0);
                    let before_start = self.settings.start_with_system;
                    theme::toggle(
                        ui,
                        &mut self.settings.start_with_system,
                        "Iniciar com o sistema",
                    );
                    if self.settings.start_with_system != before_start {
                        match tray::set_autostart(self.settings.start_with_system) {
                            Ok(msg) => {
                                self.tray_status = msg.clone();
                                self.log(msg);
                            }
                            Err(e) => {
                                self.tray_status = format!("Autostart: falhou — {e}");
                                self.log(format!("Autostart: ERRO — {e}"));
                            }
                        }
                    }
                    ui.label(
                        egui::RichText::new(
                            "O app abre já minimizado na bandeja ao ligar o computador.",
                        )
                        .small()
                        .color(theme::MUTED),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(&self.tray_status)
                            .small()
                            .color(theme::SUCCESS),
                    );
                    if !tray::autostart_enabled() && self.settings.start_with_system {
                        ui.label(
                            egui::RichText::new(
                                "Atenção: o autostart está ligado aqui, mas não foi encontrado no sistema. Salve as configurações para aplicar de novo.",
                            )
                            .small()
                            .color(theme::WARN),
                        );
                    }
                    ui.add_space(6.0);
                    if theme::primary_button(ui, "⬇  Minimizar para a bandeja agora").clicked() {
                        if self.tray.is_some() {
                            self.minimize_now = true;
                        } else {
                            self.status = "Bandeja desligada — ative o ícone na bandeja primeiro.".into();
                        }
                    }
                },
            );

            #[cfg(target_os = "linux")]
            theme::section_card(
                ui,
                "📋 Menu de aplicativos",
                "Instala o lançador do Vistara Muralis no menu do sistema, para abrir pelo menu em vez de rodar o binário na mão.",
                |ui| {
                    if tray::launcher_installed() {
                        if theme::primary_button(ui, "🗑  Remover do menu de aplicativos").clicked() {
                            match tray::remove_launcher() {
                                Ok(msg) => {
                                    self.launcher_status = msg.clone();
                                    self.log(msg);
                                }
                                Err(e) => {
                                    self.launcher_status = format!("Lançador: falhou — {e}");
                                    self.log(format!("Lançador: ERRO — {e}"));
                                }
                            }
                        }
                    } else if theme::primary_button(ui, "📌  Instalar no menu de aplicativos").clicked() {
                        match tray::install_launcher() {
                            Ok(msg) => {
                                self.launcher_status = msg.clone();
                                self.log(msg);
                            }
                            Err(e) => {
                                self.launcher_status = format!("Lançador: falhou — {e}");
                                self.log(format!("Lançador: ERRO — {e}"));
                            }
                        }
                    }
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(&self.launcher_status)
                            .small()
                            .color(theme::SUCCESS),
                    );
                },
            );

            theme::section_card(
                ui,
                "Subreddits",
                "Lista usada na aba Reddit. Remova com ✕ ou adicione um novo.",
                |ui| {
                    let subs = self.settings.subreddits.clone();
                    for sub in subs {
                        ui.horizontal(|ui| {
                            ui.label(format!("r/{sub}"));
                            if ui.small_button("✕ Remover").clicked() {
                                self.settings.subreddits.retain(|s| s != &sub);
                                self.settings.save();
                            }
                        });
                    }
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.new_subreddit)
                                .hint_text("novo subreddit (sem r/)")
                                .desired_width(220.0),
                        );
                        if ui.button("＋ Adicionar").clicked() {
                            let name = self.new_subreddit.trim().trim_start_matches("r/").to_string();
                            if !name.is_empty() && !self.settings.subreddits.contains(&name) {
                                self.settings.subreddits.push(name);
                                self.new_subreddit.clear();
                                self.settings.save();
                            }
                        }
                    });
                },
            );

            theme::section_card(
                ui,
                "Sobre e log",
                "Ambiente detectado e registro das últimas ações do app.",
                |ui| {
                    ui.label(format!(
                        "Ambiente: {} • Tela principal: {}",
                        apply::detect_desktop(),
                        self.device.label()
                    ));
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical()
                        .max_height(200.0)
                        .show(ui, |ui| {
                            for line in &self.log {
                                ui.label(
                                    egui::RichText::new(line).small().color(theme::MUTED),
                                );
                            }
                        });
                },
            );

            if theme::primary_button(ui, "💾 Salvar configurações").clicked() {
                self.save_settings();
            }
            ui.add_space(16.0);
        });
    }

    fn show_detail_window(&mut self, ctx: &egui::Context) {
        let Some(item) = self.selected.clone() else {
            return;
        };
        let mut open = self.show_detail;
        egui::Window::new(format!("{} — {}", item.source_label, item.display_title()))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([780.0, 720.0])
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(item.display_title())
                        .size(20.0)
                        .strong(),
                );
                let author = if item.author.trim().is_empty() {
                    "Autor desconhecido".to_string()
                } else {
                    item.author.clone()
                };
                ui.label(
                    egui::RichText::new(format!("{} • {}", item.source_label, author))
                        .small()
                        .color(theme::MUTED),
                );
                ui.add_space(8.0);

                let full_key = format!("full:{}", item.id);
                match self.textures.get(&full_key).cloned() {
                    Some(tex) => {
                        ui.add(egui::Image::new(&tex).max_size(egui::vec2(720.0, 420.0)));
                    }
                    None => {
                        self.request_full(&item);
                        // Sem miniatura ainda: skeleton animado no mesmo
                        // formato da prévia. Com miniatura, mostra ela
                        // (já carregada) + o aviso de que a imagem em
                        // alta qualidade está a caminho.
                        if let Some(thumb) = self.textures.get(&item.thumb_url).cloned() {
                            ui.add(egui::Image::new(&thumb).max_size(egui::vec2(720.0, 420.0)));
                            ui.add_space(6.0);
                            ui.label(
                                egui::RichText::new("Carregando prévia em alta qualidade…")
                                    .small()
                                    .color(theme::MUTED),
                            );
                        } else {
                            theme::loading_rect(ui, egui::vec2(720.0, 420.0));
                        }
                    }
                }
                ui.add_space(10.0);

                let covers = quality::covers(&item, &self.device);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("{} × {}", item.width, item.height))
                            .size(16.0)
                            .strong(),
                    );
                    let (badge, color) = if item.width == 0 {
                        ("Qualidade original", theme::MUTED)
                    } else if covers {
                        ("✓ cobre sua tela", theme::SUCCESS)
                    } else {
                        ("Abaixo da sua tela — será esticada", theme::WARN)
                    };
                    ui.label(egui::RichText::new(badge).small().color(color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("Sua tela: {}", self.device.label()))
                                .small()
                                .color(theme::MUTED),
                        );
                    });
                });
                ui.hyperlink_to("Ver página de origem ↗", &item.page_url);
                ui.add_space(12.0);

                // Ação primária em destaque, depois as secundárias.
                let w = ui.available_width();
                if theme::primary_button_sized(
                    ui,
                    "🖼  Aplicar como papel de parede",
                    egui::vec2(w, 46.0),
                )
                .clicked()
                {
                    self.run_job(item.clone(), true);
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("⬇ Baixar").clicked() {
                        self.run_job(item.clone(), false);
                    }
                    let fav = favorites::is_favorite(&self.favorites, &item);
                    if ui
                        .button(if fav { "♥ Favorito" } else { "♡ Favoritar" })
                        .clicked()
                    {
                        favorites::toggle(&mut self.favorites, &item);
                    }
                    ui.label(
                        egui::RichText::new("Aplicar já baixa em alta qualidade e guarda o arquivo na pasta de download.")
                            .small()
                            .color(theme::MUTED),
                    );
                });
            });
        self.show_detail = open;
        if !open {
            self.selected = None;
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        theme::apply(ctx, self.settings.oled_pure);
        self.device = DeviceInfo::detect(ctx);
        self.drain_messages(ctx);

        // Eventos da bandeja (clique no ícone, menu).
        self.poll_tray(ctx);

        // Botão "Minimizar para a bandeja agora" (Configurações).
        if self.minimize_now {
            self.minimize_now = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            self.status = "Vistara Muralis minimizado para a bandeja do sistema.".into();
        }

        // Fechar a janela minimiza para a bandeja (não encerra), quando
        // a bandeja e essa opção estão ligadas — exceto no "Sair" do menu.
        if ctx.input(|i| i.viewport().close_requested())
            && !self.really_quit
            && self.tray.is_some()
            && self.settings.tray_enabled
            && self.settings.minimize_to_tray
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            self.status = "Vistara Muralis continua rodando na bandeja do sistema.".into();
            self.log("Janela minimizada para a bandeja.".to_string());
        }

        // Re-checagem da troca diária a cada 60 minutos com o app aberto.
        if self.settings.daily_enabled
            && !self.daily_busy
            && self.last_daily_check.elapsed() >= std::time::Duration::from_secs(3600)
        {
            self.last_daily_check = Instant::now();
            self.spawn_daily_check(false);
        }

        // ---- topo fixo (mockup): título grande, busca em pílula +
        // abas à direita, sempre visível ----
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.add_space(4.0);
            // Linha 1: marca desenhada + título grande numa linha
            // própria, com o selo da tela à direita.
            ui.horizontal(|ui| {
                theme::logo(ui);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("🖥 {}", self.device.label()))
                            .small()
                            .color(theme::MUTED),
                    );
                });
            });
            ui.add_space(4.0);
            // Linha 2: busca em pílula à esquerda, abas à direita.
            ui.horizontal(|ui| {
                let search_w = (ui.available_width() * 0.45).min(520.0).max(220.0);
                let resp = ui
                    .scope(|ui| {
                        // Pílula: cantos bem arredondados no TextEdit.
                        let style = ui.style_mut();
                        style.visuals.widgets.inactive.rounding = egui::Rounding::same(20.0);
                        style.visuals.widgets.hovered.rounding = egui::Rounding::same(20.0);
                        style.visuals.widgets.active.rounding = egui::Rounding::same(20.0);
                        ui.add_sized(
                            egui::vec2(search_w, 40.0),
                            egui::TextEdit::singleline(&mut self.search_text)
                                .hint_text("🔍  Buscar wallpapers...")
                                .font(egui::FontId::proportional(15.0)),
                        )
                    })
                    .inner;
                // Enter busca no Explorar (o botão "Buscar" saiu, como no mockup).
                let do_search =
                    resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if !self.search_text.is_empty() && ui.small_button("✕").clicked() {
                    self.search_text.clear();
                    self.tab = Tab::Browse;
                    self.start_search();
                }
                if do_search {
                    self.tab = Tab::Browse;
                    self.start_search();
                }
                // Abas à direita; a ativa fica violeta e sublinhada.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for tab in [Tab::Settings, Tab::Favorites, Tab::Reddit, Tab::Browse] {
                        let active = self.tab == tab;
                        let mut tab_text = egui::RichText::new(tab.label())
                            .size(16.0)
                            .color(if active { theme::ACCENT } else { theme::TEXT });
                        if active {
                            tab_text = tab_text.strong();
                        }
                        let tab_resp =
                            ui.add(egui::Label::new(tab_text).sense(egui::Sense::click()));
                        if active {
                            let underline = egui::Rect::from_min_size(
                                egui::pos2(tab_resp.rect.min.x, tab_resp.rect.bottom() + 3.0),
                                egui::vec2(tab_resp.rect.width(), 3.0),
                            );
                            ui.painter().rect_filled(
                                underline,
                                egui::Rounding::same(2.0),
                                theme::ACCENT,
                            );
                        }
                        if tab_resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if tab_resp.clicked() {
                            self.tab = tab;
                            if tab == Tab::Reddit {
                                self.start_reddit_search();
                            }
                        }
                        ui.add_space(18.0);
                    }
                });
            });
            ui.add_space(4.0);
        });

        // ---- barra de status com feedback das ações ----
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let color = if self.status.starts_with('✓') {
                    theme::SUCCESS
                } else if self.status.starts_with("Falhou") {
                    theme::ERROR
                } else {
                    theme::TEXT
                };
                ui.label(egui::RichText::new(&self.status).color(color));
                if self.searching {
                    ui.spinner();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("♥ {} favorito(s)", self.favorites.len()))
                            .small()
                            .color(theme::MUTED),
                    );
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| match self.tab {
            Tab::Browse => self.show_browse(ui),
            Tab::Reddit => self.show_reddit(ui),
            Tab::Favorites => self.show_favorites(ui),
            Tab::Settings => self.show_settings(ui),
        });

        self.show_detail_window(ctx);
    }
}

fn main() -> eframe::Result<()> {
    // Modo sem interface para agendadores (Agendador de Tarefas no
    // Windows / systemd timer no Linux): aplica a troca do dia e sai.
    // Uso: `vistara-muralis --daily-once` (ver README).
    if std::env::args().any(|a| a == "--daily-once") {
        let settings = Settings::load();
        let mut state = daily::DailyState::load();
        let outcome = daily::maybe_apply_daily(&settings, &mut state);
        println!("[vistara-muralis] {}", outcome.message);
        std::process::exit(0);
    }

    // `--minimized`: abre já escondido na bandeja (usado pelo autostart).
    let minimized = std::env::args().any(|a| a == "--minimized");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 860.0])
            .with_title("Vistara Muralis — Wallpapers")
            .with_visible(!minimized)
            // Ícone da janela (barra de título e barra de tarefas): o
            // mesmo "V" violeta da bandeja (tray.rs), 64x64 RGBA.
            .with_icon(std::sync::Arc::new(egui::IconData {
                rgba: tray::build_icon_rgba(),
                width: 64,
                height: 64,
            })),
        ..Default::default()
    };
    eframe::run_native(
        "Vistara Muralis",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}

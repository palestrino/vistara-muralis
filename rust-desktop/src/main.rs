//! Vistara Muralis — aplicativo desktop (Windows e Linux) para baixar e aplicar
//! wallpapers em alta qualidade, com tema dark OLED.
//!
//! UI em pt-BR. Fontes: Wallhaven, Bing do dia e NASA APOD.
//! O sistema visual vive em `theme.rs` (paleta do conceito, cards, selos, toggle).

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

use models::{ApplyFit, DailySource, Settings, SourceKind, Style, WallpaperItem};
use quality::DeviceInfo;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tab {
    Home,
    Explore,
    Favorites,
    Collections,
    Downloads,
    Settings,
}

impl Tab {
    fn label(&self) -> &'static str {
        match self {
            Tab::Home => "Início",
            Tab::Explore => "Explorar",
            Tab::Favorites => "Favoritos",
            Tab::Collections => "Coleções",
            Tab::Downloads => "Downloads",
            Tab::Settings => "Configurações",
        }
    }
}

/// Qual busca o botão "Tentar novamente" deve repetir.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RetryKind {
    Browse,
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
    /// A miniatura falhou (download ou decodificação): o card mostra
    /// "prévia indisponível" com retry, em vez de "Carregando…" para
    /// sempre. Sem isso, uma falha transitória travava o card na
    /// sessão inteira (o `pending_thumbs` nunca era limpo).
    ThumbFailed {
        key: String,
    },
    FullDone {
        key: String,
        bytes: Vec<u8>,
    },
    /// A prévia em alta qualidade do detalhe falhou (mesmo motivo).
    FullFailed {
        key: String,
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
    /// Filtro da tela Coleções (favoritos por fonte); None = todas.
    collection_source: Option<SourceKind>,
    /// Arquivos da pasta de downloads (caminho, tamanho, modificação).
    download_files: Vec<(PathBuf, u64, std::time::SystemTime)>,
    selected: Option<WallpaperItem>,
    show_detail: bool,
    /// Painel de aplicar aberto dentro da janela de detalhe.
    show_apply: bool,
    textures: HashMap<String, egui::TextureHandle>,
    pending_thumbs: HashSet<String>,
    pending_full: HashSet<String>,
    /// Miniaturas e prévias que falharam (download ou decodificação):
    /// mostram "indisponível" com retry, em vez de "Carregando…"
    /// para sempre. Limpas a cada nova busca.
    failed_thumbs: HashSet<String>,
    failed_full: HashSet<String>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    log: Vec<String>,
    status: String,
    searching: bool,
    last_error: Option<String>,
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
            settings,
            favorites,
            tab: Tab::Home,
            items: Vec::new(),
            search_text: String::new(),
            style: Style::All,
            source_filter: None,
            collection_source: None,
            download_files: Vec::new(),
            selected: None,
            show_detail: false,
            show_apply: false,
            textures: HashMap::new(),
            pending_thumbs: HashSet::new(),
            pending_full: HashSet::new(),
            failed_thumbs: HashSet::new(),
            failed_full: HashSet::new(),
            tx,
            rx,
            log: vec!["Vistara Muralis iniciado.".into()],
            status: "Buscando wallpapers populares…".into(),
            searching: true,
            last_error: None,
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
        // Nova busca = nova chance para as prévias que falharam antes
        // (sem isso, um "Recarregar" não adiantava nada para elas).
        self.failed_thumbs.clear();
        self.failed_full.clear();
        self.status = "Buscando wallpapers…".into();
        let tx = self.tx.clone();
        let settings = self.settings.clone();
        let query = self.search_text.clone();
        let style = self.style;
        let source = self.source_filter;
        std::thread::spawn(move || {
            let (items, errors) = match source {
                Some(kind) => match sources::search_source(kind, &query, style, &settings) {
                    Ok(items) => (items, Vec::new()),
                    Err(e) => (Vec::new(), vec![format!("{}: {e}", kind.label())]),
                },
                None => sources::search_all(&query, style, &settings),
            };
            let _ = tx.send(Msg::SearchDone { items, errors });
        });
    }

    fn retry_last_search(&mut self) {
        self.start_search();
    }

    // ---------------------------------------------------------- miniaturas ---

    fn request_thumb(&mut self, url: &str) {
        if self.textures.contains_key(url)
            || self.pending_thumbs.contains(url)
            || self.failed_thumbs.contains(url)
        {
            return;
        }
        self.pending_thumbs.insert(url.to_string());
        let tx = self.tx.clone();
        let url = url.to_string();
        std::thread::spawn(move || {
            match sources::fetch_thumb_bytes(&url) {
                Ok(bytes) => {
                    let _ = tx.send(Msg::ThumbDone { key: url, bytes });
                }
                Err(_) => {
                    // Sem isso a thread morria em silêncio e a URL
                    // ficava em `pending_thumbs` para sempre.
                    let _ = tx.send(Msg::ThumbFailed { key: url });
                }
            }
        });
    }

    fn request_full(&mut self, item: &WallpaperItem) {
        let key = format!("full:{}", item.id);
        if self.textures.contains_key(&key)
            || self.pending_full.contains(&key)
            || self.failed_full.contains(&key)
        {
            return;
        }
        self.pending_full.insert(key.clone());
        let tx = self.tx.clone();
        let url = item.full_url.clone();
        std::thread::spawn(move || {
            match sources::fetch_thumb_bytes(&url) {
                Ok(bytes) => {
                    let _ = tx.send(Msg::FullDone { key, bytes });
                }
                Err(_) => {
                    let _ = tx.send(Msg::FullFailed { key });
                }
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
    /// Ao aplicar, usa o ajuste escolhido em Configurações
    /// (`settings.apply_fit`).
    fn run_job(&mut self, item: WallpaperItem, apply_after: bool) {
        let tx = self.tx.clone();
        let dir = PathBuf::from(self.settings.download_dir.clone());
        let fit = self.settings.apply_fit;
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
                    let via = apply::apply_wallpaper_mode(&path, apply::mode_for_fit(fit))?;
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

    // ------------------------------------------------------------- helpers ---

    /// Quantas colunas cabem na largura disponível (2 a 4, cards ~320 px).
    fn grid_cols(avail: f32) -> usize {
        let gap = 16.0;
        (((avail + gap) / 336.0).floor() as usize).clamp(2, 4)
    }

    /// A lista de onde veio o item selecionado (grade atual ou favoritos):
    /// é ela que a janela de detalhe usa para navegar e relacionados.
    fn detail_list(&self) -> Vec<WallpaperItem> {
        if let Some(sel) = &self.selected {
            if self
                .items
                .iter()
                .any(|i| i.id == sel.id && i.source == sel.source)
            {
                return self.items.clone();
            }
            if self
                .favorites
                .iter()
                .any(|i| i.id == sel.id && i.source == sel.source)
            {
                return self.favorites.clone();
            }
        }
        self.items.clone()
    }

    /// Anda um item na lista do detalhe (setas ← →). Sem volta ao início.
    fn detail_step(&mut self, dir: i32) {
        let Some(sel) = self.selected.clone() else {
            return;
        };
        let list = self.detail_list();
        if let Some(pos) = list
            .iter()
            .position(|i| i.id == sel.id && i.source == sel.source)
        {
            let next = pos as i32 + dir;
            if next >= 0 && (next as usize) < list.len() {
                let item = list[next as usize].clone();
                self.selected = Some(item.clone());
                self.show_apply = false;
                self.request_full(&item);
            }
        }
    }

    /// Lê a pasta de downloads e guarda os arquivos de imagem, mais
    /// recentes primeiro. Chamado ao entrar na aba Downloads e no botão
    /// "Recarregar lista".
    fn scan_downloads(&mut self) {
        let dir = PathBuf::from(self.settings.download_dir.clone());
        let mut files: Vec<(PathBuf, u64, std::time::SystemTime)> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for entry in rd.flatten() {
                let path = entry.path();
                let is_image = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| matches!(e.to_lowercase().as_str(), "jpg" | "jpeg" | "png" | "webp"))
                    .unwrap_or(false);
                if !is_image {
                    continue;
                }
                if let Ok(meta) = entry.metadata() {
                    files.push((
                        path,
                        meta.len(),
                        meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH),
                    ));
                }
            }
        }
        files.sort_by(|a, b| b.2.cmp(&a.2));
        self.download_files = files;
    }

    /// Abre a pasta de downloads no gerenciador de arquivos do sistema.
    fn open_download_dir(&mut self) {
        let dir = self.settings.download_dir.clone();
        let spawned = {
            #[cfg(target_os = "windows")]
            {
                std::process::Command::new("explorer").arg(&dir).spawn()
            }
            #[cfg(target_os = "linux")]
            {
                std::process::Command::new("xdg-open").arg(&dir).spawn()
            }
            #[cfg(not(any(target_os = "windows", target_os = "linux")))]
            {
                std::process::Command::new("true").spawn()
            }
        };
        match spawned {
            Ok(_) => {
                self.status = format!("Abrindo pasta {dir}.");
            }
            Err(e) => {
                self.status = format!("Não consegui abrir a pasta: {e}");
            }
        }
    }

    /// Aplica um arquivo já baixado, com o ajuste escolhido em Configurações.
    fn apply_downloaded(&mut self, path: &PathBuf) {
        match apply::apply_wallpaper_mode(path, apply::mode_for_fit(self.settings.apply_fit)) {
            Ok(via) => {
                self.status = format!("✓ Wallpaper aplicado ({via}).");
                self.log(format!("Download aplicado via {via}: {}.", path.display()));
            }
            Err(e) => {
                self.status = format!("Falhou: {e}");
                self.log(format!("Aplicar download: ERRO — {e}"));
            }
        }
    }

    // ------------------------------------------------------------- mensagens ---

    fn drain_messages(&mut self, ctx: &egui::Context) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::SearchDone { items, errors } => {
                    self.searching = false;
                    if items.is_empty() && !errors.is_empty() && !self.items.is_empty() {
                        // A busca falhou por inteiro (ex.: Wallhaven
                        // respondeu inválido): mantém a grade anterior
                        // em vez de trocá-la por uma tela de erro.
                        self.last_error = Some(errors.join(" "));
                        self.status =
                            "Falha ao atualizar — mostrando os resultados anteriores.".into();
                        if let Some(e) = &self.last_error {
                            self.log(e.clone());
                        }
                        continue;
                    }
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
                    } else {
                        // Bytes chegaram mas não decodificam (ex.:
                        // página de erro em cache): sem marcar como
                        // falha, o card pedia de novo a cada quadro,
                        // para sempre, sem nunca mostrar nada.
                        self.failed_thumbs.insert(key);
                    }
                }
                Msg::ThumbFailed { key } => {
                    self.pending_thumbs.remove(&key);
                    self.failed_thumbs.insert(key);
                }
                Msg::FullDone { key, bytes } => {
                    self.pending_full.remove(&key);
                    if let Some(tex) = Self::decode_texture(ctx, &key, &bytes) {
                        self.textures.insert(key, tex);
                    } else {
                        self.failed_full.insert(key);
                    }
                }
                Msg::FullFailed { key } => {
                    self.pending_full.remove(&key);
                    self.failed_full.insert(key);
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

    /// Um card da grade, igual ao mockup: imagem 16:9 com cantos
    /// arredondados, selo da fonte (topo-esquerda), selo da resolução
    /// (base-esquerda) e coração de favorito (topo-direita) pintados
    /// SOBRE a imagem; título e qualidade abaixo. No hover, uma barra
    /// com as ações rápidas (favoritar, baixar, abrir) aparece sobre a
    /// base da imagem. Clicar na imagem seleciona o item (borda violeta)
    /// e abre o detalhe.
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
                            .rounding(egui::Rounding::same(16.0));
                        let resp = ui.add_sized(
                            egui::vec2(img_w, img_h),
                            egui::ImageButton::new(img),
                        );
                        if resp.clicked() {
                            self.selected = Some(item.clone());
                            self.show_detail = true;
                            self.show_apply = false;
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
                        // Ações rápidas no hover: barra em pílula sobre a
                        // base da imagem (favoritar, baixar, abrir). O
                        // `rect_contains_pointer` não pisca quando o mouse
                        // passa por cima dos próprios botões da barra.
                        if ui.rect_contains_pointer(rect) {
                            let bar_w = 132.0;
                            let bar_rect = egui::Rect::from_min_size(
                                egui::pos2(rect.center().x - bar_w / 2.0, rect.max.y - 48.0),
                                egui::vec2(bar_w, 36.0),
                            );
                            ui.painter().rect_filled(
                                bar_rect,
                                egui::Rounding::same(18.0),
                                egui::Color32::from_black_alpha(190),
                            );
                            let slot = |dx: f32| {
                                egui::Rect::from_min_size(
                                    egui::pos2(bar_rect.min.x + 4.0 + dx, bar_rect.min.y + 2.0),
                                    egui::vec2(32.0, 32.0),
                                )
                            };
                            let fav2 = favorites::is_favorite(&self.favorites, item);
                            let b_fav = ui.put(
                                slot(0.0),
                                egui::Button::new(
                                    egui::RichText::new(if fav2 { "♥" } else { "♡" })
                                        .size(15.0)
                                        .color(if fav2 {
                                            theme::ERROR
                                        } else {
                                            theme::TEXT
                                        }),
                                )
                                .fill(egui::Color32::TRANSPARENT)
                                .rounding(egui::Rounding::same(16.0)),
                            );
                            if b_fav.clicked() {
                                favorites::toggle(&mut self.favorites, item);
                            }
                            let b_dl = ui.put(
                                slot(44.0),
                                egui::Button::new(
                                    egui::RichText::new("⬇").size(15.0).color(theme::TEXT),
                                )
                                .fill(theme::ACCENT)
                                .rounding(egui::Rounding::same(16.0)),
                            );
                            if b_dl.clicked() {
                                self.run_job(item.clone(), false);
                            }
                            let b_open = ui.put(
                                slot(88.0),
                                egui::Button::new(
                                    egui::RichText::new("↗").size(15.0).color(theme::TEXT),
                                )
                                .fill(egui::Color32::TRANSPARENT)
                                .rounding(egui::Rounding::same(16.0)),
                            );
                            if b_open.clicked() {
                                self.selected = Some(item.clone());
                                self.show_detail = true;
                                self.show_apply = false;
                                self.request_full(item);
                            }
                        }
                    }
                    None => {
                        if self.failed_thumbs.contains(&item.thumb_url) {
                            // Prévia indisponível (download ou decode
                            // falhou): mostra o motivo e um retry, em
                            // vez do "Carregando…" eterno.
                            let (rect, _resp) = ui.allocate_exact_size(
                                egui::vec2(img_w, img_h),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect_filled(
                                rect,
                                egui::Rounding::same(16.0),
                                theme::SURFACE,
                            );
                            ui.painter().text(
                                rect.center() + egui::vec2(0.0, -14.0),
                                egui::Align2::CENTER_CENTER,
                                "Prévia indisponível",
                                egui::FontId::proportional(13.0),
                                theme::MUTED,
                            );
                            let btn_rect = egui::Rect::from_center_size(
                                rect.center() + egui::vec2(0.0, 16.0),
                                egui::vec2(150.0, 30.0),
                            );
                            if ui
                                .put(btn_rect, egui::Button::new("↻ Tentar de novo"))
                                .clicked()
                            {
                                self.failed_thumbs.remove(&item.thumb_url);
                                self.request_thumb(&item.thumb_url);
                            }
                        } else {
                            self.request_thumb(&item.thumb_url);
                            theme::loading_rect(ui, egui::vec2(img_w, img_h));
                        }
                    }
                }
                // Título + qualidade abaixo da imagem, como no mockup.
                ui.add_space(6.0);
                let title = item.display_title();
                let title: String = if title.chars().count() > 34 {
                    format!("{}…", title.chars().take(33).collect::<String>())
                } else {
                    title
                };
                ui.label(egui::RichText::new(title).size(14.0).strong());
                let covers = quality::covers(item, &self.device);
                let quality = if item.width == 0 {
                    item.resolution()
                } else if covers {
                    format!("{} • cobre sua tela", item.resolution())
                } else {
                    format!("{} • abaixo da sua tela", item.resolution())
                };
                ui.label(
                    egui::RichText::new(quality)
                        .small()
                        .color(theme::MUTED),
                );
            });
        });
        // Hover no card: borda violeta de 1,5 px; o selecionado já tem
        // a borda violeta de 2 px e não muda.
        if !selected && inner.response.hovered() {
            ui.painter().rect_stroke(
                inner.response.rect,
                egui::Rounding::same(20.0),
                egui::Stroke::new(1.5_f32, theme::ACCENT),
            );
        }
    }

    /// Grade de cards com estados de carregamento, vazio e erro.
    /// `bottom_reserve` é a altura reservada abaixo da grade para o
    /// botão "Aplicar como papel de parede" (Explorar/Favoritos); 0
    /// quando não há botão abaixo (Coleções/Downloads).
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
            let cols = Self::grid_cols(avail);
            let gap = 16.0;
            // Cards com largura máxima: numa janela larga eles ficavam
            // altos demais e a primeira fileira (com o selo da resolução)
            // não cabia na tela — ver print 2026-11-17.
            let card_w = ((avail - gap * (cols - 1) as f32) / cols as f32)
                .min(520.0)
                .max(200.0);
            let img_w = card_w - 20.0;
            let img_h = img_w * 9.0 / 16.0;
            ui.add_space(12.0);
            let max_h = (ui.available_height() - bottom_reserve).max(120.0);
            egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
                for _ in 0..2 {
                    ui.horizontal(|ui| {
                        for j in 0..cols {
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
        let cols = Self::grid_cols(avail);
        let gap = 16.0;
        // Cards com largura máxima (ver comentário no estado de
        // carregamento): sem o teto, a primeira fileira não cabia na
        // tela e o selo da resolução ficava escondido abaixo da dobra.
        let card_w = ((avail - gap * (cols - 1) as f32) / cols as f32)
            .min(520.0)
            .max(200.0);
        let img_w = card_w - 20.0;
        let img_h = img_w * 9.0 / 16.0;
        // A grade não ocupa a altura toda: reserva espaço para o botão
        // "Aplicar como papel de parede" abaixo dela (Início/Favoritos).
        let max_h = (ui.available_height() - bottom_reserve).max(120.0);
        egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
            for chunk in items.chunks(cols) {
                ui.horizontal(|ui| {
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

    /// Botão grande "Aplicar como papel de parede" no fim da tela
    /// (Início e Favoritos, igual ao mockup). Não aplica direto: abre a
    /// janela de detalhe com o painel de aplicar (monitor, ajuste,
    /// prévia e confirmação). Aplica o item selecionado, ou o primeiro
    /// da grade quando nada está selecionado; desabilitado com a grade vazia.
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
                    egui::RichText::new("🖼  Aplicar como papel de parede…")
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
                    self.selected = Some(item.clone());
                    self.show_detail = true;
                    self.show_apply = true;
                    self.request_full(&item);
                }
            }
        });
    }

    /// Início: título grande, busca em pílula + filtro de fonte no topo
    /// da área central, pílulas de estilo e a grade de wallpapers.
    fn show_home(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new("Descubra papéis de parede")
                .size(26.0)
                .strong(),
        );
        ui.label(
            egui::RichText::new("Encontre e baixe wallpapers em alta resolução para seu desktop")
                .color(theme::MUTED),
        );
        ui.add_space(12.0);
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
            // Enter busca (o botão "Buscar" saiu, como no mockup).
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.start_search();
            }
            if !self.search_text.is_empty() && ui.small_button("✕").clicked() {
                self.search_text.clear();
                self.start_search();
            }
            ui.label(egui::RichText::new("Fonte:").strong());
            let current = match self.source_filter {
                None => "Todas as fontes".to_string(),
                Some(k) => k.label().to_string(),
            };
            let mut filter_changed = false;
            egui::ComboBox::from_id_salt("source_filter")
                .selected_text(current)
                .show_ui(ui, |ui| {
                    filter_changed |= ui
                        .selectable_value(&mut self.source_filter, None, "Todas as fontes")
                        .changed();
                    for kind in SourceKind::all() {
                        filter_changed |= ui
                            .selectable_value(&mut self.source_filter, Some(*kind), kind.label())
                            .changed();
                    }
                });
            if filter_changed {
                self.start_search();
            }
            if ui.button("⚙ Fontes").clicked() {
                self.tab = Tab::Explore;
            }
            if ui.button("↻ Recarregar").clicked() {
                self.start_search();
            }
        });
        ui.add_space(8.0);
        // Estilos como pílulas (mockup): a selecionada com fundo violeta,
        // as outras só com contorno escuro. Os estilos são busca do
        // Wallhaven — o Bing e a NASA são "foto do dia" e não têm busca
        // por estilo — por isso as pílulas só aparecem quando a fonte é
        // o Wallhaven ou todas as fontes (que incluem o Wallhaven).
        if self.source_filter.is_none() || self.source_filter == Some(SourceKind::Wallhaven) {
            ui.horizontal_wrapped(|ui| {
                for style in Style::all() {
                    if theme::chip(ui, style.label(), self.style == *style).clicked() {
                        self.style = *style;
                        self.start_search();
                    }
                }
            });
            ui.add_space(4.0);
        }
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

    /// Cartões das três fontes (usado em Explorar e em Configurações):
    /// liga/desliga, o que cada uma precisa e o botão para buscar só nela.
    fn show_sources_section(&mut self, ui: &mut egui::Ui) {
        ui.label("Wallhaven e Bing funcionam sem chave. A NASA funciona com a DEMO_KEY (limitada) — crie a sua grátis em api.nasa.gov para não bater no limite de 30 requisições/hora.");
        ui.add_space(8.0);
        let descriptions: [(SourceKind, &str, &str); 3] = [
            (SourceKind::Wallhaven, "API pública, sem chave. Milhares de wallpapers enviados pela comunidade.", "wallhaven.cc/api/v1/search"),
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
                    if kind == SourceKind::Nasa {
                        let key = self.settings.nasa_api_key.trim();
                        if key.is_empty() || key == "DEMO_KEY" {
                            ui.label(
                                egui::RichText::new("DEMO_KEY (limitada)").color(theme::WARN),
                            );
                        } else {
                            ui.label(
                                egui::RichText::new("✓ chave própria configurada")
                                    .color(theme::SUCCESS),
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
                    self.tab = Tab::Home;
                    self.start_search();
                }
            });
            ui.add_space(8.0);
        }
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

    /// Explorar: busca grande + cartões das três fontes. Buscar aqui
    /// joga para o Início com os resultados.
    fn show_explore(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        theme::heading(ui, "Explorar");
        theme::muted(
            ui,
            "Busque em todas as fontes ou explore uma fonte de cada vez. Só Wallhaven, Bing do dia e NASA APOD — sem chaves obrigatórias.",
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let resp = ui.add_sized(
                egui::vec2(420.0, 38.0),
                egui::TextEdit::singleline(&mut self.search_text)
                    .hint_text("🔍  Buscar wallpapers..."),
            );
            if (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                || ui.button("Buscar").clicked()
            {
                self.tab = Tab::Home;
                self.start_search();
            }
        });
        ui.add_space(8.0);
        ui.separator();
        egui::ScrollArea::vertical().show(ui, |ui| {
            self.show_sources_section(ui);
        });
    }

    /// Coleções: quatro coleções prontas (atalhos de busca que caem no
    /// Início) + os favoritos agrupados por fonte, com filtro por chips.
    fn show_collections(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        theme::heading(ui, "Coleções");
        theme::muted(
            ui,
            "Coleções prontas para explorar e as suas, agrupadas por fonte a partir dos favoritos.",
        );
        ui.add_space(8.0);
        ui.label(egui::RichText::new("Coleções prontas").size(16.0).strong());
        ui.add_space(6.0);
        let ready: [(&str, &str, &str, Style); 4] = [
            (
                "Noite chuvosa",
                "Ruas molhadas, neon e chuva — clima de cidade à noite.",
                "rainy night city neon",
                Style::City,
            ),
            (
                "Paisagens do Brasil",
                "Natureza brasileira: serras, mar e mata.",
                "Brazil landscape nature",
                Style::Nature,
            ),
            (
                "Minimalismo geométrico",
                "Formas simples, poucas cores, muito respiro.",
                "minimal geometric shapes",
                Style::Minimal,
            ),
            (
                "Fotos espaciais",
                "Galáxias, nebulosas e estrelas da NASA e do Wallhaven.",
                "space galaxy stars",
                Style::Space,
            ),
        ];
        ui.horizontal_wrapped(|ui| {
            for (name, desc, query, style) in ready {
                theme::card_frame().show(ui, |ui| {
                    ui.set_width(240.0);
                    ui.label(egui::RichText::new(name).size(15.0).strong());
                    ui.label(egui::RichText::new(desc).small().color(theme::MUTED));
                    ui.add_space(6.0);
                    if theme::primary_button(ui, "Explorar coleção").clicked() {
                        self.search_text = query.to_string();
                        self.style = style;
                        self.source_filter = None;
                        self.tab = Tab::Home;
                        self.start_search();
                    }
                });
                ui.add_space(12.0);
            }
        });
        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new("Suas coleções por fonte")
                .size(16.0)
                .strong(),
        );
        theme::muted(ui, "Favoritos agrupados pela fonte de origem.");
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if theme::chip(ui, "Todas", self.collection_source.is_none()).clicked() {
                self.collection_source = None;
            }
            for kind in SourceKind::all() {
                let count = self
                    .favorites
                    .iter()
                    .filter(|f| f.source == *kind)
                    .count();
                let label = format!("{} ({count})", kind.label());
                if theme::chip(ui, &label, self.collection_source == Some(*kind)).clicked() {
                    self.collection_source = Some(*kind);
                }
            }
        });
        ui.add_space(8.0);
        let items: Vec<WallpaperItem> = self
            .favorites
            .iter()
            .filter(|f| match self.collection_source {
                None => true,
                Some(k) => f.source == k,
            })
            .cloned()
            .collect();
        self.show_grid(
            ui,
            items,
            "♥",
            "Nada por aqui ainda",
            "Favorite wallpapers dessa fonte para montar esta coleção.",
            RetryKind::None,
            0.0,
        );
    }

    /// Downloads: arquivos de imagem já baixados na pasta configurada,
    /// mais recentes primeiro, com botão para aplicar cada um.
    fn show_downloads(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        theme::heading(ui, "Downloads");
        theme::muted(
            ui,
            &format!("Wallpapers baixados em {}.", self.settings.download_dir),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("↻ Recarregar lista").clicked() {
                self.scan_downloads();
            }
            if ui.button("📂 Abrir pasta").clicked() {
                self.open_download_dir();
            }
            ui.label(
                egui::RichText::new(format!("{} arquivo(s)", self.download_files.len()))
                    .small()
                    .color(theme::MUTED),
            );
        });
        ui.add_space(6.0);
        ui.separator();
        if self.download_files.is_empty() {
            theme::empty_state(
                ui,
                "⬇",
                "Nada baixado ainda",
                "Baixe um wallpaper no Início ou nos Favoritos para vê-lo aqui.",
            );
            return;
        }
        let files = self.download_files.clone();
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (path, size, _modified) in &files {
                theme::card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| "arquivo".to_string());
                        let name = if name.chars().count() > 48 {
                            format!("{}…", name.chars().take(47).collect::<String>())
                        } else {
                            name
                        };
                        ui.label(egui::RichText::new(name).strong());
                        ui.label(
                            egui::RichText::new(format_size(*size))
                                .small()
                                .color(theme::MUTED),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("🖼 Aplicar").clicked() {
                                self.apply_downloaded(path);
                            }
                        });
                    });
                    ui.label(
                        egui::RichText::new(path.display().to_string())
                            .small()
                            .color(theme::MUTED),
                    );
                });
                ui.add_space(8.0);
            }
        });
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
                            "Ativo: fundo #000000, cards #16161C, acento #7C5CFF."
                        } else {
                            "Desligado: fundo escuro #0B0B0F, cards #16161C, acento #7C5CFF."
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
                "NASA APOD",
                "Foto astronômica do dia. Sem chave própria, o app usa a DEMO_KEY (limitada a 30 requisições/hora).",
                |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Chave da API da NASA:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.settings.nasa_api_key)
                                .hint_text("DEMO_KEY")
                                .password(true)
                                .desired_width(320.0),
                        );
                    });
                    ui.label(
                        egui::RichText::new("Como obter a sua (grátis): acesse api.nasa.gov, clique em \"Generate API Key\", preencha nome e e-mail e cole a chave aqui. Não precisa de cartão.")
                            .small()
                            .color(theme::MUTED),
                    );
                    if self.settings.nasa_api_key.trim().is_empty()
                        || self.settings.nasa_api_key.trim() == "DEMO_KEY"
                    {
                        ui.label(
                            egui::RichText::new("Usando DEMO_KEY (limitada). Com a sua chave, o limite some.")
                                .small()
                                .color(theme::WARN),
                        );
                    } else {
                        ui.label(
                            egui::RichText::new("✓ Chave própria configurada.")
                                .small()
                                .color(theme::SUCCESS),
                        );
                    }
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
                    ui.label(
                        egui::RichText::new("A chave da API da NASA fica na seção \"NASA APOD\" acima (DEMO_KEY por padrão).")
                            .small()
                            .color(theme::MUTED),
                    );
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

    /// Janela de detalhe (mockup): imagem grande à esquerda, painel de
    /// metadados à direita (autor, tags, resolução, fonte, licença,
    /// relacionados) e os botões grandes Aplicar, Baixar e Favoritar.
    /// Atalhos: F favorita, D baixa, A abre o painel de aplicar, ← →
    /// navegam na grade, Esc fecha (ou cancela o painel de aplicar).
    /// O botão Aplicar abre o painel com monitor, ajuste, prévia e
    /// confirmação — nada é aplicado sem confirmar.
    fn show_detail_window(&mut self, ctx: &egui::Context) {
        let Some(item) = self.selected.clone() else {
            return;
        };
        // ---- atalhos de teclado (só quando nenhum campo de texto quer o teclado) ----
        if self.show_detail && !ctx.wants_keyboard_input() {
            let (mut do_fav, mut do_dl, mut do_apply, mut do_prev, mut do_next, mut do_close) =
                (false, false, false, false, false, false);
            ctx.input(|i| {
                if i.key_pressed(egui::Key::F) {
                    do_fav = true;
                }
                if i.key_pressed(egui::Key::D) {
                    do_dl = true;
                }
                if i.key_pressed(egui::Key::A) {
                    do_apply = true;
                }
                if i.key_pressed(egui::Key::ArrowLeft) {
                    do_prev = true;
                }
                if i.key_pressed(egui::Key::ArrowRight) {
                    do_next = true;
                }
                if i.key_pressed(egui::Key::Escape) {
                    do_close = true;
                }
            });
            if do_fav {
                favorites::toggle(&mut self.favorites, &item);
            }
            if do_dl {
                self.run_job(item.clone(), false);
            }
            if do_apply {
                self.show_apply = true;
            }
            if do_prev {
                self.detail_step(-1);
            }
            if do_next {
                self.detail_step(1);
            }
            if do_close {
                if self.show_apply {
                    self.show_apply = false;
                } else {
                    self.show_detail = false;
                    self.selected = None;
                }
            }
            if !self.show_detail {
                return;
            }
        }
        // ---- texturas e relacionados (antes da janela, para não pedir
        // ---- empréstimo de `self` dentro do fechamento da janela) ----
        let full_key = format!("full:{}", item.id);
        let full_tex = self.textures.get(&full_key).cloned();
        let thumb_tex = self.textures.get(&item.thumb_url).cloned();
        if full_tex.is_none() {
            self.request_full(&item);
        }
        let related: Vec<WallpaperItem> = self
            .detail_list()
            .into_iter()
            .filter(|i| i.source == item.source && i.id != item.id)
            .take(5)
            .collect();
        let related_tex: Vec<Option<egui::TextureHandle>> = related
            .iter()
            .map(|r| self.textures.get(&r.thumb_url).cloned())
            .collect();
        for r in &related {
            self.request_thumb(&r.thumb_url);
        }

        let mut open = self.show_detail;
        egui::Window::new(item.display_title())
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([1120.0, 740.0])
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // ---- esquerda: imagem grande ----
                    let total_w = ui.available_width();
                    let left_w = (total_w - 316.0).max(320.0);
                    ui.vertical(|ui| {
                        ui.set_width(left_w);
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
                        match &full_tex {
                            Some(tex) => {
                                ui.add(
                                    egui::Image::new(tex)
                                        .max_size(egui::vec2(left_w, 560.0))
                                        .rounding(egui::Rounding::same(16.0)),
                                );
                            }
                            None => {
                                if self.failed_full.contains(&full_key) {
                                    if let Some(thumb) = &thumb_tex {
                                        ui.add(
                                            egui::Image::new(thumb)
                                                .max_size(egui::vec2(left_w, 560.0))
                                                .rounding(egui::Rounding::same(16.0)),
                                        );
                                        ui.add_space(6.0);
                                    }
                                    ui.label(
                                        egui::RichText::new(
                                            "Prévia em alta qualidade indisponível.",
                                        )
                                        .small()
                                        .color(theme::MUTED),
                                    );
                                    if ui.button("↻ Tentar de novo").clicked() {
                                        self.failed_full.remove(&full_key);
                                        self.request_full(&item);
                                    }
                                } else if let Some(thumb) = &thumb_tex {
                                    ui.add(
                                        egui::Image::new(thumb)
                                            .max_size(egui::vec2(left_w, 560.0))
                                            .rounding(egui::Rounding::same(16.0)),
                                    );
                                    ui.add_space(6.0);
                                    ui.label(
                                        egui::RichText::new("Carregando prévia em alta qualidade…")
                                            .small()
                                            .color(theme::MUTED),
                                    );
                                } else {
                                    theme::loading_rect(ui, egui::vec2(left_w, 420.0));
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
                    });
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(12.0);
                    // ---- direita: metadados + ações ----
                    ui.vertical(|ui| {
                        ui.set_width(300.0);
                        ui.label(
                            egui::RichText::new("DETALHES DO PAPEL DE PAREDE")
                                .small()
                                .color(theme::MUTED),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new(item.display_title())
                                .size(18.0)
                                .strong(),
                        );
                        let author = if item.author.trim().is_empty() {
                            "Autor desconhecido".to_string()
                        } else {
                            item.author.clone()
                        };
                        ui.label(
                            egui::RichText::new(format!("por {author} • {}", item.source_label))
                                .small()
                                .color(theme::MUTED),
                        );
                        ui.add_space(8.0);
                        if !item.tags.is_empty() {
                            ui.label(egui::RichText::new("TAGS").small().color(theme::MUTED));
                            ui.horizontal_wrapped(|ui| {
                                for tag in &item.tags {
                                    theme::chip(ui, tag, false);
                                }
                            });
                            ui.add_space(4.0);
                        }
                        ui.label(egui::RichText::new("RESOLUÇÃO").small().color(theme::MUTED));
                        ui.label(
                            egui::RichText::new(format!("{} × {}", item.width, item.height))
                                .size(16.0)
                                .strong(),
                        );
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("LICENÇA").small().color(theme::MUTED));
                        ui.label(
                            egui::RichText::new(item.license_label())
                                .small()
                                .color(theme::MUTED),
                        );
                        if !related.is_empty() {
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new("RELACIONADOS").small().color(theme::MUTED),
                            );
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                for (rel, tex) in related.iter().zip(related_tex.iter()) {
                                    match tex {
                                        Some(t) => {
                                            let resp = ui.add_sized(
                                                egui::vec2(64.0, 40.0),
                                                egui::ImageButton::new(
                                                    egui::Image::new(t)
                                                        .fit_to_exact_size(egui::vec2(64.0, 40.0))
                                                        .rounding(egui::Rounding::same(8.0)),
                                                ),
                                            );
                                            if resp.clicked() {
                                                self.selected = Some(rel.clone());
                                                self.show_apply = false;
                                                self.request_full(rel);
                                            }
                                        }
                                        None => {
                                            theme::loading_rect(ui, egui::vec2(64.0, 40.0));
                                        }
                                    }
                                }
                            });
                        }
                        ui.add_space(12.0);
                        // Botões grandes: Aplicar abre o painel de aplicar.
                        let w = ui.available_width();
                        if theme::primary_button_sized(
                            ui,
                            "🖼  Aplicar",
                            egui::vec2(w, 46.0),
                        )
                        .clicked()
                        {
                            self.show_apply = true;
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
                        });
                        // ---- painel de aplicar: monitor, ajuste, prévia, confirmação ----
                        if self.show_apply {
                            ui.add_space(12.0);
                            ui.separator();
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new("Aplicar papel de parede")
                                    .size(16.0)
                                    .strong(),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "Monitor: tela principal ({}). O papel de parede é aplicado em todos os monitores — o app ainda não aplica por monitor.",
                                    self.device.label()
                                ))
                                .small()
                                .color(theme::MUTED),
                            );
                            ui.add_space(6.0);
                            ui.label(egui::RichText::new("Ajuste:").strong());
                            ui.horizontal_wrapped(|ui| {
                                for fit in ApplyFit::all() {
                                    if ui
                                        .selectable_label(
                                            self.settings.apply_fit == *fit,
                                            fit.label(),
                                        )
                                        .clicked()
                                    {
                                        self.settings.apply_fit = *fit;
                                        self.settings.save();
                                    }
                                }
                            });
                            ui.label(
                                egui::RichText::new(self.settings.apply_fit.desc())
                                    .small()
                                    .color(theme::MUTED),
                            );
                            ui.add_space(6.0);
                            ui.label(egui::RichText::new("Prévia:").strong());
                            if let Some(tex) = full_tex.as_ref().or(thumb_tex.as_ref()) {
                                let pw = 280.0;
                                let ph = 157.0;
                                match self.settings.apply_fit {
                                    ApplyFit::Fill => {
                                        ui.add(
                                            egui::Image::new(tex)
                                                .fit_to_exact_size(egui::vec2(pw, ph))
                                                .rounding(egui::Rounding::same(12.0)),
                                        );
                                    }
                                    ApplyFit::Fit => {
                                        ui.add(
                                            egui::Image::new(tex)
                                                .max_size(egui::vec2(pw, ph))
                                                .rounding(egui::Rounding::same(12.0)),
                                        );
                                    }
                                    ApplyFit::Center => {
                                        ui.centered_and_justified(|ui| {
                                            ui.add(
                                                egui::Image::new(tex)
                                                    .max_size(egui::vec2(pw, ph))
                                                    .rounding(egui::Rounding::same(12.0)),
                                            );
                                        });
                                    }
                                    ApplyFit::Span => {
                                        ui.horizontal(|ui| {
                                            ui.add(
                                                egui::Image::new(tex)
                                                    .fit_to_exact_size(egui::vec2(138.0, 78.0))
                                                    .rounding(egui::Rounding::same(8.0)),
                                            );
                                            ui.add(
                                                egui::Image::new(tex)
                                                    .fit_to_exact_size(egui::vec2(138.0, 78.0))
                                                    .rounding(egui::Rounding::same(8.0)),
                                            );
                                        });
                                    }
                                }
                                ui.label(
                                    egui::RichText::new("Prévia aproximada — o resultado final depende do monitor.")
                                        .small()
                                        .color(theme::MUTED),
                                );
                            }
                            ui.add_space(8.0);
                            if theme::primary_button_sized(
                                ui,
                                "✓  Confirmar e aplicar",
                                egui::vec2(ui.available_width(), 44.0),
                            )
                            .clicked()
                            {
                                self.show_apply = false;
                                self.run_job(item.clone(), true);
                            }
                            ui.add_space(6.0);
                            if ui.button("Cancelar").clicked() {
                                self.show_apply = false;
                            }
                        }
                        ui.add_space(10.0);
                        ui.label(
                            egui::RichText::new("F favoritar • D baixar • A aplicar • ← → navegar • Esc fechar")
                                .small()
                                .color(theme::MUTED),
                        );
                    });
                });
            });
        self.show_detail = open;
        if !open {
            self.selected = None;
            self.show_apply = false;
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

        // ---- barra lateral (mockup): logo + navegação, item ativo violeta ----
        egui::SidePanel::left("sidebar")
            .exact_width(224.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.add_space(16.0);
                theme::logo(ui);
                ui.add_space(24.0);
                for tab in [
                    Tab::Home,
                    Tab::Explore,
                    Tab::Favorites,
                    Tab::Collections,
                    Tab::Downloads,
                    Tab::Settings,
                ] {
                    if theme::sidebar_item(ui, tab.label(), self.tab == tab) {
                        self.tab = tab;
                        if tab == Tab::Downloads {
                            self.scan_downloads();
                        }
                    }
                    ui.add_space(4.0);
                }
                // Rodapé da sidebar: tela detectada.
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(format!("🖥 {}", self.device.label()))
                            .small()
                            .color(theme::MUTED),
                    );
                });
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
            Tab::Home => self.show_home(ui),
            Tab::Explore => self.show_explore(ui),
            Tab::Favorites => self.show_favorites(ui),
            Tab::Collections => self.show_collections(ui),
            Tab::Downloads => self.show_downloads(ui),
            Tab::Settings => self.show_settings(ui),
        });

        self.show_detail_window(ctx);
    }
}

/// Tamanho de arquivo legível (B / KB / MB) para a tela Downloads.
fn format_size(bytes: u64) -> String {
    if bytes >= 1_048_576 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    } else if bytes >= 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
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

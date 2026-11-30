//! Sistema visual do Vistara Muralis (tema escuro do conceito).
//!
//! Paleta do conceito (fundo padrão, não OLED puro):
//! - fundo `#0B0B0F`, superfícies e cards `#16161C`
//! - borda `#262626`, texto `#F5F5F7`, texto secundário `#A1A1AA`
//! - acento violeta `#7C5CFF`, acento secundário ciano `#22D3EE`
//! - sucesso `#22C55E`, erro `#EF4444`
//! O OLED puro (`#000000`) continua disponível pelo toggle em
//! Configurações. Cantos: card 20, miniatura 16, botão em pílula.

use egui::{Align2, Color32, FontId, Margin, RichText, Rounding, TextStyle};

pub const BG: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
pub const BG_DARK: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0F);
pub const SURFACE: Color32 = Color32::from_rgb(0x16, 0x16, 0x1C);
pub const CARD: Color32 = Color32::from_rgb(0x16, 0x16, 0x1C);
pub const BORDER: Color32 = Color32::from_rgb(0x26, 0x26, 0x26);
pub const TEXT: Color32 = Color32::from_rgb(0xF5, 0xF5, 0xF7);
pub const MUTED: Color32 = Color32::from_rgb(0xA1, 0xA1, 0xAA);
pub const ACCENT: Color32 = Color32::from_rgb(0x7C, 0x5C, 0xFF);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x8F, 0x73, 0xFF);
/// Acento secundário do conceito: ciano, só para links, progresso e
/// filtro de cor ativo — nunca compete com o violeta como ação.
pub const CYAN: Color32 = Color32::from_rgb(0x22, 0xD3, 0xEE);
pub const SUCCESS: Color32 = Color32::from_rgb(0x22, 0xC5, 0x5E);
pub const ERROR: Color32 = Color32::from_rgb(0xEF, 0x44, 0x44);
pub const WARN: Color32 = Color32::from_rgb(0xFF, 0xB0, 0x20);

/// Aplica o tema escuro do conceito + tipografia/espaçamento ao contexto egui.
/// `oled_pure = true` usa fundo `#000000`; false usa o fundo padrão `#0B0B0F`.
pub fn apply(ctx: &egui::Context, oled_pure: bool) {
    let mut visuals = egui::Visuals::dark();
    let bg = if oled_pure { BG } else { BG_DARK };
    visuals.extreme_bg_color = bg;
    visuals.panel_fill = bg;
    visuals.window_fill = CARD;
    visuals.faint_bg_color = SURFACE;
    visuals.window_rounding = Rounding::same(16.0);
    visuals.window_stroke = egui::Stroke::new(1.0_f32, BORDER);
    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, BORDER);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, TEXT);
    visuals.widgets.inactive.bg_fill = SURFACE;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, BORDER);
    visuals.widgets.inactive.rounding = Rounding::same(16.0);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0x22, 0x22, 0x2A);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.hovered.rounding = Rounding::same(16.0);
    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(0x2A, 0x2A, 0x33);
    visuals.widgets.active.rounding = Rounding::same(16.0);
    visuals.widgets.open.bg_fill = SURFACE;
    visuals.widgets.open.rounding = Rounding::same(16.0);
    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, ACCENT);
    visuals.hyperlink_color = CYAN;
    visuals.override_text_color = Some(TEXT);
    visuals.error_fg_color = ERROR;
    visuals.warn_fg_color = WARN;
    ctx.set_visuals(visuals);

    // Tipografia e respiro: títulos maiores, texto secundário menor.
    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(TextStyle::Heading, FontId::new(24.0, egui::FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Body, FontId::new(14.0, egui::FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Small, FontId::new(12.0, egui::FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Button, FontId::new(14.0, egui::FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Monospace, FontId::new(12.0, egui::FontFamily::Monospace));
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(12.0, 8.0);
    style.spacing.window_margin = Margin::same(16.0);
    ctx.set_style(style);
}

/// Marca do Vistara Muralis para a barra lateral: quadrado violeta
/// arredondado com "V" branco + "Vistara" em destaque e "Muralis"
/// abaixo, como no mockup. O "V" é desenhado duas vezes com um
/// pequeno deslocamento (negrito falso): o egui 0.29 não tem peso
/// negrito na fonte padrão — `RichText::strong()` só clareia a cor.
pub fn logo(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let size = 36.0;
        let (rect, _resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, Rounding::same(10.0), ACCENT);
        let font = FontId::new(24.0, egui::FontFamily::Proportional);
        painter.text(rect.center(), Align2::CENTER_CENTER, "V", font.clone(), TEXT);
        painter.text(
            rect.center() + egui::vec2(0.8, 0.0),
            Align2::CENTER_CENTER,
            "V",
            font,
            TEXT,
        );
        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.label(RichText::new("Vistara").size(20.0).strong());
            ui.label(RichText::new("Muralis").size(14.0).color(MUTED));
        });
    });
}

/// Item da barra lateral: linha larga com o rótulo alinhado à esquerda.
/// O ativo tem fundo violeta e texto branco; o hover, fundo discreto.
/// Retorna true quando clicado. Sem ícone: a fonte padrão do egui não
/// garante os glifos dos ícones do mockup (⌂, ◎, ▤) e um quadrado vazio
/// ficaria pior que só o texto.
pub fn sidebar_item(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), egui::Sense::click());
    if active {
        ui.painter()
            .rect_filled(rect, Rounding::same(12.0), ACCENT);
    } else if resp.hovered() {
        ui.painter().rect_filled(
            rect,
            Rounding::same(12.0),
            Color32::from_rgb(0x22, 0x22, 0x2A),
        );
    }
    let color = if active { TEXT } else { MUTED };
    ui.painter().text(
        rect.min + egui::vec2(14.0, 20.0),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(15.0),
        color,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// Pílula de filtro (estilos, fontes): selecionada = fundo violeta e
/// texto branco em negrito; senão, só contorno escuro e texto cinza.
pub fn chip(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    let mut text = RichText::new(label)
        .size(13.0)
        .color(if selected { TEXT } else { MUTED });
    if selected {
        text = text.strong();
    }
    ui.add(
        egui::Button::new(text)
            .fill(if selected {
                ACCENT
            } else {
                Color32::TRANSPARENT
            })
            .stroke(egui::Stroke::new(
                1.0_f32,
                if selected { ACCENT } else { BORDER },
            ))
            .rounding(Rounding::same(16.0))
            .min_size(egui::vec2(0.0, 28.0)),
    )
}

/// Título grande de seção.
pub fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(20.0).strong());
}

/// Texto secundário cinza.
pub fn muted(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).small().color(MUTED));
}

/// Moldura de card: fundo #16161C, borda #262626, cantos 20 (conceito).
pub fn card_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(CARD)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .rounding(Rounding::same(20.0))
        .inner_margin(Margin::same(10.0))
}

/// Seção com título, descrição e conteúdo dentro de um card.
pub fn section_card(ui: &mut egui::Ui, title: &str, desc: &str, add: impl FnOnce(&mut egui::Ui)) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(title).size(16.0).strong());
        ui.label(RichText::new(desc).small().color(MUTED));
        ui.add_space(8.0);
        add(ui);
    });
    ui.add_space(12.0);
}

/// Botão primário grande (violeta, texto branco em negrito).
pub fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(label).strong().color(TEXT)).fill(ACCENT))
}

/// Botão primário com tamanho fixo (usado na janela de detalhe).
pub fn primary_button_sized(ui: &mut egui::Ui, label: &str, size: egui::Vec2) -> egui::Response {
    ui.add_sized(
        size,
        egui::Button::new(RichText::new(label).strong().color(TEXT)).fill(ACCENT),
    )
}

/// Interruptor (toggle) desenhado: trilho arredondado + bolinha.
pub fn toggle(ui: &mut egui::Ui, on: &mut bool, label: &str) {
    ui.horizontal(|ui| {
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(46.0, 26.0), egui::Sense::click());
        if resp.clicked() {
            *on = !*on;
        }
        let painter = ui.painter();
        let bg = if *on { ACCENT } else { BORDER };
        painter.rect_filled(rect, Rounding::same(13.0), bg);
        let cx = if *on { rect.right() - 14.0 } else { rect.left() + 14.0 };
        painter.circle_filled(egui::pos2(cx, rect.center().y), 9.0, TEXT);
        if resp.hovered() {
            painter.rect_stroke(rect, Rounding::same(13.0), egui::Stroke::new(1.0_f32, ACCENT_HOVER));
        }
        ui.label(RichText::new(label).strong());
        ui.label(
            RichText::new(if *on { "ligado" } else { "desligado" })
                .small()
                .color(MUTED),
        );
    });
}

/// Selo pequeno pintado sobre uma imagem (ex.: fonte, resolução).
/// `pos` é o canto superior-esquerdo do selo, em coordenadas de tela.
pub fn paint_badge(ui: &egui::Ui, pos: egui::Pos2, text: &str, bg: Color32) -> egui::Rect {
    let font = FontId::proportional(11.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, TEXT);
    let pad = egui::vec2(8.0, 4.0);
    let rect = egui::Rect::from_min_size(pos, galley.size() + pad * 2.0);
    ui.painter().rect_filled(rect, Rounding::same(8.0), bg);
    ui.painter().galley(rect.min + pad, galley, TEXT);
    rect
}

/// Estado vazio centralizado: ícone grande, título e dica.
pub fn empty_state(ui: &mut egui::Ui, icon: &str, title: &str, hint: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(48.0);
        ui.label(RichText::new(icon).size(44.0));
        ui.add_space(8.0);
        ui.label(RichText::new(title).size(18.0).strong());
        ui.add_space(4.0);
        ui.label(RichText::new(hint).color(MUTED));
        ui.add_space(16.0);
    });
}

/// Estado de erro centralizado: título, mensagem e botão de retry.
/// Retorna true quando o botão "Tentar novamente" foi clicado.
pub fn error_state(ui: &mut egui::Ui, title: &str, message: &str) -> bool {
    let mut retry = false;
    ui.vertical_centered(|ui| {
        ui.add_space(48.0);
        ui.label(RichText::new("⚠").size(44.0).color(WARN));
        ui.add_space(8.0);
        ui.label(RichText::new(title).size(18.0).strong());
        ui.add_space(4.0);
        ui.label(RichText::new(message).color(MUTED));
        ui.add_space(16.0);
        if primary_button(ui, "↻  Tentar novamente").clicked() {
            retry = true;
        }
    });
    retry
}

/// Skeleton animado de "carregando" para miniaturas ainda sem textura:
/// fundo com brilho pulsante, uma faixa de brilho varrendo da esquerda
/// para a direita, o ícone de imagem desenhado no centro (moldura +
/// sol + montanhas, sem depender de glifo de emoji), "Carregando…"
/// pequeno abaixo e as formas dos selos (fonte no topo-esquerda,
/// resolução na base-esquerda) para o card já ter o formato final
/// enquanto carrega. O brilho oscila com o tempo e o `request_repaint`
/// mantém a animação rodando.
pub fn loading_rect(ui: &mut egui::Ui, size: egui::Vec2) {
    let (rect, _resp) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.ctx().request_repaint();
    let t = ui.ctx().input(|i| i.time);
    // Pulso suave: ~1,2 s por ciclo, alpha do brilho entre 10 e 46.
    let pulse = 0.5 + 0.5 * (t * std::f64::consts::TAU / 1.2).sin();
    let glow_alpha = (10.0 + 36.0 * pulse) as u8;
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(16.0), SURFACE);
    painter.rect_filled(
        rect.shrink(1.0),
        Rounding::same(15.0),
        Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, glow_alpha),
    );
    // Tudo que varre ou marca posição fica recortado ao retângulo.
    let clipped = painter.with_clip_rect(rect);
    // Faixa de brilho varrendo da esquerda para a direita (~1,8 s).
    let band_w = 90.0;
    let span = rect.width() + band_w * 2.0;
    let bx = rect.left() - band_w + ((t * 160.0) % (span as f64)) as f32;
    clipped.rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(bx, rect.top()),
            egui::vec2(band_w, rect.height()),
        ),
        Rounding::same(16.0),
        Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 14),
    );
    // Formas dos selos (mesmas posições dos selos reais do card).
    clipped.rect_filled(
        egui::Rect::from_min_size(rect.min + egui::vec2(8.0, 8.0), egui::vec2(64.0, 20.0)),
        Rounding::same(8.0),
        Color32::from_black_alpha(120),
    );
    clipped.rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(rect.min.x + 8.0, rect.max.y - 28.0),
            egui::vec2(84.0, 20.0),
        ),
        Rounding::same(8.0),
        Color32::from_black_alpha(120),
    );
    // Ícone de imagem desenhado, centralizado acima do texto.
    let icon_c = egui::pos2(rect.center().x, rect.center().y - 16.0);
    let icon_r = egui::Rect::from_center_size(icon_c, egui::vec2(56.0, 44.0));
    clipped.rect_stroke(icon_r, Rounding::same(8.0), egui::Stroke::new(1.5_f32, MUTED));
    clipped.circle_filled(icon_r.min + egui::vec2(14.0, 12.0), 5.0, MUTED);
    // Montanhas: 4 segmentos dentro da moldura.
    let m = [
        egui::pos2(icon_r.left() + 4.0, icon_r.bottom() - 6.0),
        egui::pos2(icon_r.left() + 20.0, icon_r.bottom() - 20.0),
        egui::pos2(icon_r.left() + 30.0, icon_r.bottom() - 10.0),
        egui::pos2(icon_r.left() + 42.0, icon_r.bottom() - 22.0),
        egui::pos2(icon_r.right() - 4.0, icon_r.bottom() - 6.0),
    ];
    for w in m.windows(2) {
        clipped.line_segment([w[0], w[1]], egui::Stroke::new(1.5_f32, MUTED));
    }
    clipped.text(
        egui::pos2(rect.center().x, rect.center().y + 22.0),
        Align2::CENTER_CENTER,
        "Carregando…",
        FontId::proportional(12.0),
        MUTED,
    );
}

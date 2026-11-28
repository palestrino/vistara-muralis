//! Ícone da bandeja do sistema (tray) + autostart (iniciar com o sistema).
//!
//! - O ícone é desenhado em código (quadrado violeta #7C5CFF com um "V"
//!   branco), sem depender de nenhum arquivo externo que pode faltar.
//! - Menu da bandeja: "Abrir o Vistara Muralis", "Aplicar o de hoje (Bing/NASA)"
//!   e "Sair". Um clique no ícone abre/restaura a janela.
//! - Autostart: Windows usa a chave Run do registro (`reg.exe`, sem nova
//!   dependência); Linux cria `~/.config/autostart/vistara-muralis.desktop`.
//!   Nos dois casos o app abre já minimizado (`--minimized`).

use std::path::PathBuf;
use std::process::Command;

/// Ids dos itens do menu da bandeja (lidos em `main.rs`).
pub const MENU_OPEN: &str = "open";
pub const MENU_DAILY: &str = "daily";
pub const MENU_QUIT: &str = "quit";

/// Guarda o `TrayIcon` vivo: se ele for descartado, o ícone some da bandeja.
pub struct Tray {
    _icon: tray_icon::TrayIcon,
}

// ------------------------------------------------------------- o ícone ---

const ICON_SIZE: u32 = 64;
const VIOLET: [u8; 4] = [0x7C, 0x5C, 0xFF, 0xFF];
const WHITE: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];
const TRANSPARENT: [u8; 4] = [0, 0, 0, 0];

/// Desenha um ponto grosso (círculo) no buffer RGBA.
fn dot(buf: &mut [u8], cx: i32, cy: i32, r: i32, color: [u8; 4]) {
    let size = ICON_SIZE as i32;
    for y in (cy - r)..=(cy + r) {
        for x in (cx - r)..=(cx + r) {
            if x < 0 || y < 0 || x >= size || y >= size {
                continue;
            }
            let dx = x - cx;
            let dy = y - cy;
            if dx * dx + dy * dy <= r * r {
                let i = ((y * size + x) * 4) as usize;
                buf[i..i + 4].copy_from_slice(&color);
            }
        }
    }
}

/// Linha grossa entre dois pontos (amostragem ao longo do segmento).
fn thick_line(buf: &mut [u8], x0: i32, y0: i32, x1: i32, y1: i32, width: i32) {
    let steps = ((x1 - x0).abs().max((y1 - y0).abs()) * 2).max(1);
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let x = (x0 as f32 + (x1 - x0) as f32 * t).round() as i32;
        let y = (y0 as f32 + (y1 - y0) as f32 * t).round() as i32;
        dot(buf, x, y, width / 2, WHITE);
    }
}

/// Gera o ícone 64x64 RGBA: quadrado violeta de cantos arredondados
/// com um "V" branco em traços grossos.
pub fn build_icon_rgba() -> Vec<u8> {
    let size = ICON_SIZE as usize;
    let mut buf = vec![0u8; size * size * 4];
    let radius = 14i32;
    for y in 0..ICON_SIZE as i32 {
        for x in 0..ICON_SIZE as i32 {
            // Cantos arredondados: fora do raio fica transparente.
            let cx = x.clamp(radius, ICON_SIZE as i32 - 1 - radius);
            let cy = y.clamp(radius, ICON_SIZE as i32 - 1 - radius);
            let dx = x - cx;
            let dy = y - cy;
            if dx * dx + dy * dy > radius * radius {
                continue;
            }
            let i = ((y * ICON_SIZE as i32 + x) * 4) as usize;
            buf[i..i + 4].copy_from_slice(&VIOLET);
        }
    }
    // "V": 2 traços — desce até o meio embaixo, sobe.
    thick_line(&mut buf, 13, 17, 32, 47, 7);
    thick_line(&mut buf, 32, 47, 51, 17, 7);
    // Garante que o fundo fora do quadrado fique transparente.
    let _ = TRANSPARENT;
    buf
}

fn build_icon() -> Option<tray_icon::Icon> {
    let rgba = build_icon_rgba();
    tray_icon::Icon::from_rgba(rgba, ICON_SIZE, ICON_SIZE).ok()
}

// -------------------------------------------------------------- a bandeja ---

/// Cria o ícone da bandeja com menu e tooltip. Devolve None se o
/// ambiente não suportar bandeja (ex.: Linux sem AppIndicator) — o app
/// continua funcionando normalmente, só sem o ícone.
pub fn create() -> Option<Tray> {
    use tray_icon::menu::{Menu, MenuItem};
    use tray_icon::{TrayIconBuilder, TrayIconEvent};

    // No Linux o menu da bandeja (muda/GTK) exige o GTK inicializado
    // antes de criar o menu — sem isso o app morre na abertura com
    // "GTK has not been initialized" (visto no Debian 13). Se a
    // inicialização falhar (sem display, por ex.), devolve None e o
    // app segue sem bandeja em vez de travar.
    #[cfg(target_os = "linux")]
    {
        if gtk::init().is_err() {
            return None;
        }
    }

    let icon = build_icon()?;
    let menu = Menu::new();
    let open = MenuItem::with_id(MENU_OPEN, "Abrir o Vistara Muralis", true, None);
    let daily = MenuItem::with_id(
        MENU_DAILY,
        "Aplicar o de hoje (Bing/NASA)",
        true,
        None,
    );
    let quit = MenuItem::with_id(MENU_QUIT, "Sair", true, None);
    if menu.append(&open).is_err()
        || menu.append(&daily).is_err()
        || menu.append(&quit).is_err()
    {
        return None;
    }
    let tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Vistara Muralis")
        .with_icon(icon)
        .build()
        .ok()?;
    // Drena eventos antigos para não processar cliques de antes da abertura.
    while TrayIconEvent::receiver().try_recv().is_ok() {}
    Some(Tray { _icon: tray_icon })
}

// ------------------------------------------------------------- autostart ---

/// Caminho do executável atual (usado no autostart).
fn current_exe_string() -> Option<String> {
    std::env::current_exe()
        .ok()
        .map(|p| p.to_string_lossy().to_string())
}

/// Liga/desliga o início com o sistema. Devolve uma mensagem de status
/// legível para mostrar em Configurações.
pub fn set_autostart(enabled: bool) -> Result<String, String> {
    let exe = current_exe_string()
        .ok_or_else(|| "não consegui descobrir o caminho do executável".to_string())?;
    if cfg!(target_os = "windows") {
        set_autostart_windows(enabled, &exe)
    } else {
        set_autostart_linux(enabled, &exe)
    }
}

#[cfg(target_os = "windows")]
fn set_autostart_windows(enabled: bool, exe: &str) -> Result<String, String> {
    const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    if enabled {
        // Valor entre aspas (o caminho pode ter espaços) + --minimized.
        let value = format!("\"{exe}\" --minimized");
        let out = Command::new("reg.exe")
            .args(["add", KEY, "/v", "Vistara Muralis", "/t", "REG_SZ", "/d", &value, "/f"])
            .output()
            .map_err(|e| format!("não consegui rodar reg.exe: {e}"))?;
        if out.status.success() {
            Ok("Iniciar com o sistema: ativado (entrada Vistara Muralis na chave Run).".into())
        } else {
            Err(format!(
                "reg.exe falhou: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    } else {
        let out = Command::new("reg.exe")
            .args(["delete", KEY, "/v", "Vistara Muralis", "/f"])
            .output()
            .map_err(|e| format!("não consegui rodar reg.exe: {e}"))?;
        if out.status.success() {
            Ok("Iniciar com o sistema: desativado (entrada Vistara Muralis removida).".into())
        } else {
            // Se a entrada nem existia, o delete falha — isso também é "desligado".
            Ok("Iniciar com o sistema: desativado.".into())
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn set_autostart_windows(_enabled: bool, _exe: &str) -> Result<String, String> {
    unreachable!()
}

fn autostart_desktop_path() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("autostart").join("vistara-muralis.desktop")
}

#[cfg(target_os = "linux")]
fn set_autostart_linux(enabled: bool, exe: &str) -> Result<String, String> {
    let path = autostart_desktop_path();
    if !enabled {
        let _ = std::fs::remove_file(&path);
        return Ok("Iniciar com o sistema: desativado (arquivo autostart removido).".into());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("não consegui criar ~/.config/autostart: {e}"))?;
    }
    let content = format!(
        "[Desktop Entry]\nType=Application\nVersion=1.0\nName=Vistara Muralis\nComment=Wallpapers em alta qualidade\nExec=\"{exe}\" --minimized\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"
    );
    std::fs::write(&path, content)
        .map_err(|e| format!("não consegui escrever {}: {e}", path.display()))?;
    Ok(format!(
        "Iniciar com o sistema: ativado ({}).",
        path.display()
    ))
}

#[cfg(not(target_os = "linux"))]
fn set_autostart_linux(_enabled: bool, _exe: &str) -> Result<String, String> {
    unreachable!()
}

/// true quando o autostart está ativo no momento.
pub fn autostart_enabled() -> bool {
    if cfg!(target_os = "windows") {
        Command::new("reg.exe")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                "Vistara Muralis",
            ])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    } else {
        autostart_desktop_path().exists()
    }
}

// ------------------------------------------------------- menu de apps (Linux) ---

/// Caminho do lançador no menu de aplicativos do usuário
/// (`~/.local/share/applications/vistara-muralis.desktop`).
#[cfg(target_os = "linux")]
fn launcher_desktop_path() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("applications").join("vistara-muralis.desktop")
}

/// Caminho do ícone do lançador (`~/.local/share/icons/...`).
#[cfg(target_os = "linux")]
fn launcher_icon_path() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("icons")
        .join("hicolor")
        .join("64x64")
        .join("apps")
        .join("vistara-muralis.png")
}

/// true quando o lançador já está instalado no menu de aplicativos.
#[cfg(target_os = "linux")]
pub fn launcher_installed() -> bool {
    launcher_desktop_path().exists()
}

/// Instala o lançador no menu de aplicativos (Linux): escreve o
/// .desktop com o caminho do executável atual e o ícone gerado em
/// código (o mesmo desenho da bandeja). Devolve uma mensagem de status.
#[cfg(target_os = "linux")]
pub fn install_launcher() -> Result<String, String> {
    let exe = current_exe_string()
        .ok_or_else(|| "não consegui descobrir o caminho do executável".to_string())?;
    let desktop_path = launcher_desktop_path();
    let icon_path = launcher_icon_path();
    if let Some(parent) = desktop_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("não consegui criar {}: {e}", parent.display()))?;
    }
    if let Some(parent) = icon_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("não consegui criar {}: {e}", parent.display()))?;
    }
    let rgba = build_icon_rgba();
    let img = image::RgbaImage::from_raw(ICON_SIZE, ICON_SIZE, rgba)
        .ok_or_else(|| "não consegui gerar o ícone".to_string())?;
    img.save(&icon_path)
        .map_err(|e| format!("não consegui salvar {}: {e}", icon_path.display()))?;
    let content = format!(
        "[Desktop Entry]\nVersion=1.0\nType=Application\nName=Vistara Muralis\nGenericName=Wallpaper App\nComment=Wallpapers em alta qualidade\nExec=\"{exe}\"\nIcon=vistara-muralis\nTerminal=false\nCategories=Graphics;Utility;\nStartupWMClass=vistara-muralis\n"
    );
    std::fs::write(&desktop_path, content)
        .map_err(|e| format!("não consegui escrever {}: {e}", desktop_path.display()))?;
    // Atualiza o banco de lançadores, se o comando existir (ignora erro).
    if let Some(parent) = desktop_path.parent() {
        let _ = Command::new("update-desktop-database")
            .arg(parent)
            .output();
    }
    Ok(format!(
        "Lançador instalado no menu de aplicativos ({}).",
        desktop_path.display()
    ))
}

/// Remove o lançador do menu de aplicativos (Linux).
#[cfg(target_os = "linux")]
pub fn remove_launcher() -> Result<String, String> {
    let desktop_path = launcher_desktop_path();
    let _ = std::fs::remove_file(&desktop_path);
    Ok("Lançador removido do menu de aplicativos.".into())
}

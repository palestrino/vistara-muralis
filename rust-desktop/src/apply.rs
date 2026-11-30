//! Aplicar o papel de parede no Windows e no Linux.
//!
//! Ordem de tentativa no Linux:
//! 1. crate `wallpaper` (usa o backend do ambiente quando disponível);
//! 2. fallback por ambiente de desktop detectado:
//!    GNOME → gsettings picture-uri / picture-uri-dark
//!    KDE Plasma → qdbus org.kde.plasmashell (script de wallpaper)
//!    XFCE → xfconf-query
//!    outros → feh --bg-fill
//! No Windows o crate `wallpaper` usa SystemParametersInfoW.
//!
//! O retorno é o método que de fato foi usado, para exibir no log.

use std::path::Path;
use std::process::Command;

pub fn detect_desktop() -> String {
    std::env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| std::env::var("DESKTOP_SESSION"))
        .unwrap_or_else(|_| "desconhecido".to_string())
}

/// Aplica o wallpaper. Ok(método usado) ou Err(mensagem honesta com comando manual).
/// Ajuste padrão: preencher (Crop). Para outro ajuste, use
/// `apply_wallpaper_mode`.
pub fn apply_wallpaper(path: &Path) -> Result<String, String> {
    apply_wallpaper_mode(path, wallpaper::Mode::Crop)
}

/// Mapeia o ajuste escolhido na UI para o `Mode` do crate wallpaper.
pub fn mode_for_fit(fit: crate::models::ApplyFit) -> wallpaper::Mode {
    use crate::models::ApplyFit;
    match fit {
        ApplyFit::Fill => wallpaper::Mode::Crop,
        ApplyFit::Fit => wallpaper::Mode::Fit,
        ApplyFit::Center => wallpaper::Mode::Center,
        ApplyFit::Span => wallpaper::Mode::Span,
    }
}

/// Aplica o wallpaper com o ajuste escolhido. Ok(método usado) ou
/// Err(mensagem honesta com comando manual). O ajuste só vale para o
/// crate `wallpaper`; os fallbacks por DE usam o padrão de cada um
/// (GNOME: zoom; XFCE: estilo 5; feh: --bg-fill).
pub fn apply_wallpaper_mode(path: &Path, mode: wallpaper::Mode) -> Result<String, String> {
    let path_str = path.to_string_lossy().to_string();

    // 1) crate wallpaper (Windows: SystemParametersInfoW; Linux: backend do DE).
    let mode_name = match mode {
        wallpaper::Mode::Crop => "Crop",
        wallpaper::Mode::Fit => "Fit",
        wallpaper::Mode::Center => "Center",
        wallpaper::Mode::Span => "Span",
        _ => "padrão",
    };
    let _ = wallpaper::set_mode(mode);
    match wallpaper::set_from_path(&path_str) {
        Ok(()) => {
            // No XFCE, garante o estilo "zoom" (5) mesmo quando o crate
            // diz que aplicou: com image-style 0 (nenhum), o last-image
            // muda mas nada aparece na tela.
            #[cfg(target_os = "linux")]
            if detect_desktop().to_lowercase().contains("xfce") {
                let _ = ensure_xfce_style();
            }
            return Ok(format!("wallpaper crate (modo {mode_name})"));
        }
        Err(e) => {
            log_line(&format!("wallpaper crate falhou: {e}; tentando fallback por DE…"));
        }
    }

    // 2) Fallbacks só fazem sentido no Linux.
    if cfg!(target_os = "linux") {
        return apply_linux_fallback(path);
    }

    Err(format!(
        "Não consegui aplicar o papel de parede. O arquivo foi salvo em: {path_str}\n\
         No Windows, clique com o botão direito na imagem e escolha \"Definir como plano de fundo da área de trabalho\"."
    ))
}

/// Roda um comando e confere o status de saída.
#[cfg(target_os = "linux")]
fn run_cmd(prog: &str, args: &[&str]) -> Result<(), String> {
    let out = Command::new(prog)
        .args(args)
        .output()
        .map_err(|e| format!("não consegui rodar {prog}: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{prog} falhou: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

#[cfg(target_os = "linux")]
fn apply_linux_fallback(path: &Path) -> Result<String, String> {
    let path_str = path.to_string_lossy().to_string();
    let uri = format!("file://{path_str}");
    let de = detect_desktop().to_lowercase();

    if de.contains("gnome") || de.contains("unity") || de.contains("cinnamon") || de.contains("budgie") || de.contains("pantheon") {
        run_cmd(
            "gsettings",
            &["set", "org.gnome.desktop.background", "picture-uri", &uri],
        )?;
        let _ = run_cmd(
            "gsettings",
            &["set", "org.gnome.desktop.background", "picture-uri-dark", &uri],
        );
        run_cmd(
            "gsettings",
            &["set", "org.gnome.desktop.background", "picture-options", "zoom"],
        )?;
        return Ok("gsettings (GNOME picture-uri + picture-uri-dark)".to_string());
    }

    if de.contains("kde") || de.contains("plasma") {
        // Plasma: aplica via script JS do plasmashell.
        let script = format!(
            "var allDesktops = desktops(); for (i=0;i<allDesktops.length;i++) {{ d = allDesktops[i]; d.wallpaperPlugin = 'org.kde.image'; d.currentConfigGroup = Array('Wallpaper', 'org.kde.image', 'General'); d.writeConfig('Image', 'file://{path_str}'); }}"
        );
        let out = Command::new("qdbus")
            .args([
                "org.kde.plasmashell",
                "/PlasmaShell",
                "org.kde.PlasmaShell.evaluateScript",
                &script,
            ])
            .output()
            .map_err(|e| format!("não consegui rodar qdbus: {e}"))?;
        if out.status.success() {
            return Ok("qdbus org.kde.plasmashell (KDE Plasma)".to_string());
        }
        return Err(format!(
            "qdbus falhou no KDE: {}. Comando manual: qdbus org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript '<script>'",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }

    if de.contains("xfce") {
        return match apply_xfce(path) {
            Ok(n) => Ok(format!("xfconf-query (XFCE, {n} propriedade(s))")),
            Err(e) => Err(e),
        };
    }

    // DE desconhecido: tenta o XFCE mesmo assim (o canal xfce4-desktop
    // pode existir mesmo sem XDG_CURRENT_DESKTOP=XFCE) e depois o feh.
    if let Ok(n) = apply_xfce(path) {
        return Ok(format!("xfconf-query (XFCE, {n} propriedade(s))"));
    }

    // Último recurso: feh (i3, Openbox, etc.)
    match run_cmd("feh", &["--bg-fill", &path_str]) {
        Ok(()) => Ok("feh --bg-fill".to_string()),
        Err(e) => Err(format!(
            "Nenhum método funcionou (DE detectado: {}). Último erro (feh): {e}\n\
             Comando manual: feh --bg-fill \"{path_str}\"\n\
             ou, no GNOME: gsettings set org.gnome.desktop.background picture-uri \"file://{path_str}\"",
            detect_desktop()
        )),
    }
}

/// Lista as propriedades do canal xfce4-desktop terminadas em `suffix`.
#[cfg(target_os = "linux")]
fn xfce_props(suffix: &str) -> Vec<String> {
    let list = match Command::new("xfconf-query")
        .args(["-c", "xfce4-desktop", "-l"])
        .output()
    {
        Ok(o) => o,
        Err(_) => return Vec::new(),
    };
    String::from_utf8_lossy(&list.stdout)
        .lines()
        .filter(|l| l.ends_with(suffix))
        .map(|l| l.to_string())
        .collect()
}

/// Garante o estilo "zoom" (5) em todas as propriedades /image-style
/// do XFCE. Melhor esforço: ignora erros. Com image-style 0 (nenhum),
/// trocar o last-image não muda nada na tela.
#[cfg(target_os = "linux")]
fn ensure_xfce_style() -> Result<(), String> {
    for prop in xfce_props("/image-style") {
        let _ = run_cmd("xfconf-query", &["-c", "xfce4-desktop", "-p", &prop, "-s", "5"]);
    }
    Ok(())
}

/// Aplica o wallpaper no XFCE via xfconf-query: troca o /last-image
/// de todos os monitores/workspaces e garante o estilo "zoom" (5).
/// Se nenhuma propriedade /last-image existir ainda, cria as padrão
/// (monitor 0, workspace 0). Devolve quantas propriedades foram
/// aplicadas.
#[cfg(target_os = "linux")]
fn apply_xfce(path: &Path) -> Result<usize, String> {
    let path_str = path.to_string_lossy().to_string();
    let mut applied = 0;
    for prop in xfce_props("/last-image") {
        if run_cmd("xfconf-query", &["-c", "xfce4-desktop", "-p", &prop, "-s", &path_str]).is_ok() {
            applied += 1;
        }
    }
    if applied > 0 {
        let _ = ensure_xfce_style();
        return Ok(applied);
    }
    // Nenhuma propriedade existe ainda: cria as padrão.
    let base = "/backdrop/screen0/monitor0/workspace0";
    let last = format!("{base}/last-image");
    let style = format!("{base}/image-style");
    let ok_last = run_cmd(
        "xfconf-query",
        &["-c", "xfce4-desktop", "-p", &last, "-n", "-t", "string", "-s", &path_str],
    )
    .is_ok();
    let _ = run_cmd(
        "xfconf-query",
        &["-c", "xfce4-desktop", "-p", &style, "-n", "-t", "int", "-s", "5"],
    );
    if ok_last {
        return Ok(1);
    }
    Err("xfconf-query não encontrou nem conseguiu criar propriedades /last-image no XFCE.".to_string())
}

#[cfg(not(target_os = "linux"))]
fn apply_linux_fallback(_path: &Path) -> Result<String, String> {
    unreachable!()
}

fn log_line(msg: &str) {
    eprintln!("[vistara-muralis] {msg}");
}

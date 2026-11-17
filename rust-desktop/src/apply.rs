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
pub fn apply_wallpaper(path: &Path) -> Result<String, String> {
    let path_str = path.to_string_lossy().to_string();

    // 1) crate wallpaper (Windows: SystemParametersInfoW; Linux: backend do DE).
    let _ = wallpaper::set_mode(wallpaper::Mode::Crop);
    match wallpaper::set_from_path(&path_str) {
        Ok(()) => {
            return Ok(format!("wallpaper crate (modo Crop)"));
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

#[cfg(target_os = "linux")]
fn apply_linux_fallback(path: &Path) -> Result<String, String> {
    let path_str = path.to_string_lossy().to_string();
    let uri = format!("file://{path_str}");
    let de = detect_desktop().to_lowercase();

    let run = |prog: &str, args: &[&str]| -> Result<(), String> {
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
    };

    if de.contains("gnome") || de.contains("unity") || de.contains("cinnamon") || de.contains("budgie") || de.contains("pantheon") {
        run(
            "gsettings",
            &["set", "org.gnome.desktop.background", "picture-uri", &uri],
        )?;
        let _ = run(
            "gsettings",
            &["set", "org.gnome.desktop.background", "picture-uri-dark", &uri],
        );
        run(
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
        // Aplica em todos os monitores/workspaces listados pelo xfconf.
        let list = Command::new("xfconf-query")
            .args(["-c", "xfce4-desktop", "-l"])
            .output()
            .map_err(|e| format!("não consegui rodar xfconf-query: {e}"))?;
        let props = String::from_utf8_lossy(&list.stdout);
        let mut applied = 0;
        for prop in props.lines() {
            if prop.ends_with("/last-image") {
                if run("xfconf-query", &["-c", "xfce4-desktop", "-p", prop, "-s", &path_str]).is_ok() {
                    applied += 1;
                }
            }
        }
        if applied > 0 {
            return Ok(format!("xfconf-query (XFCE, {applied} propriedade(s))"));
        }
        return Err("xfconf-query não encontrou propriedades /last-image no XFCE.".to_string());
    }

    // Último recurso: feh (i3, Openbox, etc.)
    match run("feh", &["--bg-fill", &path_str]) {
        Ok(()) => Ok("feh --bg-fill".to_string()),
        Err(e) => Err(format!(
            "Nenhum método funcionou (DE detectado: {}). Último erro (feh): {e}\n\
             Comando manual: feh --bg-fill \"{path_str}\"\n\
             ou, no GNOME: gsettings set org.gnome.desktop.background picture-uri \"file://{path_str}\"",
            detect_desktop()
        )),
    }
}

#[cfg(not(target_os = "linux"))]
fn apply_linux_fallback(_path: &Path) -> Result<String, String> {
    unreachable!()
}

fn log_line(msg: &str) {
    eprintln!("[wallora] {msg}");
}

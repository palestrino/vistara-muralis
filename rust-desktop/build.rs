//! Embute o ícone do Wallora no .exe do Windows (assets/wallora.ico),
//! para o arquivo aparecer com o ícone no Explorer e nos atalhos.
//! No Linux não faz nada.

#[cfg(target_os = "windows")]
fn main() {
    let mut res = winres::WindowsResource::new();
    res.set_icon("assets/wallora.ico");
    if let Err(e) = res.compile() {
        eprintln!("winres: não foi possível embutir o ícone: {e}");
    }
}

#[cfg(not(target_os = "windows"))]
fn main() {}

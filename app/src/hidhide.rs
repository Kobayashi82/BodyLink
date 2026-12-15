//! HidHide: el controlador que le oculta el mando real al juego. Aquí solo se mira cómo está; se configura con su
//! programa («HidHide Configuration Client») o con su línea de órdenes.

use std::{os::windows::process::CommandExt, process::{Command, Stdio}};

const CLI: &str = r"C:\Program Files\HidHide\x64\HidHideCLI.exe";
/// Sin que asome una consola.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(serde::Serialize)]
pub struct Oculto {
    instalado: bool,
    /// Ocultando de verdad.
    activo: bool,
    /// BodyLink puede ver lo oculto.
    permitido: bool,
    /// El mando de Stadia está en la lista de ocultos.
    mando: bool,
}

#[tauri::command(async)]
pub fn oculto() -> Oculto {
    // Sin entrada: si la tiene, la CLI se queda esperando órdenes por ella.
    let r = Command::new(CLI).args(["--cloak-state", "--app-list", "--dev-list"]).stdin(Stdio::null()).creation_flags(CREATE_NO_WINDOW).output();
    let Ok(r) = r else { return Oculto { instalado: false, activo: false, permitido: false, mando: false } };
    let t = String::from_utf8_lossy(&r.stdout).to_lowercase();
    let yo = std::env::current_exe().map(|p| p.to_string_lossy().to_lowercase()).unwrap_or_default();
    Oculto {
        instalado: true,
        activo: t.contains("--cloak-on"),
        permitido: t.lines().any(|l| l.starts_with("--app-reg") && l.contains(&yo)),
        mando: t.lines().any(|l| l.starts_with("--dev-hide") && l.contains("vid&0218d1_pid&9400")),
    }
}

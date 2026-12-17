//! HidHide: el controlador que le oculta el mando real al juego. El permiso para BodyLink se da en su programa («HidHide
//! Configuration Client»). El mando lo esconde BodyLink: al volver a emparejarlo, Windows le da otro identificador, y con el
//! viejo en la lista lo verían Steam (el botón central le abre su ventana encima del juego) y el juego.

use std::{os::windows::process::CommandExt, process::{Command, Stdio}, sync::Mutex};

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
    /// El mando de Stadia está en la lista de ocultos: el conectado o, si no hay, alguno.
    mando: bool,
}

/// El mando de Stadia que está conectado.
static CONECTADO: Mutex<Option<String>> = Mutex::new(None);

/// Lo que contesta. Sin entrada: si la tiene, la CLI se queda esperando órdenes por ella.
fn cli(args: &[&str]) -> Option<String> {
    let r = Command::new(CLI).args(args).stdin(Stdio::null()).creation_flags(CREATE_NO_WINDOW).output().ok()?;
    Some(String::from_utf8_lossy(&r.stdout).to_lowercase())
}

/// `\\?\HID#VID_…#8&1abc&0&0000#{4d1e55b2-…}` es el dispositivo `HID\VID_…\8&1abc&0&0000`.
fn dispositivo(ruta: &str) -> Option<String> {
    let mut p = ruta.strip_prefix(r"\\?\")?.split('#');
    Some([p.next()?, p.next()?, p.next()?].join("\\"))
}

fn escondido(lista: &str, id: &str) -> bool {
    let id = id.to_lowercase();
    lista.lines().any(|l| l.starts_with("--dev-hide") && l.contains(&format!("\"{id}\"")))
}

/// Al conectarse el mando, con su ruta: si HidHide está y no lo esconde, se añade. Lo ya escondido no se toca.
pub fn esconde(ruta: &str) {
    let Some(id) = dispositivo(ruta) else { return };
    *CONECTADO.lock().unwrap() = Some(id.clone());
    if cli(&["--dev-list"]).is_some_and(|l| !escondido(&l, &id)) {
        cli(&["--dev-hide", &id]);
    }
}

pub fn desconectado() {
    *CONECTADO.lock().unwrap() = None;
}

#[tauri::command(async)]
pub fn oculto() -> Oculto {
    let Some(t) = cli(&["--cloak-state", "--app-list", "--dev-list"]) else { return Oculto { instalado: false, activo: false, permitido: false, mando: false } };
    let yo = std::env::current_exe().map(|p| p.to_string_lossy().to_lowercase()).unwrap_or_default();
    let conectado = CONECTADO.lock().unwrap().clone();
    Oculto {
        instalado: true,
        activo: t.contains("--cloak-on"),
        permitido: t.lines().any(|l| l.starts_with("--app-reg") && l.contains(&yo)),
        mando: match conectado {
            Some(id) => escondido(&t, &id),
            None => t.lines().any(|l| l.starts_with("--dev-hide") && l.contains("18d1_pid&9400")),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_identificador_sale_de_la_ruta() {
        let id = dispositivo(r"\\?\HID#{00001812-0000-1000-8000-00805f9b34fb}_Dev_VID&0218d1_PID&9400_REV&0100_ddea#d&18de4939&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}").unwrap();
        assert_eq!(id, r"HID\{00001812-0000-1000-8000-00805f9b34fb}_Dev_VID&0218d1_PID&9400_REV&0100_ddea\d&18de4939&0&0000");
        let lista = format!("--cloak-on\n--dev-hide \"{}\"\n", id.to_lowercase());
        assert!(escondido(&lista, &id) && !escondido(&lista, &id.replace("18de", "2428")));
    }
}

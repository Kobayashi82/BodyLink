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
    /// Los mandos conectados están en la lista de ocultos.
    mando: bool,
    /// Steam ya tenía abierto su mando al esconderlo, y lo sigue viendo hasta que se vuelva a conectar el receptor.
    steam: bool,
}

#[derive(Default)]
struct Mandos {
    conectados: Vec<String>,
    steam: bool,
}

static MANDOS: Mutex<Mandos> = Mutex::new(Mandos { conectados: Vec::new(), steam: false });

/// Lo que contesta. Sin entrada: si la tiene, la CLI se queda esperando órdenes por ella.
fn cli(args: &[&str]) -> Option<String> {
    let r = Command::new(CLI).args(args).stdin(Stdio::null()).creation_flags(CREATE_NO_WINDOW).output().ok()?;
    Some(String::from_utf8_lossy(&r.stdout).to_string())
}

/// `\\?\HID#VID_…#8&1abc&0&0000#{4d1e55b2-…}` es el dispositivo `HID\VID_…\8&1abc&0&0000`.
fn dispositivo(ruta: &str) -> Option<String> {
    let mut p = ruta.strip_prefix(r"\\?\")?.split('#');
    Some([p.next()?, p.next()?, p.next()?].join("\\"))
}

/// Los dispositivos de la lista de ocultos, tal como están escritos.
fn ocultos(lista: &str) -> impl Iterator<Item = &str> {
    lista.lines().filter_map(|l| l.trim().strip_prefix("--dev-hide \"")?.strip_suffix('"'))
}

fn escondido(lista: &str, id: &str) -> bool {
    ocultos(lista).any(|x| x.eq_ignore_ascii_case(id))
}

fn de_steam(id: &str) -> bool {
    id.to_ascii_lowercase().contains("vid_28de&pid_130")
}

/// Al conectarse un mando, con su ruta: si HidHide está y no lo esconde, se añade. Lo ya escondido no se toca.
pub fn esconde(ruta: &str) {
    let Some(id) = dispositivo(ruta) else { return };
    MANDOS.lock().unwrap().conectados.push(id.clone());
    if cli(&["--dev-list"]).is_some_and(|l| !escondido(&l, &id)) {
        cli(&["--dev-hide", &id]);
        if de_steam(&id) && crate::proceso::corre("steam.exe") {
            MANDOS.lock().unwrap().steam = true;
        }
    }
}

pub fn desconectado(ruta: &str) {
    let Some(id) = dispositivo(ruta) else { return };
    MANDOS.lock().unwrap().conectados.retain(|x| *x != id);
}

/// El receptor del de Steam se ha desenchufado: al volver, Steam ya no puede abrirlo.
pub fn sin_receptor() {
    MANDOS.lock().unwrap().steam = false;
}

/// Al salir, el de Steam deja de estar escondido: se usa también en otros juegos. El de Stadia, no: sin BodyLink no hace falta.
pub fn suelta_steam() {
    let lista = cli(&["--dev-list"]).unwrap_or_default();
    for id in ocultos(&lista).filter(|id| de_steam(id)) {
        cli(&["--dev-unhide", id]);
    }
}

#[tauri::command(async)]
pub fn oculto() -> Oculto {
    let Some(t) = cli(&["--cloak-state", "--app-list", "--dev-list"]) else { return Oculto { instalado: false, activo: false, permitido: false, mando: false, steam: false } };
    let yo = std::env::current_exe().map(|p| p.to_string_lossy().to_lowercase()).unwrap_or_default();
    let m = MANDOS.lock().unwrap();
    Oculto {
        instalado: true,
        activo: t.contains("--cloak-on"),
        permitido: t.lines().any(|l| l.starts_with("--app-reg") && l.to_lowercase().contains(&yo)),
        mando: m.conectados.iter().all(|id| escondido(&t, id)),
        steam: m.steam && !m.conectados.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_identificador_sale_de_la_ruta() {
        let id = dispositivo(r"\\?\HID#{00001812-0000-1000-8000-00805f9b34fb}_Dev_VID&0218d1_PID&9400_REV&0100_ddea#d&18de4939&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}").unwrap();
        assert_eq!(id, r"HID\{00001812-0000-1000-8000-00805f9b34fb}_Dev_VID&0218d1_PID&9400_REV&0100_ddea\d&18de4939&0&0000");
        let lista = format!("--cloak-on\r\n--dev-hide \"{}\"\r\n", id.to_lowercase());
        assert!(escondido(&lista, &id) && !escondido(&lista, &id.replace("18de", "2428")));
        assert!(!de_steam(&id) && de_steam(r"HID\VID_28DE&PID_1304&MI_02&Col03\8&260edf6c&0&0002"));
    }
}

//! HidHide: el controlador que le oculta el mando real al juego. El permiso para BodyLink se da en su programa («HidHide
//! Configuration Client»). El mando lo esconde BodyLink: al volver a emparejarlo, Windows le da otro identificador, y con el
//! viejo en la lista lo verían Steam (el botón central le abre su ventana encima del juego) y el juego.

use std::{os::windows::process::CommandExt, path::PathBuf, process::{Command, Stdio}, sync::Mutex};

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
    }
}

/// El receptor de Steam: sus identificadores, uno por línea, y el proceso de Steam que lo tenía abierto al esconderlo. Se
/// recuerda para esconderlo nada más abrir BodyLink, aunque no esté puesto: si no, al enchufarlo Steam llega antes.
fn recuerdo() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join(r"com.kobayashi82.bodylink").join("receptor-steam.txt"))
}

fn recuerda(ids: &[String], steam: Option<u32>) {
    if let Some(f) = recuerdo() {
        let _ = std::fs::write(f, ids.iter().cloned().chain(steam.map(|p| format!("{STEAM}{p}"))).collect::<Vec<_>>().join("\n"));
    }
}

const STEAM: &str = "steam ";

/// Esconde el receptor entero (sus cuatro sitios). `rutas`: los que están puestos; al arrancar, ninguno, y valen los de la
/// última vez.
pub fn reserva(rutas: &[String]) {
    let antes = recuerdo().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
    let puestos: Vec<String> = rutas.iter().filter_map(|r| dispositivo(r)).collect();
    let mut ids = puestos.clone();
    ids.extend(antes.lines().filter(|l| de_steam(l) && !puestos.iter().any(|p| p.eq_ignore_ascii_case(l))).map(str::to_string));
    let Some(lista) = cli(&["--dev-list"]) else { return };
    let mut nuevo = false;
    for id in ids.iter().filter(|id| !escondido(&lista, id)) {
        cli(&["--dev-hide", id]);
        nuevo |= puestos.contains(id);
    }
    // Lo que Steam ya tenía abierto, lo sigue teniendo, también si BodyLink se cierra y se vuelve a abrir.
    let steam = crate::proceso::pid("steam.exe");
    let ya = antes.lines().find_map(|l| l.strip_prefix(STEAM)?.parse::<u32>().ok());
    let lo_tiene = steam.filter(|p| nuevo || ya == Some(*p));
    MANDOS.lock().unwrap().steam = lo_tiene.is_some();
    recuerda(&ids, lo_tiene);
}

pub fn conectado(ruta: &str) {
    if let Some(id) = dispositivo(ruta) {
        MANDOS.lock().unwrap().conectados.push(id);
    }
}

pub fn desconectado(ruta: &str) {
    let Some(id) = dispositivo(ruta) else { return };
    MANDOS.lock().unwrap().conectados.retain(|x| *x != id);
}

/// El receptor del de Steam se ha desenchufado: al volver, Steam ya no puede abrirlo.
pub fn sin_receptor() {
    let mut m = MANDOS.lock().unwrap();
    if !m.steam {
        return;
    }
    m.steam = false;
    let t = recuerdo().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
    recuerda(&t.lines().filter(|l| de_steam(l)).map(str::to_string).collect::<Vec<_>>(), None);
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

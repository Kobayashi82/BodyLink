//! El panel a pantalla completa, para verlo desde la cinta: una ventana aparte, en el monitor que se elija. No le quita el
//! foco al juego.

use tauri::{AppHandle, Manager, Monitor, WebviewUrl, WebviewWindowBuilder};

use crate::App;

pub const ID: &str = "panel";

#[derive(serde::Serialize)]
pub struct Pantalla {
    id: String,
    nombre: String,
}

/// Los monitores, de izquierda a derecha.
fn monitores(app: &AppHandle) -> Vec<(Monitor, bool)> {
    let principal = app.primary_monitor().ok().flatten().and_then(|m| m.name().cloned());
    let mut l: Vec<_> = app.available_monitors().unwrap_or_default().into_iter().map(|m| (m.name().cloned() == principal, m)).map(|(p, m)| (m, p)).collect();
    l.sort_by_key(|(m, _)| m.position().x);
    l
}

#[tauri::command(async)]
pub fn pantallas(app: AppHandle) -> Vec<Pantalla> {
    monitores(&app).iter().enumerate().map(|(i, (m, p))| {
        let s = m.size();
        Pantalla { id: m.name().cloned().unwrap_or_default(), nombre: format!("{}: {} × {}{}", i + 1, s.width, s.height, if *p { " (principal)" } else { "" }) }
    }).collect()
}

pub fn abierto(app: &AppHandle) -> bool {
    app.get_webview_window(ID).is_some()
}

/// Lo abre, o lo cierra si ya está. Nunca desde el hilo de la ventana: crear otra ahí se queda bloqueado.
pub fn cambia(app: &AppHandle, on: bool) -> Result<(), String> {
    if let Some(w) = app.get_webview_window(ID) {
        return if on { Ok(()) } else { w.destroy().map_err(|e| e.to_string()) };
    }
    if !on {
        return Ok(());
    }
    if !app.state::<App>().vivo.lock().unwrap().activo {
        return Err("no hay ningún juego abierto".into());
    }
    let elegido = app.state::<App>().config.lock().unwrap().panel_screen.clone();
    let l = monitores(app);
    // El elegido; si no está, el primero que no sea el principal, donde estará el juego; y si solo hay uno, ese.
    let m = l.iter().find(|(m, _)| m.name().is_some_and(|n| *n == elegido)).or_else(|| l.iter().find(|(_, p)| !p)).or(l.first()).map(|(m, _)| m).ok_or("no se encuentra ninguna pantalla")?;
    let w = WebviewWindowBuilder::new(app, ID, WebviewUrl::App("index.html#panel".into()))
        .title("BodyLink: panel")
        .decorations(false)
        .focused(false)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?;
    // Primero al monitor y luego a pantalla completa, que se pone en el que esté.
    w.set_position(*m.position()).and_then(|()| w.set_size(*m.size())).and_then(|()| w.set_fullscreen(true)).and_then(|()| w.show()).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn panel(app: AppHandle, on: bool) -> Result<(), String> {
    cambia(&app, on)
}

/// Lo pasa a otro monitor, si está abierto.
#[tauri::command(async)]
pub fn mueve_panel(app: AppHandle) -> Result<(), String> {
    if abierto(&app) {
        cambia(&app, false)?;
        // Destruirla tarda un momento, y no puede haber dos con el mismo nombre.
        for _ in 0..50 {
            if !abierto(&app) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        cambia(&app, true)?;
    }
    Ok(())
}

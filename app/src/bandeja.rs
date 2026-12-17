//! El icono junto al reloj. Cerrar la ventana la esconde: BodyLink sigue, que es quien tiene el mando del juego y lleva la
//! cinta. Para cerrarlo de verdad, «Salir», que antes para la cinta.

use std::time::{Duration, Instant};

use bodylink_core::Phase;
use tauri::{
    AppHandle, Manager,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

use crate::App;

const ID: &str = "bodylink";
/// Lo que se espera a que la cinta pare antes de salir. Tras una orden calla segundo y medio, y frenar lleva su tiempo, pero
/// basta con ver que ya frena.
const ESPERA: Duration = Duration::from_secs(12);

/// Lo que dice el icono al pasar el ratón. El dibujo no cambia (decisión del usuario).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cara {
    Parado,
    Andando,
    ManosLibres,
}

impl Cara {
    fn texto(self) -> &'static str {
        match self {
            Cara::Parado => "BodyLink: cinta parada",
            Cara::Andando => "BodyLink: cinta en marcha",
            Cara::ManosLibres => "BodyLink: manos libres",
        }
    }
}

pub fn esconde(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
}

pub fn muestra(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

pub fn crea(app: &tauri::App) -> tauri::Result<()> {
    let abrir = MenuItem::with_id(app, "abrir", "Abrir", true, None::<&str>)?;
    let parar = MenuItem::with_id(app, "parar", "Parar la cinta", true, None::<&str>)?;
    let manos = MenuItem::with_id(app, "manos", "Manos libres, o volver a la cinta", true, None::<&str>)?;
    let salir = MenuItem::with_id(app, "salir", "Salir (para la cinta)", true, None::<&str>)?;
    let panel = MenuItem::with_id(app, "panel", "Panel a pantalla completa", true, None::<&str>)?;
    let raya = PredefinedMenuItem::separator(app)?;
    let base = app.default_window_icon().expect("falta el icono");
    TrayIconBuilder::with_id(ID)
        .icon(base.clone())
        .tooltip(Cara::Parado.texto())
        .menu(&Menu::with_items(app, &[&abrir, &panel, &raya, &parar, &manos, &PredefinedMenuItem::separator(app)?, &salir])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id.as_ref() {
            "abrir" => muestra(app),
            "panel" => {
                let app = app.clone();
                std::thread::spawn(move || crate::panel::cambia(&app, !crate::panel::abierto(&app)));
            }
            "parar" => app.state::<App>().motor.lock().unwrap().set_paused(true),
            "manos" => app.state::<App>().motor.lock().unwrap().ask_hands(),
            "salir" => {
                let app = app.clone();
                std::thread::spawn(move || sal(&app));
            }
            _ => {}
        })
        .on_tray_icon_event(|t, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                muestra(t.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

pub fn pon(app: &AppHandle, cara: Cara) {
    if let Some(t) = app.tray_by_id(ID) {
        let _ = t.set_tooltip(Some(cara.texto()));
    }
}

/// Para la cinta y sale cuando se ve que frena. Si no hace caso, no sale: enseña la ventana.
pub fn sal(handle: &AppHandle) {
    let app = handle.state::<App>();
    let anda = || {
        let e = app.enlace.lock().unwrap();
        // La de una sesión guiada la lleva K-Fitness, y no es cosa de BodyLink pararla.
        !e.guiada && e.belt.is_some_and(|b| matches!(b.phase, Phase::Running | Phase::Countdown))
    };
    if anda() {
        // Con la simulada puesta, el motor no manda a la de verdad.
        *app.sim.lock().unwrap() = None;
        app.motor.lock().unwrap().set_paused(true);
        let t = Instant::now();
        while anda() {
            if t.elapsed() > ESPERA {
                app.enlace.lock().unwrap().error = Some("la cinta no se para: usa su botón, y después sal".into());
                return muestra(handle);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    // Steam vuelve a tener su mando.
    crate::hidhide::suelta_steam();
    handle.exit(0);
}

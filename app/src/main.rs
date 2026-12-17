//! BodyLink: el cuerpo como mando. Lee el mando real y la cinta (por K-Fitness) y maneja un mando virtual que es el que
//! ve el juego. La lógica está en `bodylink-core`; aquí, Windows, la ventana y el bucle.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bandeja;
mod enlace;
mod hidhide;
mod ds;
mod juego;
mod memoria;
mod mandos;
mod panel;
mod proceso;
mod raton;
mod stadia;
mod steam;

use std::{
    path::PathBuf,
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};

use bodylink_core::{Belt, Order, Phase, config::{Config, GAMES}, game::Game, gate::Gate, motor::{Beep, Motor}, pad::Pad, session::Session, sim::Sim};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_window_state::{AppHandleExt, StateFlags};
use tokio::sync::mpsc::UnboundedSender;

/// Milisegundos desde que arrancó el programa: el reloj de todo.
pub fn ahora() -> i64 {
    static INICIO: LazyLock<Instant> = LazyLock::new(Instant::now);
    INICIO.elapsed().as_millis() as i64
}

/// Arrancar sin ventana: así lo abre Windows.
const OCULTO: &str = "--oculto";
/// De la ventana se recuerda dónde estaba, su tamaño y si estaba maximizada. Que se vea o no lo deciden los ajustes.
const VENTANA: StateFlags = StateFlags::POSITION.union(StateFlags::SIZE).union(StateFlags::MAXIMIZED);
/// Vueltas por segundo del bucle.
const HZ: u64 = 100;
/// Cuánto dura cada vibración del mando real, y lo que se espera hasta la siguiente.
const VIBRA: i64 = 200;
const ENTRE: i64 = 150;

pub struct App {
    config: Mutex<Config>,
    ruta: PathBuf,
    enlace: Mutex<enlace::Estado>,
    vivo: Mutex<Vivo>,
    motor: Mutex<Motor>,
    sim: Mutex<Option<Sim>>,
    ordenes: UnboundedSender<Order>,
    juego: juego::Juego,
    /// Lo andado en esta sesión, para el panel.
    sesion: Mutex<Session>,
    /// El juego abierto, de los que se conocen: pone sus ajustes.
    abierto: proceso::Abierto,
}

/// Lo de cada vuelta, para la pantalla.
#[derive(Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Vivo {
    real: Option<Pad>,
    /// Cuál es: «Stadia» o «Steam Controller» (leídos directamente), o «Xbox» (por XInput).
    fuente: Option<String>,
    /// El Steam Controller está conectado, aunque se esté usando otro: salen sus ajustes.
    steam: bool,
    virtual_pad: Pad,
    virtual_slot: Option<u32>,
    virtual_error: Option<String>,
    belt: Option<Belt>,
    nota: Option<String>,
    /// Lo que pide vibrar el juego: motor grande y pequeño.
    vibra_juego: (u8, u8),
    /// Lo que cuenta el mod del juego.
    game: Option<Game>,
    abierto: Option<&'static str>,
    /// Hay juego (o la cinta simulada): BodyLink puede llevar la cinta, y el panel tiene sentido.
    activo: bool,
    ordenes: Vec<String>,
}

fn guarda(app: &App) -> Result<(), String> {
    let c = app.config.lock().unwrap().clone();
    if let Some(d) = app.ruta.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(&app.ruta, serde_json::to_string_pretty(&c).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

/// Qué mando se está usando.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Quien {
    Stadia,
    Steam,
    /// Su hueco de XInput.
    Xbox(u32),
}

/// El bucle: lee el mando real y la cinta, pasa por el motor y manda el virtual y las órdenes.
fn bucle(handle: AppHandle) {
    let app = handle.state::<App>();
    let mut virt = mandos::Virtual::conecta();
    let (stadia, steam) = (stadia::arranca(), steam::arranca());
    let mut cara = bandeja::Cara::Parado;
    let mut jugando = false;
    let mut puerta = Gate::Off;
    let mut f11 = false;
    let mut vibra_hasta = 0;
    // Las que faltan por empezar, y desde cuándo puede la siguiente.
    let (mut faltan, mut siguiente) = (0u8, 0i64);
    // Lo último mandado, y a cuál.
    let mut vibrando: Option<(Quien, (u8, u8))> = None;
    loop {
        let t = Instant::now();
        let now = ahora();
        if let Ok(v) = virt.as_mut() {
            v.busca_slot();
        }
        let slot_virtual = virt.as_ref().ok().and_then(|v| v.slot);
        // Primero los que se leen directamente, el último que se haya tocado. Si no, el primer mando XInput que no sea el
        // virtual; hasta saber cuál es el virtual, ninguno: podría leerse a sí mismo.
        let directos = [(Quien::Stadia, stadia.pad()), (Quien::Steam, steam.pad())];
        let directo = directos.into_iter().filter_map(|(q, p)| p.map(|(p, t)| (q, p, t))).max_by_key(|x| x.2);
        let real: Option<(Quien, Pad)> = match directo {
            Some((q, p, _)) => Some((q, p)),
            None if virt.is_ok() && slot_virtual.is_none() => None,
            None => mandos::real(slot_virtual).map(|(i, p)| (Quien::Xbox(i), p)),
        };
        let abierto = app.abierto.ahora();
        let c = app.config.lock().unwrap().for_game(abierto);
        raton::VELOCIDAD.store(if c.pad_mouse { (c.pad_mouse_speed * 100.0) as u32 } else { 0 }, std::sync::atomic::Ordering::Relaxed);
        let belt = match app.sim.lock().unwrap().as_mut() {
            Some(s) => Some(s.tick(now)),
            None => app.enlace.lock().unwrap().belt,
        };
        let game = app.juego.ultimo();
        let simulada = app.sim.lock().unwrap().is_some();
        let activo = abierto.is_some() || c.any_game || simulada;
        let pulsado = app.abierto.f11();
        if pulsado && !f11 {
            let h = handle.clone();
            std::thread::spawn(move || panel::cambia(&h, !panel::abierto(&h)));
        }
        f11 = pulsado;
        let antes = puerta;
        puerta = puerta.step(activo, belt, app.enlace.lock().unwrap().guiada);
        if puerta != antes {
            // Cerrando, la para como el botón; ya parada, la suelta.
            app.motor.lock().unwrap().set_paused(puerta == Gate::Closing);
            if puerta == Gate::On {
                app.sesion.lock().unwrap().start_from(belt.map_or(0.0, |b| b.meters));
            }
            if antes == Gate::On {
                let h = handle.clone();
                std::thread::spawn(move || panel::cambia(&h, false));
            }
        }
        // Sin juego, el motor no ve la cinta: el mando pasa tal cual y no se le pide nada.
        let suya = belt.filter(|_| puerta != Gate::Off);
        let andando = app.enlace.lock().unwrap().andando();
        let out = {
            let mut m = app.motor.lock().unwrap();
            m.seen = andando;
            m.step(now, real.map(|r| r.1), suya, game, &c)
        };
        app.juego.pon(out.character, c.tilt.meters);
        if abierto.is_some() != jugando {
            jugando = !jugando;
            if jugando && c.hide_in_game {
                bandeja::esconde(&handle);
            }
            if jugando && c.panel_in_game {
                let h = handle.clone();
                std::thread::spawn(move || panel::cambia(&h, true));
            }
        }
        let ahora_cara = match belt.map(|b| b.phase) {
            _ if app.motor.lock().unwrap().hands => bandeja::Cara::ManosLibres,
            Some(Phase::Running | Phase::Countdown | Phase::Stopping) => bandeja::Cara::Andando,
            _ => bandeja::Cara::Parado,
        };
        if ahora_cara != cara {
            cara = ahora_cara;
            bandeja::pon(&handle, cara);
        }
        {
            let va = app.motor.lock().unwrap().real;
            let mut s = app.sesion.lock().unwrap();
            s.step(now, suya, va, abierto);
        }
        let error = match virt.as_mut() {
            Ok(v) => v.manda(&out.pad).err(),
            Err(e) => Some(e.clone()),
        };
        for o in &out.orders {
            match app.sim.lock().unwrap().as_mut() {
                Some(s) => s.order(*o, now),
                None => {
                    let _ = app.ordenes.send(*o);
                }
            }
        }
        if real.is_none() {
            vibrando = None;
        }
        if let Some(cual) = out.beep.filter(|_| c.beep) {
            // Tarda lo que dura: fuera del bucle.
            std::thread::spawn(move || unsafe {
                let notas: &[u32] = match cual {
                    Beep::HandsOn => &[1200],
                    Beep::HandsOff => &[500],
                    Beep::Tired => &[800, 600, 400],
                };
                for n in notas {
                    let _ = windows::Win32::System::Diagnostics::Debug::Beep(*n, 120);
                }
            });
        }
        faltan = faltan.max(out.rumble);
        if faltan > 0 && now >= siguiente {
            faltan -= 1;
            (vibra_hasta, siguiente) = (now + VIBRA, now + VIBRA + ENTRE);
        }
        // Los avisos de BodyLink, por encima de lo que vibre el juego. Solo se manda cuando cambia algo.
        let juego = virt.as_ref().map_or((0, 0), |v| v.vibra_juego());
        let quiere = if now < vibra_hasta { (180, 180) } else { juego };
        if let Some((q, _)) = real && vibrando != Some((q, quiere)) {
            let vibra = |q, v| match q {
                Quien::Xbox(i) => mandos::vibra(i, v),
                Quien::Stadia => stadia.vibra(v),
                Quien::Steam => steam.vibra(v),
            };
            // Al cambiar de mando, el de antes se calla.
            if let Some((antes, _)) = vibrando && antes != q {
                vibra(antes, (0, 0));
            }
            vibra(q, quiere);
            vibrando = Some((q, quiere));
        }
        {
            let mut v = app.vivo.lock().unwrap();
            v.real = real.map(|r| r.1);
            v.fuente = real.map(|r| match r.0 { Quien::Stadia => "Stadia", Quien::Steam => "Steam Controller", Quien::Xbox(_) => "Xbox" }.to_string());
            v.steam = directos[1].1.is_some();
            v.virtual_pad = out.pad;
            v.virtual_slot = slot_virtual;
            v.virtual_error = error;
            v.vibra_juego = juego;
            v.game = game;
            v.abierto = abierto;
            v.activo = activo;
            v.belt = belt;
            v.nota = out.note.map(str::to_string);
            for o in &out.orders {
                v.ordenes.insert(0, match o {
                    Order::Set { speed, incline } => format!("{speed:.1} km/h, {incline:.0} %").replace('.', ","),
                    Order::Start => "Arrancar".into(),
                    Order::Stop => "Parar".into(),
                });
                v.ordenes.truncate(8);
            }
        }
        std::thread::sleep(Duration::from_millis(1000 / HZ).saturating_sub(t.elapsed()));
    }
}

#[tauri::command]
fn estado(app: tauri::State<App>) -> Value {
    let v = app.vivo.lock().unwrap();
    let e = app.enlace.lock().unwrap().clone();
    let m = app.motor.lock().unwrap().clone();
    let sim = app.sim.lock().unwrap().is_some();
    json!({ "vivo": *v, "enlace": e, "motor": m, "sim": sim })
}

/// Lo de la sesión, con las curvas ya reducidas para dibujarlas.
#[tauri::command]
fn sesion(app: tauri::State<App>) -> Value {
    let s = app.sesion.lock().unwrap();
    json!({ "total": *s, "points": s.curve(480) })
}

#[tauri::command]
fn sesion_nueva(app: tauri::State<App>) {
    app.sesion.lock().unwrap().reset();
}

#[tauri::command]
fn config(app: tauri::State<App>) -> Config {
    app.config.lock().unwrap().clone()
}

#[tauri::command]
fn guarda_config(app: tauri::State<App>, config: Config) -> Result<Config, String> {
    let c = config.fixed();
    *app.config.lock().unwrap() = c.clone();
    guarda(&app)?;
    Ok(c)
}

/// Los juegos conocidos y, al final, los demás (`""`): los ajustes que usa cada uno, si ha cambiado algo, y sus predeterminados.
#[tauri::command]
fn juegos(app: tauri::State<App>) -> Value {
    let c = app.config.lock().unwrap();
    let juegos = GAMES.iter().map(|(id, name, _, who)| (*id, *name, *who)).chain([("", "Los demás juegos", "El personaje")]);
    juegos.map(|(id, name, who)| json!({ "id": id, "name": name, "who": who, "changed": c.changed(id), "tuning": c.tuning(id), "base": c.base(id), "factory": c.defaults.contains_key(id).then(|| c.factory(id)) })).collect()
}

#[tauri::command]
fn con_windows(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
fn pon_con_windows(app: AppHandle, on: bool) -> Result<bool, String> {
    let a = app.autolaunch();
    if on { a.enable() } else { a.disable() }.map_err(|e| e.to_string())?;
    con_windows(app)
}

#[tauri::command]
fn pausa(app: tauri::State<App>, on: bool) {
    app.motor.lock().unwrap().set_paused(on);
}

/// La cinta simulada, en lugar de la de verdad.
#[tauri::command]
fn simula(app: tauri::State<App>, on: bool) {
    let rate = app.config.lock().unwrap().belt_rate;
    *app.sim.lock().unwrap() = on.then(|| Sim::new(rate, ahora()));
    if !on {
        app.motor.lock().unwrap().test_stick = None;
    }
}

/// Para medir a cuánto va el personaje con cada inclinación del stick: solo con la cinta simulada.
#[tauri::command]
fn fija_stick(app: tauri::State<App>, valor: Option<f64>, gatillos: Option<bool>) {
    let simulada = app.sim.lock().unwrap().is_some();
    let mut m = app.motor.lock().unwrap();
    m.test_stick = valor.filter(|v| simulada && (0.0..=1.0).contains(v));
    m.test_grip = gatillos.unwrap_or(false) && m.test_stick.is_some();
}

/// Los botones de la cinta simulada, como los de la de verdad.
#[tauri::command]
fn boton_sim(app: tauri::State<App>, cual: String) {
    if let Some(s) = app.sim.lock().unwrap().as_mut() {
        match cual.as_str() {
            "arrancar" => s.start(ahora()),
            "mas" => s.nudge(0.5),
            "menos" => s.nudge(-0.5),
            _ => s.pause(ahora()),
        }
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            bandeja::muestra(app);
        }))
        .plugin(tauri_plugin_window_state::Builder::new().with_state_flags(VENTANA).with_denylist(&[panel::ID]).build())
        // Con Windows, siempre escondido.
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec![OCULTO])))
        // Cerrar la ventana la esconde, si no se ha pedido otra cosa: el juego se quedaría sin mando y la cinta, sin control.
        .on_window_event(|w, e| {
            // El panel se cierra sin más.
            if w.label() != "main" {
                return;
            }
            // Al dejar de usarla, además de al salir: si algo cerrara BodyLink de golpe, se perdería.
            if matches!(e, tauri::WindowEvent::Focused(false) | tauri::WindowEvent::CloseRequested { .. }) {
                let _ = w.app_handle().save_window_state(VENTANA);
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                let app = w.app_handle().clone();
                if app.state::<App>().config.lock().unwrap().close_hides {
                    let _ = w.hide();
                } else {
                    std::thread::spawn(move || bandeja::sal(&app));
                }
            }
        })
        .setup(|app| {
            let ruta = app.path().app_config_dir()?.join("config.json");
            let config = std::fs::read_to_string(&ruta).ok().and_then(|t| serde_json::from_str::<Config>(&t).ok()).unwrap_or_default().fixed();
            let escondido = config.start_hidden;
            let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
            app.manage(App {
                motor: Mutex::new(Motor::new()), config: Mutex::new(config), ruta, enlace: Default::default(), vivo: Default::default(),
                sim: Mutex::new(None), ordenes: tx, juego: juego::Juego::arranca(), abierto: proceso::Abierto::arranca(), sesion: Default::default(),
            });
            tauri::async_runtime::spawn(enlace::vigila(app.handle().clone(), rx));
            bandeja::crea(app)?;
            if !escondido && !std::env::args().any(|a| a == OCULTO) {
                bandeja::muestra(app.handle());
            }
            let h = app.handle().clone();
            std::thread::spawn(move || bucle(h));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![estado, config, guarda_config, sesion, sesion_nueva, panel::panel, panel::pantallas, panel::mueve_panel, juegos, con_windows, pon_con_windows, pausa, simula, fija_stick, boton_sim, hidhide::oculto])
        .run(tauri::generate_context!())
        .expect("no se ha podido abrir BodyLink");
}

//! El enlace con K-Fitness (`docs/enlace.md` de su repo): 127.0.0.1:7111, una línea de JSON por mensaje. K-Fitness
//! tiene la única conexión con la cinta; aquí llegan sus datos y de aquí salen las órdenes.

use std::time::Duration;

use bodylink_core::{Belt, Order, Phase};
use serde::Deserialize;
use tauri::{AppHandle, Manager};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpStream,
    sync::mpsc::UnboundedReceiver,
};

use crate::{App, ahora};

const ADDR: &str = "127.0.0.1:7111";

/// Lo que se sabe del enlace, para la pantalla.
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Estado {
    /// K-Fitness está abierto y conectado.
    pub kfitness: bool,
    /// K-Fitness ve la cinta.
    pub cinta: bool,
    /// Hay una sesión guiada de K-Fitness llevando la cinta: no acepta órdenes.
    pub guiada: bool,
    pub belt: Option<Belt>,
    /// La última respuesta de error de K-Fitness.
    pub error: Option<String>,
    /// Lo que ve la cámara de la cinta, si alguien anda en ella, y cuándo lo dijo (`ahora`).
    pub camara: Option<bool>,
    pub camara_at: i64,
}

impl Estado {
    /// Lo de la cámara, si es reciente: llega con cada dato de la cinta en marcha.
    pub fn andando(&self) -> Option<bool> {
        self.camara.filter(|_| ahora() - self.camara_at < 3000)
    }
}

#[derive(Deserialize)]
struct Datos {
    #[serde(default)]
    connected: bool,
    #[serde(default)]
    phase: Option<Phase>,
    #[serde(default)]
    speed: f64,
    #[serde(default)]
    incline: f64,
    #[serde(default)]
    meters: f64,
    #[serde(default)]
    seconds: i64,
}

fn cinta(d: &Datos) -> Option<Belt> {
    d.connected.then(|| Belt { phase: d.phase.unwrap_or_default(), speed: d.speed, incline: d.incline, meters: d.meters, seconds: d.seconds, at: ahora() })
}

fn lee(handle: &AppHandle, linea: &str) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(linea) else { return };
    let app = handle.state::<App>();
    let mut e = app.enlace.lock().unwrap();
    match v["type"].as_str() {
        Some("hello") => {
            e.cinta = v["devices"]["treadmill"].as_bool().unwrap_or(false);
            e.guiada = v["guided"].as_bool().unwrap_or(false);
            e.belt = serde_json::from_value::<Datos>(v["treadmill"].clone()).ok().and_then(|d| cinta(&d));
        }
        Some("treadmill") => {
            if let Ok(d) = serde_json::from_value::<Datos>(v) {
                e.cinta = d.connected;
                e.belt = cinta(&d);
            }
        }
        Some("steps") => (e.camara, e.camara_at) = (v["walking"].as_bool(), ahora()),
        Some("error") => e.error = v["error"].as_str().map(str::to_string),
        Some("ok") => {
            // La respuesta a `status`, que se pregunta cada poco: si K-Fitness lleva ahora una sesión guiada. No dice nada de
            // las órdenes, así que el último error se queda.
            match v["result"]["guided"].as_bool() {
                Some(g) => e.guiada = g,
                None => e.error = None,
            }
        }
        // Lo que no se conoce, se ignora: así K-Fitness puede ampliar el enlace.
        _ => {}
    }
}

pub async fn vigila(handle: AppHandle, mut ordenes: UnboundedReceiver<Order>) {
    loop {
        if let Ok(s) = TcpStream::connect(ADDR).await {
            let _ = s.set_nodelay(true);
            handle.state::<App>().enlace.lock().unwrap().kfitness = true;
            let (r, mut w) = s.into_split();
            let mut lineas = BufReader::new(r).lines();
            // K-Fitness apunta aparte lo andado jugando: se le dice al conectar y cuando cambia.
            let mut jugando = false;
            let mut mira = tokio::time::interval(Duration::from_secs(1));
            let mut vueltas = 0u32;
            loop {
                tokio::select! {
                    l = lineas.next_line() => match l {
                        Ok(Some(l)) => lee(&handle, &l),
                        _ => break,
                    },
                    _ = mira.tick() => {
                        vueltas += 1;
                        if vueltas % 5 == 0 && w.write_all(b"{\"cmd\":\"status\"}\n").await.is_err() {
                            break;
                        }
                        let j = handle.state::<App>().abierto.ahora().is_some();
                        if j != jugando {
                            jugando = j;
                            if w.write_all(format!("{{\"cmd\":\"playing\",\"on\":{j}}}\n").as_bytes()).await.is_err() {
                                break;
                            }
                        }
                    }
                    o = ordenes.recv() => {
                        let Some(o) = o else { return };
                        let Ok(texto) = serde_json::to_string(&o) else { continue };
                        if w.write_all(format!("{texto}\n").as_bytes()).await.is_err() {
                            break;
                        }
                    }
                }
            }
            *handle.state::<App>().enlace.lock().unwrap() = Estado::default();
        }
        // Sin K-Fitness, las órdenes que lleguen no sirven de nada.
        while ordenes.try_recv().is_ok() {}
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
}

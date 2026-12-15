//! Lo que cuenta el juego por su registro (kcd.log), que escribe el mod de BodyLink (`mods/kcd2`), y lo que se le dice al
//! mod: un archivo de Lua en su carpeta, que lee diez veces por segundo. Es la única entrada que tiene un mod.

use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::PathBuf,
    process::Command,
    os::windows::process::CommandExt,
    sync::{Arc, Mutex},
    time::Duration,
};

use bodylink_core::game::{Game, Reader};

use crate::ahora;

const LOG: &str = r"steamapps\common\KingdomComeDeliverance2\kcd.log";
/// El mod escribe al menos cada 2 segundos: si calla más, el juego está cerrado o en un menú.
const CALLADO: i64 = 5000;

/// Cada cuánto se escribe aunque no cambie nada: si el mod deja de ver cambios, quita el tope.
const PULSO: i64 = 500;

#[derive(Default)]
struct Estado {
    ultimo: Option<Game>,
    tope: Option<f64>,
}

#[derive(Clone, Default)]
pub struct Juego(Arc<Mutex<Estado>>);

/// El registro del juego, en la biblioteca de Steam en que esté instalado.
fn busca() -> Option<PathBuf> {
    // La carpeta de Steam, del registro de Windows.
    let r = Command::new("reg").args(["query", r"HKCU\Software\Valve\Steam", "/v", "SteamPath"]).creation_flags(0x0800_0000).output().ok()?;
    let t = String::from_utf8_lossy(&r.stdout).to_string();
    let steam = PathBuf::from(t.split("REG_SZ").nth(1)?.trim());
    let vdf = std::fs::read_to_string(steam.join(r"steamapps\libraryfolders.vdf")).ok()?;
    vdf.lines().filter_map(|l| l.trim().strip_prefix("\"path\"")).map(|p| PathBuf::from(p.trim().trim_matches('"').replace(r"\\", r"\")).join(LOG)).find(|p| p.exists())
}

impl Juego {
    pub fn arranca() -> Self {
        let j = Self::default();
        let otro = j.clone();
        std::thread::spawn(move || otro.hilo());
        j
    }

    /// Lo último, si el juego sigue contando.
    pub fn ultimo(&self) -> Option<Game> {
        self.0.lock().unwrap().ultimo.filter(|g| ahora() - g.at < CALLADO)
    }

    /// ¿Se está jugando? Un menú, donde el mod calla, sigue siendo jugar.
    pub fn jugando(&self) -> bool {
        self.0.lock().unwrap().ultimo.is_some_and(|g| ahora() - g.at < 60_000)
    }

    /// El tope de velocidad del personaje (km/h), o `None` para dejarle como es.
    pub fn pon_tope(&self, kmh: Option<f64>) {
        self.0.lock().unwrap().tope = kmh;
    }

    fn hilo(&self) {
        let ruta = loop {
            match busca() {
                Some(r) => break r,
                None => std::thread::sleep(Duration::from_secs(30)),
            }
        };
        let mut lector = Reader::default();
        // Lo que ya hubiera escrito es viejo.
        let mut pos = std::fs::metadata(&ruta).map_or(0, |m| m.len());
        let mut resto = Vec::new();
        let mod_dir = ruta.parent().map(|p| p.join(r"Mods\bodylink")).unwrap_or_default();
        let (mut dicho, mut pulso) = ((String::new(), i64::MIN / 2), 0u32);
        loop {
            std::thread::sleep(Duration::from_millis(40));
            if self.ultimo().is_some() {
                // En metros por segundo; 150 es lo que trae el juego. El Lua del juego solo guarda unas 7 cifras: `n`, corto.
                let tope = self.0.lock().unwrap().tope.map_or("150".to_string(), |v| format!("{:.2}", v / 3.6));
                let t = ahora();
                if t - dicho.1 >= if tope == dicho.0 { PULSO } else { 80 } {
                    pulso = (pulso + 1) % 10_000;
                    let tmp = mod_dir.join("orden.tmp");
                    let texto = format!("BodyLink.tope = {tope} BodyLink.n = {pulso}\n");
                    // Si el juego lo está leyendo justo ahora, en la siguiente vuelta.
                    if std::fs::write(&tmp, texto).and_then(|()| std::fs::rename(&tmp, mod_dir.join("orden.lua"))).is_ok() {
                        dicho = (tope, t);
                    }
                }
            }
            let Ok(mut f) = File::open(&ruta) else { continue };
            let largo = f.metadata().map_or(0, |m| m.len());
            if largo < pos {
                // El juego se ha vuelto a abrir: registro nuevo.
                (pos, resto) = (0, Vec::new());
            }
            if largo == pos || f.seek(SeekFrom::Start(pos)).is_err() {
                continue;
            }
            let Ok(n) = f.read_to_end(&mut resto) else { continue };
            pos += n as u64;
            // El juego escribe el salto de línea delante de la siguiente, así que la última puede estar entera sin él:
            // se sabe por su «t=», que va al final. Cortada a medias, se espera al resto.
            let texto = String::from_utf8_lossy(&resto).to_string();
            let mut media = None;
            for l in texto.lines() {
                media = (l.contains("[BodyLink] pos") && !l.contains(" t=")).then(|| l.to_string());
                if media.is_none() && let Some(g) = lector.line(l, ahora()) {
                    self.0.lock().unwrap().ultimo = Some(g);
                }
            }
            resto = media.unwrap_or_default().into_bytes();
        }
    }
}

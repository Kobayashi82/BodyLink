//! Lo que cuenta el juego por su registro (kcd.log), que escribe el mod de BodyLink (`mods/kcd2`).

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

#[derive(Clone, Default)]
pub struct Juego(Arc<Mutex<Option<Game>>>);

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
        self.0.lock().unwrap().filter(|g| ahora() - g.at < CALLADO)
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
        loop {
            std::thread::sleep(Duration::from_millis(40));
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
                    *self.0.lock().unwrap() = Some(g);
                }
            }
            resto = media.unwrap_or_default().into_bytes();
        }
    }
}

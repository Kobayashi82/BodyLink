//! Lo que cuentan los mods de BodyLink, y lo que se les dice:
//! - Kingdom Come: Deliverance II (`mods/kcd2`) escribe en su registro (kcd.log) y lee un archivo de Lua en su carpeta, diez
//!   veces por segundo. Es la única entrada que tiene un mod.
//! - Red Dead Redemption 2 (`mods/rdr2`) habla por UDP en 127.0.0.1:7113, con las mismas líneas.
//! - Death Stranding no tiene mod: se lee su memoria (`ds.rs`) y se hacen las mismas líneas. Ahí no hay tope que poner.

use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    net::{SocketAddr, UdpSocket},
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
    /// En cuántos metros mirar la cuesta.
    metros: Option<f64>,
}

#[derive(Clone, Default)]
pub struct Juego(Arc<Mutex<Estado>>);

/// El registro del juego, en la biblioteca de Steam en que esté instalado.
fn busca() -> Option<PathBuf> {
    en_steam(LOG)
}

/// Algo dentro de `steamapps` de la biblioteca de Steam que lo tenga.
fn en_steam(dentro: &str) -> Option<PathBuf> {
    // La carpeta de Steam, del registro de Windows.
    let r = Command::new("reg").args(["query", r"HKCU\Software\Valve\Steam", "/v", "SteamPath"]).creation_flags(0x0800_0000).output().ok()?;
    let t = String::from_utf8_lossy(&r.stdout).to_string();
    let steam = PathBuf::from(t.split("REG_SZ").nth(1)?.trim());
    let vdf = std::fs::read_to_string(steam.join(r"steamapps\libraryfolders.vdf")).ok()?;
    vdf.lines().filter_map(|l| l.trim().strip_prefix("\"path\"")).map(|p| PathBuf::from(p.trim().trim_matches('"').replace(r"\\", r"\")).join(dentro)).find(|p| p.exists())
}

impl Juego {
    pub fn arranca() -> Self {
        let j = Self::default();
        let otro = j.clone();
        std::thread::spawn(move || otro.hilo());
        let otro = j.clone();
        std::thread::spawn(move || otro.red());
        for d in [&crate::ds::DS1, &crate::ds::DS2] {
            let otro = j.clone();
            std::thread::spawn(move || otro.ds(d));
        }
        j
    }

    /// Lo último, si el juego sigue contando.
    pub fn ultimo(&self) -> Option<Game> {
        self.0.lock().unwrap().ultimo.filter(|g| ahora() - g.at < CALLADO)
    }

    /// El tope de velocidad del personaje (km/h), o `None` para dejarle como es, y en cuántos metros mirar la cuesta.
    pub fn pon(&self, kmh: Option<f64>, metros: f64) {
        let mut e = self.0.lock().unwrap();
        (e.tope, e.metros) = (kmh, Some(metros));
    }

    fn lee(&self, lector: &mut Reader, linea: &str) -> Option<Game> {
        let mut e = self.0.lock().unwrap();
        lector.meters = e.metros;
        let g = lector.line(linea, ahora())?;
        e.ultimo = Some(g);
        Some(g)
    }

    /// Los Death Stranding: cuatro veces por segundo, de su memoria. Solo con la compilación para la que se conocen las
    /// direcciones; lo que pasa queda en `%APPDATA%\com.kobayashi82.bodylink\ds.log` (y `ds2.log`).
    fn ds(&self, d: &'static crate::ds::Leido) {
        let manifiesto = format!(r"steamapps\appmanifest_{}.acf", d.app);
        let mut log: Option<std::fs::File>;
        let apunta = |log: &mut Option<std::fs::File>, s: &str| {
            use std::io::Write;
            if let Some(l) = log.as_mut() {
                let _ = writeln!(l, "{s}");
            }
        };
        loop {
            std::thread::sleep(Duration::from_secs(2));
            let Some(p) = crate::memoria::Proceso::abre(d.exe) else { continue };
            log = std::env::var_os("APPDATA").and_then(|a| std::fs::File::create(PathBuf::from(a).join(r"com.kobayashi82.bodylink").join(d.log)).ok());
            let build = en_steam(&manifiesto).and_then(|m| std::fs::read_to_string(m).ok()).and_then(|t| {
                t.lines().find_map(|l| l.trim().strip_prefix("\"buildid\"").map(|v| v.trim().trim_matches('"').to_string()))
            });
            apunta(&mut log, &format!("{} abierto (pid {}, compilación {build:?})", d.nombre, p.pid));
            if build.as_deref() != Some(d.build) {
                apunta(&mut log, &format!("no es la {}: no se lee", d.build));
                while crate::memoria::Proceso::abre(d.exe).is_some_and(|o| o.pid == p.pid) {
                    std::thread::sleep(Duration::from_secs(5));
                }
                continue;
            }
            let (mut lector, desde) = (Reader::default(), std::time::Instant::now());
            let mut fallos = 0;
            while fallos < 40 {
                std::thread::sleep(Duration::from_millis(250));
                let Some(s) = (d.lee)(&p) else {
                    // En el menú o cargando no hay jugador; cerrado, ya no se lee nada.
                    fallos += p.lee::<u8>(p.base).is_none() as i32 * 10;
                    continue;
                };
                fallos = 0;
                let [x, y, z] = s.pos;
                let h = s.rumbo.map_or(String::new(), |h| format!(" h={h:.0}"));
                let a = s.aguante.map_or(String::new(), |a| format!(" s={:.1}", a * 100.0));
                let linea = format!("[BodyLink] pos {x:.2} {y:.2} {z:.2} c=0 d=0 m={}{h}{a} t={:.3}", s.vehiculo as u8, desde.elapsed().as_secs_f64());
                if let Some(g) = self.lee(&mut lector, &linea) {
                    apunta(&mut log, &format!("{linea} v={:.1}", g.speed));
                }
            }
            apunta(&mut log, "cerrado");
        }
    }

    /// El de Red Dead Redemption 2: una línea cada cuarto de segundo, y se le contesta con el tope. Si cambia, al momento.
    fn red(&self) {
        let red = loop {
            match UdpSocket::bind("127.0.0.1:7113") {
                Ok(r) => break r,
                Err(_) => std::thread::sleep(Duration::from_secs(5)),
            }
        };
        let _ = red.set_read_timeout(Some(Duration::from_millis(40)));
        let mut lector = Reader::default();
        let mut buf = [0u8; 512];
        let mut quien: Option<SocketAddr> = None;
        let mut dicho: Option<Option<f64>> = None;
        loop {
            if let Ok((n, de)) = red.recv_from(&mut buf) {
                if quien != Some(de) {
                    // El juego se ha vuelto a abrir.
                    lector = Reader::default();
                }
                quien = Some(de);
                self.lee(&mut lector, &String::from_utf8_lossy(&buf[..n]));
                dicho = None;
            }
            let Some(de) = quien.filter(|_| self.ultimo().is_some()) else { continue };
            let tope = self.0.lock().unwrap().tope;
            if dicho != Some(tope) {
                let t = tope.map_or("libre".to_string(), |v| format!("tope {v:.2}"));
                if red.send_to(t.as_bytes(), de).is_ok() {
                    dicho = Some(tope);
                }
            }
        }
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
                if media.is_none() {
                    self.lee(&mut lector, l);
                }
            }
            resto = media.unwrap_or_default().into_bytes();
        }
    }
}

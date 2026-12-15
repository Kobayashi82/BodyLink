//! BodyLink para Red Dead Redemption 2: un plugin de Script Hook RDR2 (`BodyLink.asi`, junto a `RDR2.exe`).
//!
//! Hace lo mismo que el mod de Kingdom Come: cada cuarto de segundo cuenta a BodyLink dónde está Arthur y qué hace, y le pone
//! la velocidad que pide BodyLink. Aquí se habla por UDP en el propio PC (127.0.0.1:7113), no por archivos.
//!
//!   del juego:    [BodyLink] pos <x> <y> <z> c=<combate> d=<sin control> m=<a caballo> h=<rumbo> s=<aguante> v=<m/s> t=<s>
//!   de BodyLink:  tope <km/h>   o   libre
//!
//! Con `tope`, Arthur no pasa de esa velocidad (su «move blend ratio», de 0 a 3: quieto, andar, correr y esprintar). Más
//! rápido de lo que piden los mandos no se le puede hacer ir (probado con el mínimo y con el deseado): la marcha la da
//! BodyLink con el mando virtual (stick a fondo, A mantenido para correr, A seguido para esprintar) y esto la recorta. Si BodyLink calla 1,5 segundos, lo deja como estaba. Solo a pie: a caballo, nadando,
//! cayendo o trepando, nada. Lo que va pasando queda en `%APPDATA%\com.kobayashi82.bodylink\rdr2.log`
//! (la carpeta del juego no deja escribir).

use std::{
    ffi::c_void,
    fs::File,
    io::Write,
    net::UdpSocket,
    sync::atomic::{AtomicPtr, Ordering},
    time::{Duration, Instant},
};

const BODYLINK: &str = "127.0.0.1:7113";
const CADA: Duration = Duration::from_millis(250);
const CALLADO: Duration = Duration::from_millis(1500);
/// Ratio y m/s de Arthur en llano, medidos con él andando, corriendo y esprintando (2026-12-15). Lo que da el propio juego
/// (`COMPUTE_*`) le hacía ir un 25-30 % más lento de lo pedido.
const TABLA: [(f32, f32); 8] = [(0.0, 0.0), (1.0, 1.34), (1.26, 1.78), (1.31, 1.86), (1.58, 2.67), (1.67, 3.22), (1.82, 4.14), (3.0, 6.78)];

#[link(name = "ScriptHookRDR2", kind = "raw-dylib")]
unsafe extern "C" {
    #[link_name = "?scriptRegister@@YAXPEAUHINSTANCE__@@P6AXXZ@Z"]
    fn scriptRegister(module: *mut c_void, main: extern "C" fn());
    #[link_name = "?scriptUnregister@@YAXPEAUHINSTANCE__@@@Z"]
    fn scriptUnregister(module: *mut c_void);
    #[link_name = "?scriptWait@@YAXK@Z"]
    fn scriptWait(ms: u32);
    #[link_name = "?nativeInit@@YAX_K@Z"]
    fn nativeInit(hash: u64);
    #[link_name = "?nativePush64@@YAX_K@Z"]
    fn nativePush64(v: u64);
    #[link_name = "?nativeCall@@YAPEA_KXZ"]
    fn nativeCall() -> *mut u64;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn DisableThreadLibraryCalls(module: *mut c_void) -> i32;
}

static MODULO: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

#[unsafe(no_mangle)]
extern "system" fn DllMain(module: *mut c_void, reason: u32, _: *mut c_void) -> i32 {
    match reason {
        1 => unsafe {
            DisableThreadLibraryCalls(module);
            MODULO.store(module, Ordering::Relaxed);
            scriptRegister(module, principal);
        },
        0 => unsafe { scriptUnregister(module) },
        _ => {}
    }
    1
}

/// Una función del juego, por su hash (alloc8or/rdr3-nativedb-data).
fn llama<R: Copy>(hash: u64, args: &[u64]) -> R {
    unsafe {
        nativeInit(hash);
        for a in args {
            nativePush64(*a);
        }
        *(nativeCall() as *const R)
    }
}

fn si(hash: u64, args: &[u64]) -> bool {
    llama::<i32>(hash, args) != 0
}

fn f(v: f32) -> u64 {
    v.to_bits() as u64
}

fn ped(p: i32) -> u64 {
    p as u32 as u64
}

/// Los vectores vienen como tres números con hueco detrás de cada uno.
fn vector(hash: u64, args: &[u64]) -> [f32; 3] {
    let v = llama::<[f32; 6]>(hash, args);
    [v[0], v[2], v[4]]
}

const PLAYER_ID: u64 = 0x217E9DC48139933D;
const PLAYER_PED_ID: u64 = 0x096275889B8E0EE0;
const DOES_ENTITY_EXIST: u64 = 0xD42BD6EB2E0F1677;
const GET_ENTITY_COORDS: u64 = 0xA86D5F069399F44D;
const GET_ENTITY_FORWARD_VECTOR: u64 = 0x2412D9C05BB09B97;
const GET_ENTITY_SPEED: u64 = 0xFB6BA510A533DF81;
const GET_GAME_TIMER: u64 = 0x4F67E8ECA7D3F667;
const IS_PED_ON_MOUNT: u64 = 0x460BC76A0E10655E;
const IS_PED_IN_ANY_VEHICLE: u64 = 0x997ABD671D25CA0B;
const IS_PED_ON_FOOT: u64 = 0x01FEE67DB37F59B2;
const IS_PED_SWIMMING: u64 = 0x9DE327631295B4C2;
const IS_PED_FALLING: u64 = 0xFB92A102F1C4DFA3;
const IS_PED_CLIMBING: u64 = 0x53E8CB4F48BFE623;
const IS_PED_RAGDOLL: u64 = 0x47E4E977581C5B55;
const IS_PED_IN_MELEE_COMBAT: u64 = 0x4E209B2C1EAD5159;
const IS_PED_SHOOTING: u64 = 0x34616828CD07F1A1;
const IS_PLAYER_FREE_AIMING: u64 = 0x936F967D4BE1CE9D;
const IS_PLAYER_TARGETTING_ANYTHING: u64 = 0x4605C66E0F935F83;
const IS_PLAYER_CONTROL_ON: u64 = 0x7964097FCE4C244B;
const IS_PED_USING_ANY_SCENARIO: u64 = 0x57AB4A3080F85143;
const GET_PED_STAMINA_NORMALIZED: u64 = 0x22F2A386D43048A9;
const SET_PED_MAX_MOVE_BLEND_RATIO: u64 = 0x433083750C5E064A;
const SET_PED_MIN_MOVE_BLEND_RATIO: u64 = 0x01A898D26E2333DD;
const SET_PED_DESIRED_MOVE_BLEND_RATIO: u64 = 0x1E982AC8716912C5;
/// Los dos que pasan de «move blend ratio» a m/s y al revés. Su nombre y su descripción no casan: se prueban al empezar.
const COMPUTE_A: u64 = 0x46BF2A810679D6E6;
const COMPUTE_B: u64 = 0xCA95924C893A0C91;

struct Mod {
    log: Option<File>,
    red: Option<UdpSocket>,
    /// km/h que pide BodyLink, y cuándo habló por última vez.
    tope: Option<f64>,
    oido: Instant,
    puesto: bool,
    enviado: Instant,
    /// Lo que dice el juego que va a cada ratio, solo para el registro: no casa con lo que va de verdad.
    marchas: Option<[f32; 4]>,
    /// Lo que se suma al ratio de la tabla, aprendido de la velocidad de verdad, y la última imagen.
    ajuste: f32,
    antes: Instant,
}

impl Mod {
    fn apunta(&mut self, s: &str) {
        if let Some(l) = self.log.as_mut() {
            let _ = writeln!(l, "{s}");
        }
    }

    /// m/s a cada ratio: del que de valores con sentido (crecientes, de andar a esprintar).
    fn mide(&mut self, p: i32) {
        let prueba = |h: u64| [1.0f32, 2.0, 3.0].map(|r| llama::<f32>(h, &[ped(p), f(r)]));
        let (a, b) = (prueba(COMPUTE_A), prueba(COMPUTE_B));
        self.apunta(&format!("prueba marchas A={a:?} B={b:?}"));
        let vale = |s: [f32; 3]| s[0] > 0.5 && s[0] < 4.0 && s[1] > s[0] && s[2] > s[1] && s[2] < 15.0;
        let s = if vale(a) { a } else if vale(b) { b } else { [1.6, 4.0, 6.5] };
        self.marchas = Some([0.0, s[0], s[1], s[2]]);
        self.apunta(&format!("marchas {:?} (km/h: {:.1} {:.1} {:.1})", self.marchas, s[0] * 3.6, s[1] * 3.6, s[2] * 3.6));
    }

    /// El ratio que da esta velocidad (m/s), con la tabla medida en llano, más lo aprendido mirando cómo va de verdad.
    fn ratio(&self, ms: f32) -> f32 {
        let mut r = 3.0;
        for w in TABLA.windows(2) {
            let ((r0, s0), (r1, s1)) = (w[0], w[1]);
            if ms <= s1 {
                r = r0 + (r1 - r0) * ((ms - s0) / (s1 - s0)).max(0.0);
                break;
            }
        }
        r + self.ajuste
    }

    /// Va más lento de lo pedido (una cuesta, o la tabla no casa): se le suelta un poco; más rápido, se le frena.
    fn aprende(&mut self, pedido: f32, v: f32, dt: f32) {
        if v > 0.3 {
            self.ajuste = (self.ajuste + 0.4 * (pedido - v) * dt).clamp(-0.8, 0.8);
        }
    }

    fn escucha(&mut self) {
        let mut buf = [0u8; 256];
        while let Some(Ok(n)) = self.red.as_ref().map(|r| r.recv(&mut buf)) {
            let t = String::from_utf8_lossy(&buf[..n]).to_string();
            let t = t.trim();
            self.oido = Instant::now();
            let antes = self.tope;
            self.tope = t.strip_prefix("tope ").and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite() && *v > 0.0);
            if antes.is_some() != self.tope.is_some() {
                self.apunta(&format!("orden {t}"));
            }
        }
    }

    fn vuelta(&mut self) {
        self.escucha();
        let p: i32 = llama(PLAYER_PED_ID, &[]);
        if !si(DOES_ENTITY_EXIST, &[ped(p)]) {
            return;
        }
        if self.marchas.is_none() {
            self.mide(p);
        }
        let yo: i32 = llama(PLAYER_ID, &[]);
        let a_pie = si(IS_PED_ON_FOOT, &[ped(p)])
            && ![IS_PED_SWIMMING, IS_PED_FALLING, IS_PED_CLIMBING, IS_PED_RAGDOLL].iter().any(|h| si(*h, &[ped(p)]));
        let tope = self.tope.filter(|_| self.oido.elapsed() < CALLADO && a_pie);
        if let Some(kmh) = tope {
            // Se pone en cada imagen: el juego lo olvida en la siguiente.
            let dt = self.antes.elapsed().as_secs_f32().min(0.1);
            let v: f32 = llama(GET_ENTITY_SPEED, &[ped(p)]);
            self.aprende((kmh / 3.6) as f32, v, dt);
            let r = self.ratio((kmh / 3.6) as f32).clamp(0.0, 3.0);
            llama::<u64>(SET_PED_MAX_MOVE_BLEND_RATIO, &[ped(p), f(r)]);
            llama::<u64>(SET_PED_MIN_MOVE_BLEND_RATIO, &[ped(p), f(r)]);
            // Ni esto ni el mínimo le hacen ir más rápido que la marcha de los mandos, pero tampoco estorban.
            llama::<u64>(SET_PED_DESIRED_MOVE_BLEND_RATIO, &[ped(p), f(r)]);
            self.puesto = true;
        } else if self.puesto {
            llama::<u64>(SET_PED_MAX_MOVE_BLEND_RATIO, &[ped(p), f(3.0)]);
            llama::<u64>(SET_PED_MIN_MOVE_BLEND_RATIO, &[ped(p), f(0.0)]);
            self.puesto = false;
        }
        self.antes = Instant::now();
        if self.enviado.elapsed() < CADA {
            return;
        }
        self.enviado = Instant::now();
        let [x, y, z] = vector(GET_ENTITY_COORDS, &[ped(p), 1, 0]);
        let [fx, fy, _] = vector(GET_ENTITY_FORWARD_VECTOR, &[ped(p)]);
        let c = si(IS_PED_IN_MELEE_COMBAT, &[ped(p)]) || si(IS_PED_SHOOTING, &[ped(p)]) || si(IS_PLAYER_FREE_AIMING, &[ped(yo)]) || si(IS_PLAYER_TARGETTING_ANYTHING, &[ped(yo)]);
        let d = !si(IS_PLAYER_CONTROL_ON, &[ped(yo)]) || si(IS_PED_USING_ANY_SCENARIO, &[ped(p)]);
        let m = si(IS_PED_ON_MOUNT, &[ped(p)]) || si(IS_PED_IN_ANY_VEHICLE, &[ped(p), 0]);
        let s: f32 = llama(GET_PED_STAMINA_NORMALIZED, &[ped(p)]);
        let v: f32 = llama(GET_ENTITY_SPEED, &[ped(p)]);
        let t: i32 = llama(GET_GAME_TIMER, &[]);
        let h = if fx.abs() + fy.abs() > 0.01 { format!(" h={:.0}", fy.atan2(fx).to_degrees()) } else { String::new() };
        let linea = format!(
            "[BodyLink] pos {x:.2} {y:.2} {z:.2} c={} d={} m={}{h} s={:.1} v={v:.2} r={} a={:.2} t={:.3}",
            c as u8, d as u8, m as u8, s * 100.0, tope.map_or("-".into(), |k| format!("{k:.1}")), self.ajuste, t as f64 / 1000.0
        );
        if let Some(red) = self.red.as_ref() {
            let _ = red.send_to(linea.as_bytes(), BODYLINK);
        }
        self.apunta(&linea);
    }
}

extern "C" fn principal() {
    let _ = std::panic::catch_unwind(|| {
        let red = UdpSocket::bind("127.0.0.1:0").and_then(|r| r.set_nonblocking(true).map(|()| r)).ok();
        let log = std::env::var_os("APPDATA").map(|a| std::path::PathBuf::from(a).join("com.kobayashi82.bodylink")).and_then(|d| {
            let _ = std::fs::create_dir_all(&d);
            File::create(d.join("rdr2.log")).ok()
        });
        let mut m = Mod { log, red, tope: None, oido: Instant::now(), puesto: false, enviado: Instant::now(), marchas: None, ajuste: 0.0, antes: Instant::now() };
        m.apunta(&format!("BodyLink {} para RDR2, red={}", env!("CARGO_PKG_VERSION"), m.red.is_some()));
        loop {
            m.vuelta();
            unsafe { scriptWait(0) };
        }
    });
    loop {
        unsafe { scriptWait(1000) };
    }
}

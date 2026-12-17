//! El mando de Stadia, leído directamente por HID (por Bluetooth de bajo consumo sale así): sin el programa que lo
//! convierte a uno de Xbox, que crearía otro mando virtual que el juego también vería. HidHide se lo oculta al juego y
//! deja que BodyLink lo vea.
//!
//! El formato es el de 71/stadiacontroller, comprobado con el mando del usuario: informe 3 de 11 bytes; byte 1, la
//! cruceta (0 arriba y en el sentido del reloj, 8 suelta); bytes 2 y 3, botones; 4 a 7, sticks (0x80 en el centro);
//! 8 y 9, gatillos. Vibrar: informe 5 con el motor grande dos veces y el pequeño dos veces; pero por Bluetooth, en
//! Windows, no vibra (límite conocido de Windows con este mando): por cable, sí.

use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use bodylink_core::pad::{Pad, b};
use hidapi::{HidApi, HidDevice};

const VID: u16 = 0x18D1;
const PID: u16 = 0x9400;
/// El mando solo manda algo cuando cambia: no oírle no quiere decir que se haya ido.
const BUSCA: Duration = Duration::from_secs(3);

#[derive(Default)]
struct Estado {
    pad: Option<Pad>,
    /// Lo que vibrar, para el hilo que tiene el mando: (grande, pequeño).
    vibra: Option<(u8, u8)>,
}

#[derive(Clone, Default)]
pub struct Stadia(Arc<Mutex<Estado>>);

impl Stadia {
    /// Empieza a buscarlo y leerlo en su propio hilo.
    pub fn arranca() -> Self {
        let s = Self::default();
        let otro = s.clone();
        std::thread::spawn(move || otro.hilo());
        s
    }

    pub fn pad(&self) -> Option<Pad> {
        self.0.lock().unwrap().pad
    }

    pub fn vibra(&self, motores: (u8, u8)) {
        self.0.lock().unwrap().vibra = Some(motores);
    }

    fn hilo(&self) {
        let Ok(mut api) = HidApi::new() else { return };
        loop {
            let _ = api.refresh_devices();
            let d = api.device_list().find(|d| d.vendor_id() == VID && d.product_id() == PID).and_then(|d| Some((d.open_device(&api).ok()?, d.path().to_string_lossy().to_string())));
            match d {
                Some((d, ruta)) => {
                    // Aparte: tarda, y el mando no espera.
                    std::thread::spawn(move || crate::hidhide::esconde(&ruta));
                    self.lee(&d);
                    crate::hidhide::desconectado();
                }
                None => std::thread::sleep(BUSCA),
            }
            self.0.lock().unwrap().pad = None;
        }
    }

    /// Lee hasta que el mando se va.
    fn lee(&self, d: &HidDevice) {
        let mut buf = [0u8; 64];
        // Hasta el primer informe, se da por conectado y sin tocar nada.
        self.0.lock().unwrap().pad = Some(Pad::default());
        let mut ultimo = Instant::now();
        loop {
            match d.read_timeout(&mut buf, 20) {
                Ok(n) if n >= 10 && buf[0] == 0x03 => {
                    ultimo = Instant::now();
                    self.0.lock().unwrap().pad = Some(convierte(&buf[..n]));
                }
                Ok(_) => {
                    // Callado mucho rato: se comprueba que sigue ahí pidiéndole algo.
                    if ultimo.elapsed() > Duration::from_secs(30) && d.get_product_string().is_err() {
                        return;
                    }
                }
                Err(_) => return,
            }
            let v = self.0.lock().unwrap().vibra.take();
            if let Some((g, p)) = v {
                let _ = d.write(&[0x05, g, g, p, p]);
            }
        }
    }
}

/// Un eje de 0 a 255 (0x80 en el centro) al de XInput.
fn eje(v: u8, invertido: bool) -> i16 {
    let x = (v as i32 - 128) * 258;
    (if invertido { -x } else { x }).clamp(-32768, 32767) as i16
}

pub fn convierte(r: &[u8]) -> Pad {
    let mut bt = match r[1] {
        0 => b::UP,
        1 => b::UP | b::RIGHT,
        2 => b::RIGHT,
        3 => b::RIGHT | b::DOWN,
        4 => b::DOWN,
        5 => b::DOWN | b::LEFT,
        6 => b::LEFT,
        7 => b::LEFT | b::UP,
        _ => 0,
    };
    for (byte, bit, boton) in [
        (2, 0x80, b::R3), (2, 0x40, b::BACK), (2, 0x20, b::START), (2, 0x10, b::GUIDE), (2, 0x02, b::ASSIST), (2, 0x01, b::CAPTURE),
        (3, 0x40, b::A), (3, 0x20, b::B), (3, 0x10, b::X), (3, 0x08, b::Y), (3, 0x04, b::LB), (3, 0x02, b::RB), (3, 0x01, b::L3),
    ] {
        if r[byte] & bit != 0 {
            bt |= boton;
        }
    }
    Pad { buttons: bt, lx: eje(r[4], false), ly: eje(r[5], true), rx: eje(r[6], false), ry: eje(r[7], true), lt: r[8], rt: r[9] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lo_que_manda_el_mando_del_usuario() {
        // En reposo y con el stick izquierdo hacia abajo del todo (capturado de su mando).
        assert_eq!(convierte(&[3, 8, 0, 0, 0x80, 0x80, 0x80, 0x80, 0, 0, 0]), Pad::default());
        let p = convierte(&[3, 8, 0, 0, 0x7a, 0xff, 0x80, 0x80, 0, 0, 0]);
        assert_eq!((p.ly, p.lx < 0), (-(127 * 258), true));
        let p = convierte(&[3, 2, 0x42, 0x41, 0x80, 0x00, 0x80, 0x80, 255, 0, 0]);
        assert_eq!(p.buttons, b::RIGHT | b::BACK | b::ASSIST | b::A | b::L3);
        assert_eq!((p.ly, p.lt), (32767, 255));
    }
}

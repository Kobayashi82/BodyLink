//! El Steam Controller de 2026, leído directamente por HID, sin Steam: por su receptor, por cable o por Bluetooth.
//!
//! El formato es el del controlador de SDL (`SDL_hidapi_steam_triton.c`, de Sam Lantinga y otros, licencia zlib), comprobado
//! con el mando del usuario: informe 0x42 (0x45 por Bluetooth y 0x47 en otra versión, iguales hasta los sticks); byte 1, un
//! contador; 2 a 5, los botones; 6 a 9, los gatillos (0 a 32767); 10 a 17, los sticks, con signo y hacia arriba en positivo.
//! El receptor tiene cuatro sitios, uno por interfaz: el mando está en el que habla.
//!
//! Sin Steam hace de teclado y ratón («modo lagarto»). Se le quita con un ajuste que caduca: hay que repetírselo, y al
//! cerrar BodyLink vuelve solo.

use std::time::{Duration, Instant};

use bodylink_core::pad::{Pad, b};
use hidapi::{HidApi, HidDevice};

use crate::{mandos::Directo, raton::{self, Paneles, Raton}};

const VID: u16 = 0x28DE;
/// Por cable, por Bluetooth y los dos receptores.
const PIDS: std::ops::RangeInclusive<u16> = 0x1302..=0x1305;
const BUSCA: Duration = Duration::from_secs(2);
/// Manda datos sin parar: callado este rato, está apagado.
const CALLADO: Duration = Duration::from_millis(1500);
const LAGARTO: Duration = Duration::from_secs(3);
/// La vibración se para sola a los 50 ms: hay que repetirla.
const VIBRA: Duration = Duration::from_millis(40);

/// Informe de ajustes (1), poner ajustes (0x87), tres bytes: el 9 (modo lagarto) a 0.
const SIN_LAGARTO: [u8; 64] = {
    let mut x = [0; 64];
    (x[0], x[1], x[2], x[3]) = (1, 0x87, 3, 9);
    x
};

/// Empieza a buscarlo y leerlo en su propio hilo.
pub fn arranca() -> Directo {
    let d = Directo::default();
    let otro = d.clone();
    std::thread::spawn(move || hilo(&otro));
    d
}

fn hilo(d: &Directo) {
    let Ok(mut api) = HidApi::new() else { return };
    let es = |x: &hidapi::DeviceInfo| x.vendor_id() == VID && PIDS.contains(&x.product_id()) && x.usage_page() >= 0xFF00;
    // Lo primero, esconderlo: también si no está puesto, para que al enchufarlo Steam no llegue antes.
    let mut reservado: Vec<String> = api.device_list().filter(|x| es(x)).map(|x| x.path().to_string_lossy().to_string()).collect();
    crate::hidhide::reserva(&reservado);
    loop {
        let _ = api.refresh_devices();
        let sitios: Vec<(HidDevice, String)> = api.device_list()
            .filter(|x| es(x))
            .filter_map(|x| Some((x.open_device(&api).ok()?, x.path().to_string_lossy().to_string())))
            .collect();
        if sitios.is_empty() {
            crate::hidhide::sin_receptor();
            std::thread::sleep(BUSCA);
            continue;
        }
        let rutas: Vec<String> = sitios.iter().map(|s| s.1.clone()).collect();
        if rutas != reservado {
            reservado = rutas.clone();
            // Aparte: tarda, y el mando no espera.
            std::thread::spawn(move || crate::hidhide::reserva(&rutas));
        }
        // Con el receptor puesto y el mando apagado se espera aquí, sin volver a abrirlo todo; de vez en cuando, por si hay
        // otro.
        let hasta = Instant::now() + Duration::from_secs(20);
        let mut buf = [0u8; 64];
        'busca: while Instant::now() < hasta {
            for (dev, ruta) in &sitios {
                match dev.read_timeout(&mut buf, 25) {
                    Ok(n) if convierte(&buf[..n]).is_some() => {
                        crate::hidhide::conectado(ruta);
                        let mut raton = Raton::default();
                        lee(d, dev, &mut raton);
                        raton::haz(&raton.suelta());
                        d.quita();
                        crate::hidhide::desconectado(ruta);
                        break 'busca;
                    }
                    Ok(_) => {}
                    // Se ha desenchufado.
                    Err(_) => {
                        crate::hidhide::sin_receptor();
                        break 'busca;
                    }
                }
            }
        }
    }
}

/// Lee hasta que el mando se apaga o se va.
fn lee(d: &Directo, dev: &HidDevice, raton: &mut Raton) {
    let mut buf = [0u8; 64];
    let mut ultimo = Instant::now();
    let mut lagarto: Option<Instant> = None;
    let (mut quiere, mut vibrado) = ((0u8, 0u8), Instant::now());
    loop {
        if lagarto.is_none_or(|t| t.elapsed() >= LAGARTO) {
            let _ = dev.send_feature_report(&SIN_LAGARTO);
            lagarto = Some(Instant::now());
        }
        match dev.read_timeout(&mut buf, 20) {
            Ok(n) => {
                if let Some(p) = convierte(&buf[..n]) {
                    let dt = ultimo.elapsed().as_secs_f64();
                    ultimo = Instant::now();
                    d.pon(p);
                    let por = raton::velocidad();
                    raton::haz(&if por > 0.0 { raton.paso(paneles(&buf[..n]), dt, por) } else { raton.suelta() });
                } else if n > 1 && matches!(buf[0], 0x46 | 0x79) && buf[1] == 1 {
                    // El receptor avisa de que se ha apagado.
                    return;
                }
            }
            Err(_) => {
                crate::hidhide::sin_receptor();
                return;
            }
        }
        if ultimo.elapsed() > CALLADO {
            return;
        }
        let nuevo = d.vibracion();
        if let Some(v) = nuevo {
            quiere = v;
        }
        if nuevo.is_some() || quiere != (0, 0) && vibrado.elapsed() >= VIBRA {
            let _ = dev.write(&vibracion(quiere));
            vibrado = Instant::now();
        }
    }
}

/// Informe 0x80: tipo, intensidad, y la velocidad y la ganancia de cada lado.
fn vibracion((grande, chico): (u8, u8)) -> [u8; 10] {
    // El mismo byte dos veces: de 0 a 65535.
    [0x80, 0, 0, 0, grande, grande, 0, chico, chico, 0]
}

/// `None` si no es un informe del estado del mando.
pub fn convierte(r: &[u8]) -> Option<Pad> {
    if r.len() < 18 || !matches!(r[0], 0x42 | 0x45 | 0x47) {
        return None;
    }
    let bits = u32::from_le_bytes([r[2], r[3], r[4], r[5]]);
    let eje = |i: usize| i16::from_le_bytes([r[i], r[i + 1]]);
    let gatillo = |i: usize| (eje(i).max(0) >> 7) as u8;
    let mut buttons = 0;
    for (bit, boton) in [
        (0x1, b::A), (0x2, b::B), (0x4, b::X), (0x8, b::Y), (0x10, b::ASSIST), (0x20, b::R3), (0x40, b::START), (0x80, b::R4),
        (0x100, b::R5), (0x200, b::RB), (0x400, b::DOWN), (0x800, b::RIGHT), (0x1000, b::LEFT), (0x2000, b::UP), (0x4000, b::BACK), (0x8000, b::L3),
        (0x1_0000, b::GUIDE), (0x2_0000, b::L4), (0x4_0000, b::L5), (0x8_0000, b::LB),
    ] {
        if bits & bit != 0 {
            buttons |= boton;
        }
    }
    Some(Pad { buttons, lt: gatillo(6), rt: gatillo(8), lx: eje(10), ly: eje(12), rx: eje(14), ry: eje(16) })
}

/// Los paneles táctiles, detrás de los sticks. En el 0x47, con dos bytes más delante.
fn paneles(r: &[u8]) -> Paneles {
    let i = if r[0] == 0x47 { 20 } else { 18 };
    if r.len() < i + 12 {
        return Paneles::default();
    }
    let bits = u32::from_le_bytes([r[2], r[3], r[4], r[5]]);
    let en = |k: usize| (i16::from_le_bytes([r[k], r[k + 1]]), i16::from_le_bytes([r[k + 2], r[k + 3]]));
    // Tras cada posición va la presión.
    Paneles {
        izq: (bits & 0x200_0000 != 0).then(|| en(i)),
        der: (bits & 0x20_0000 != 0).then(|| en(i + 6)),
        pulsa_izq: bits & 0x400_0000 != 0,
        pulsa_der: bits & 0x40_0000 != 0,
        presion: u16::from_le_bytes([r[i + 10], r[i + 11]]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lo_que_manda_el_mando_del_usuario() {
        // En reposo, capturado de su mando.
        let mut r = [0u8; 54];
        r[..18].copy_from_slice(&[0x42, 0xcd, 0, 0, 0, 0, 0, 0, 0, 0, 0xba, 0xfc, 0xba, 0x01, 0x23, 0xfe, 0, 0]);
        let p = convierte(&r).unwrap();
        assert_eq!((p.buttons, p.lt, p.lx, p.ly, p.rx, p.ry), (0, 0, -838, 442, -477, 0));
        // El botón de Steam, A y el gatillo derecho a fondo.
        (r[2], r[4], r[8], r[9]) = (1, 1, 0xff, 0x7f);
        let p = convierte(&r).unwrap();
        assert_eq!((p.buttons, p.lt, p.rt), (b::GUIDE | b::A, 0, 255));
        // El panel derecho, tocado y pulsado.
        (r[4], r[24], r[25], r[26], r[27]) = (0x60, 0x10, 0x27, 0xf0, 0xd8);
        assert_eq!(paneles(&r), Paneles { der: Some((10_000, -10_000)), pulsa_der: true, ..Default::default() });
        assert!(convierte(&[0x43; 54]).is_none(), "la batería no es el estado");
        assert_eq!(vibracion((180, 0)), [0x80, 0, 0, 0, 180, 180, 0, 0, 0, 0]);
    }
}

//! Los paneles táctiles del Steam Controller, como ratón: lo que hacía él solo con su modo teclado y ratón, que BodyLink le
//! quita porque además pone los botones como teclas. El derecho mueve el puntero, y al soltarlo sigue un poco, como una bola;
//! el izquierdo es la rueda. Pulsarlos, clic y clic derecho.

use std::{collections::VecDeque, sync::atomic::{AtomicU32, Ordering::Relaxed}};

use windows::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_0, INPUT_MOUSE, MOUSE_EVENT_FLAGS, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEINPUT, SendInput};

/// La velocidad, en %. 0, no hace de ratón.
pub static VELOCIDAD: AtomicU32 = AtomicU32::new(0);

/// Puntos de pantalla por unidad del panel (tiene 65536 de lado a lado).
const PUNTOS: f64 = 0.026;
/// Menos que esto es el temblor del dedo.
const TEMBLOR: f64 = 60.0;
/// Lo que hay que arrastrar para un diente de la rueda.
const DIENTE: f64 = 6000.0;
/// Al levantar el dedo, el punto baja de golpe unas 1500 unidades mientras la presión cae a cero (medido con el mando del
/// usuario): parecía que lo había movido hacia abajo. Con el dedo casi en el aire, cada movimiento espera estos segundos, y si
/// resulta que se estaba soltando, no se hace.
const ESPERA: f64 = 0.09;
/// Casi en el aire: menos de esta presión, o de esta parte de la que se venía haciendo.
const LIGERA: f64 = 60.0;
const CAE: f64 = 0.45;
/// Al soltar, la velocidad cae a un tercio en estos segundos.
const FRENO: f64 = 0.22;
/// Por debajo de esta velocidad (puntos por segundo), se para.
const QUIETO: f64 = 25.0;

/// Cómo están los paneles en un informe. La posición, con signo y hacia arriba en positivo; `None`, sin tocar.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Paneles {
    pub izq: Option<(i16, i16)>,
    pub der: Option<(i16, i16)>,
    pub pulsa_izq: bool,
    pub pulsa_der: bool,
    /// Lo que aprieta el dedo en el derecho.
    pub presion: u16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Accion {
    Mueve(i32, i32),
    Rueda(i32),
    Clic(bool),
    Derecho(bool),
}

#[derive(Default)]
pub struct Raton {
    /// Desde dónde se cuenta el siguiente movimiento de cada panel.
    der: Option<(f64, f64)>,
    izq: Option<f64>,
    /// Puntos por segundo.
    va: (f64, f64),
    /// Los movimientos que esperan, con lo que llevan esperando.
    cola: VecDeque<(f64, (f64, f64))>,
    /// Lo que venía apretando: baja poco a poco.
    aprieta: f64,
    /// Lo que aún no llega a un punto.
    resto: (f64, f64),
    clic: bool,
    derecho: bool,
}

impl Raton {
    /// Un informe del mando, `dt` segundos después del anterior. `por`: la velocidad, con 1 la normal.
    pub fn paso(&mut self, p: Paneles, dt: f64, por: f64) -> Vec<Accion> {
        let mut l = Vec::new();
        if p.pulsa_der != self.clic {
            self.clic = p.pulsa_der;
            l.push(Accion::Clic(self.clic));
        }
        if p.pulsa_izq != self.derecho {
            self.derecho = p.pulsa_izq;
            l.push(Accion::Derecho(self.derecho));
        }
        let dt = dt.clamp(0.001, 0.05);
        let mut mueve = (0.0, 0.0);
        match (p.der, self.der) {
            (Some((x, y)), Some(a)) => {
                let d = (x as f64 - a.0, y as f64 - a.1);
                let mut nuevo = (0.0, 0.0);
                if d.0.hypot(d.1) >= TEMBLOR {
                    nuevo = (d.0 * PUNTOS * por, -d.1 * PUNTOS * por);
                    self.der = Some((x as f64, y as f64));
                }
                let presion = p.presion as f64;
                self.aprieta = presion.max(self.aprieta * (-dt / 0.3).exp());
                let espera = if presion < LIGERA.max(self.aprieta * CAE) { ESPERA } else { 0.0 };
                self.cola.iter_mut().for_each(|m| m.0 += dt);
                self.cola.push_back((0.0, nuevo));
                while let Some((_, m)) = self.cola.pop_front_if(|m| m.0 >= espera) {
                    mueve = (mueve.0 + m.0, mueve.1 + m.1);
                }
                // La velocidad a la que va el dedo, suavizada.
                let k = (dt / 0.03).min(1.0);
                self.va = (self.va.0 + (mueve.0 / dt - self.va.0) * k, self.va.1 + (mueve.1 / dt - self.va.1) * k);
            }
            (Some((x, y)), None) => {
                // Al tocar, se para.
                (self.der, self.va, self.resto, self.aprieta) = (Some((x as f64, y as f64)), (0.0, 0.0), (0.0, 0.0), 0.0);
                self.cola.clear();
            }
            (None, _) => {
                // Lo que esperaba era el dedo soltándose.
                self.der = None;
                self.cola.clear();
                let k = (-dt / FRENO).exp();
                self.va = (self.va.0 * k, self.va.1 * k);
                if self.va.0.hypot(self.va.1) < QUIETO {
                    self.va = (0.0, 0.0);
                }
                mueve = (self.va.0 * dt, self.va.1 * dt);
            }
        }
        self.resto = (self.resto.0 + mueve.0, self.resto.1 + mueve.1);
        let (x, y) = (self.resto.0.trunc(), self.resto.1.trunc());
        if x != 0.0 || y != 0.0 {
            self.resto = (self.resto.0 - x, self.resto.1 - y);
            l.push(Accion::Mueve(x as i32, y as i32));
        }
        self.izq = match (p.izq, self.izq) {
            (Some((_, y)), Some(a)) => {
                let dientes = ((y as f64 - a) / DIENTE).trunc();
                if dientes != 0.0 {
                    l.push(Accion::Rueda(dientes as i32));
                }
                Some(a + dientes * DIENTE)
            }
            (Some((_, y)), None) => Some(y as f64),
            (None, _) => None,
        };
        l
    }

    /// Al irse el mando: que no se quede un botón apretado.
    pub fn suelta(&mut self) -> Vec<Accion> {
        let (clic, derecho) = (self.clic, self.derecho);
        *self = Self::default();
        clic.then_some(Accion::Clic(false)).into_iter().chain(derecho.then_some(Accion::Derecho(false))).collect()
    }
}

pub fn velocidad() -> f64 {
    VELOCIDAD.load(Relaxed) as f64 / 100.0
}

pub fn haz(l: &[Accion]) {
    if l.is_empty() {
        return;
    }
    let evento = |f: MOUSE_EVENT_FLAGS, dx, dy, rueda: i32| INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, mouseData: rueda as u32, dwFlags: f, ..Default::default() } } };
    let v: Vec<INPUT> = l.iter().map(|a| match *a {
        Accion::Mueve(x, y) => evento(MOUSEEVENTF_MOVE, x, y, 0),
        Accion::Rueda(n) => evento(MOUSEEVENTF_WHEEL, 0, 0, n * 120),
        Accion::Clic(on) => evento(if on { MOUSEEVENTF_LEFTDOWN } else { MOUSEEVENTF_LEFTUP }, 0, 0, 0),
        Accion::Derecho(on) => evento(if on { MOUSEEVENTF_RIGHTDOWN } else { MOUSEEVENTF_RIGHTUP }, 0, 0, 0),
    }).collect();
    unsafe { SendInput(&v, size_of::<INPUT>() as i32) };
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 0.004;

    fn suma(l: &[Accion]) -> (i32, i32) {
        l.iter().fold((0, 0), |s, a| if let Accion::Mueve(x, y) = a { (s.0 + x, s.1 + y) } else { s })
    }

    #[test]
    fn el_dedo_mueve_el_puntero_y_al_soltar_sigue_un_poco() {
        let mut r = Raton::default();
        let der = |x: i16, y: i16| Paneles { der: Some((x, y)), presion: 400, ..Default::default() };
        assert!(r.paso(der(-10_000, 0), DT, 1.0).is_empty(), "tocar no mueve");
        // Media vuelta al panel hacia la derecha y arriba, en un quinto de segundo.
        let l: Vec<_> = (1..=50).flat_map(|i| r.paso(der(-10_000 + i * 400, i * 200), DT, 1.0)).collect();
        let (x, y) = suma(&l);
        assert!((515..=521).contains(&x) && (-261..=-257).contains(&y), "{x} {y}");
        let l: Vec<_> = (0..500).flat_map(|_| r.paso(Paneles::default(), DT, 1.0)).collect();
        assert!((200..900).contains(&suma(&l).0), "{:?}", suma(&l));
        assert!(r.paso(Paneles::default(), DT, 1.0).is_empty(), "y se para");
        // Con el dedo quieto, que siempre tiembla algo, nada.
        r.paso(der(0, 0), DT, 1.0);
        let l: Vec<_> = (0..500).flat_map(|i| r.paso(der(i % 3 * 20, i % 2 * 25), DT, 1.0)).collect();
        assert_eq!(suma(&l), (0, 0));
        assert!(r.paso(Paneles::default(), DT, 1.0).is_empty(), "soltarlo quieto no lo lanza");
    }

    #[test]
    fn levantar_el_dedo_no_mueve() {
        // Las últimas posiciones de gestos del usuario, cada 46 ms: alto y presión. En medio, en línea recta.
        let gesto = |l: &[(i16, u16)]| {
            let mut r = Raton::default();
            let mut s = 0;
            for (a, b) in l.iter().zip(&l[1..]) {
                for k in 0..12 {
                    let f = k as f64 / 12.0;
                    let y = a.0 as f64 + (b.0 as f64 - a.0 as f64) * f;
                    let presion = a.1 as f64 + (b.1 as f64 - a.1 as f64) * f;
                    s += suma(&r.paso(Paneles { der: Some((0, y as i16)), presion: presion as u16, ..Default::default() }, DT, 1.0)).1;
                }
            }
            s + suma(&(0..500).flat_map(|_| r.paso(Paneles::default(), DT, 1.0)).collect::<Vec<_>>()).1
        };
        // Parado y se suelta: baja de 8142 a 6670 (38 puntos), y no se nota.
        let s = gesto(&[(8092, 178), (8174, 159), (8142, 0), (6670, 0)]);
        assert!(s.abs() <= 6, "{s}");
        let s = gesto(&[(4236, 255), (4180, 159), (4024, 24), (2540, 0)]);
        assert!(s.abs() <= 8, "{s}");
        // Muy suave todo el rato, pero moviéndose: cuenta, y al soltarlo en marcha, sigue.
        let s = gesto(&[(-9586, 30), (-6000, 20), (-2298, 10), (1000, 0), (4440, 0), (8000, 0)]);
        assert!(s < -380, "{s}");
    }

    #[test]
    fn la_rueda_y_los_clics() {
        let mut r = Raton::default();
        let izq = |y: i16| Paneles { izq: Some((0, y)), ..Default::default() };
        r.paso(izq(0), DT, 1.0);
        let l: Vec<_> = (1..=100).flat_map(|i| r.paso(izq(i * 200), DT, 1.0)).collect();
        assert_eq!(l, vec![Accion::Rueda(1); 3], "20000 hacia arriba");
        assert_eq!(r.paso(Paneles { pulsa_der: true, ..Default::default() }, DT, 1.0), [Accion::Clic(true)]);
        assert!(r.paso(Paneles { pulsa_der: true, ..Default::default() }, DT, 1.0).is_empty());
        assert_eq!(r.suelta(), [Accion::Clic(false)], "si el mando se va, no se queda apretado");
    }
}

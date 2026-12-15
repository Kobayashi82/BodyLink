//! El motor: junta el mando real y la cinta y decide el mando virtual y lo que se le pide a la cinta.
//!
//! La regla: el juego sigue a la cinta, no al botón. Lo que acelera espera a que la cinta llegue; lo que frena va
//! enseguida. Con la cinta parada, el mando real pasa tal cual. Arrancar la cinta, nunca: la arranca quien está encima.

use serde::Serialize;

use crate::{
    Belt, Order, Phase,
    config::Config,
    pad::{Pad, axis, b, button},
};

/// Sin datos de la cinta durante esto, con ella en marcha, se para por si acaso.
const STALE: i64 = 2000;
/// Una pulsación del botón de esprintar, en los juegos en que se pulsa una vez.
const PULSE: i64 = 120;
/// Tirar del stick hacia atrás más que esto para la cinta.
const BACK: f64 = -0.6;
/// La misma orden no se repite antes de esto.
const AGAIN: i64 = 500;
/// Si la velocidad no cambia en este rato y no es la pedida, la ha cambiado alguien con los botones de la cinta.
const SETTLED: i64 = 3000;
/// Tras una orden, esperar esto antes de pensar que la han cambiado a mano.
const QUIET: i64 = 6000;
/// La medida de la cinta se da por perdida pasado esto.
const MEASURE_MAX: i64 = 45_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Walk,
    Run,
}

/// Lo que sale en cada vuelta.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Output {
    /// El mando que ve el juego.
    pub pad: Pad,
    pub orders: Vec<Order>,
    /// Vibrar un momento el mando real (la cinta ya va a la velocidad de correr).
    pub rumble: bool,
    /// Algo que contar en la pantalla.
    pub note: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
enum Measure {
    /// Bajando o subiendo a 3 km/h.
    ToLow(i64),
    /// Pedidos 6 km/h en este momento.
    ToHigh(i64),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Motor {
    pub mode: Mode,
    pub paused: bool,
    /// La velocidad de andar de ahora (empieza en la de la configuración).
    pub walk: f64,
    /// El juego está esprintando.
    pub sprinting: bool,
    /// Lo último que dio la medida de la cinta, en km/h por segundo, para guardarlo.
    pub measured: Option<f64>,
    pub measuring: bool,
    #[serde(skip)]
    measure: Option<Measure>,
    #[serde(skip)]
    prev: u32,
    #[serde(skip)]
    moving: bool,
    #[serde(skip)]
    last_order: Option<(i64, Order)>,
    #[serde(skip)]
    settle: (f64, i64),
    #[serde(skip)]
    pulse_until: i64,
    #[serde(skip)]
    forward_since: Option<i64>,
    #[serde(skip)]
    stopped_stale: bool,
}

impl Motor {
    pub fn new(c: &Config) -> Self {
        Self {
            mode: Mode::Walk, paused: false, walk: c.walk, sprinting: false, measured: None, measuring: false, measure: None,
            prev: 0, moving: false, last_order: None, settle: (0.0, 0), pulse_until: 0, forward_since: None, stopped_stale: false,
        }
    }

    /// El botón de pausa de la ventana.
    pub fn set_paused(&mut self, on: bool) {
        self.paused = on;
    }

    /// Medir cuánto tarda la cinta: de 3 a 6 km/h. Solo con ella en marcha.
    pub fn measure(&mut self, now: i64) -> bool {
        if !self.moving || self.paused {
            return false;
        }
        self.measure = Some(Measure::ToLow(now));
        self.measuring = true;
        true
    }

    fn order(&mut self, out: &mut Output, now: i64, o: Order) {
        if self.last_order.is_some_and(|(t, last)| last == o && now - t < AGAIN) {
            return;
        }
        self.last_order = Some((now, o));
        out.orders.push(o);
    }

    fn set(&mut self, out: &mut Output, now: i64, c: &Config, speed: f64, incline: f64) {
        let o = Order::Set { speed: (speed.clamp(0.8, c.max_speed) * 10.0).round() / 10.0, incline: incline.clamp(0.0, c.max_incline).round() };
        self.order(out, now, o);
    }

    fn target(&self, c: &Config) -> f64 {
        match self.mode {
            Mode::Walk => self.walk,
            Mode::Run => c.run,
        }
    }

    /// Una vuelta. `real`: el mando real, si hay. `belt`: lo último de la cinta, si hay enlace.
    pub fn step(&mut self, now: i64, real: Option<Pad>, belt: Option<Belt>, c: &Config) -> Output {
        let real = real.unwrap_or_default();
        let pressed = real.buttons & !self.prev;
        self.prev = real.buttons;
        let mut out = Output { pad: real, ..Output::default() };
        let pause = button(&c.buttons.pause);
        let run = button(&c.buttons.run);
        let sprint = button(&c.buttons.sprint);

        let stale = belt.is_some_and(|x| now - x.at > STALE);
        let moving = belt.is_some_and(|x| x.phase == Phase::Running) && !stale;
        if pause != 0 && pressed & pause != 0 {
            self.paused = !self.paused;
        }
        // El botón de pausa no llega al juego: es de BodyLink.
        out.pad.buttons &= !pause;

        // Con la cinta en marcha y sin datos, no se sabe qué pasa: parar y soltar.
        if stale && belt.is_some_and(|x| x.phase == Phase::Running) {
            if !self.stopped_stale {
                self.stopped_stale = true;
                self.order(&mut out, now, Order::Stop);
            }
            out.pad.ly = 0;
            out.note = Some("Sin datos de la cinta: se ha pedido que pare.");
            self.end_moving(&mut out, now, c, sprint);
            return out;
        }
        self.stopped_stale = false;

        if self.paused {
            if moving {
                self.order(&mut out, now, Order::Stop);
            }
            out.note = Some("En pausa: el mando pasa tal cual.");
            self.end_moving(&mut out, now, c, sprint);
            return out;
        }

        let Some(belt) = belt.filter(|_| moving) else {
            self.end_moving(&mut out, now, c, sprint);
            // Con la cinta parada, el mando real pasa tal cual: para colocarse o dar un paso atrás.
            if belt.is_some_and(|x| x.phase == Phase::Countdown) {
                out.pad.ly = 0;
                out.note = Some("La cinta está a punto de arrancar.");
            } else if real.forward() > 0.8 {
                let since = *self.forward_since.get_or_insert(now);
                if belt.is_some() && now - since > 1000 {
                    out.note = Some("Para andar, arranca la cinta con su botón.");
                }
            } else {
                self.forward_since = None;
            }
            return out;
        };
        self.forward_since = None;

        if !self.moving {
            // Acaba de arrancar: a la velocidad de andar.
            self.moving = true;
            self.mode = Mode::Walk;
            self.settle = (belt.speed, now);
            self.set(&mut out, now, c, self.walk, belt.incline);
        }

        // Los botones de BodyLink no llegan al juego mientras se anda.
        out.pad.buttons &= !run;
        if pressed & run != 0 && self.measure.is_none() {
            self.mode = if self.mode == Mode::Walk { Mode::Run } else { Mode::Walk };
            let s = self.target(c);
            self.set(&mut out, now, c, s, belt.incline);
        }
        if c.buttons.dpad_speed {
            out.pad.buttons &= !(b::UP | b::DOWN);
            let d = if pressed & b::UP != 0 { 1.0 } else if pressed & b::DOWN != 0 { -1.0 } else { 0.0 };
            if d != 0.0 && self.measure.is_none() {
                self.walk = (self.walk + d * c.step).clamp(0.8, c.max_speed.min(c.run));
                if self.mode == Mode::Walk {
                    self.set(&mut out, now, c, self.walk, belt.incline);
                }
            }
        }
        if real.forward() < BACK {
            self.order(&mut out, now, Order::Stop);
            out.note = Some("Has tirado del stick hacia atrás: la cinta se para.");
            out.pad.ly = 0;
            self.end_moving(&mut out, now, c, sprint);
            return out;
        }
        if belt.incline > c.max_incline + 0.5 {
            let s = self.target(c);
            self.set(&mut out, now, c, s, c.max_incline);
        }
        if belt.speed > c.max_speed + 0.2 {
            self.set(&mut out, now, c, c.max_speed, belt.incline);
        }
        self.measure_step(&mut out, now, c, &belt);

        // Si alguien cambia la velocidad con los botones de la cinta, esa es la nueva de andar.
        if (belt.speed - self.settle.0).abs() > 0.05 {
            self.settle = (belt.speed, now);
        }
        let quiet = self.last_order.is_none_or(|(t, _)| now - t > QUIET);
        if self.mode == Mode::Walk && self.measure.is_none() && quiet && now - self.settle.1 > SETTLED && (belt.speed - self.walk).abs() > 0.25 {
            self.walk = belt.speed.clamp(0.8, c.max_speed);
        }

        // El stick, según lo que marca la cinta, no lo pedido.
        let f = (belt.speed / c.stick_full).clamp(c.stick_min, 1.0);
        out.pad.ly = axis(f);
        let fast = self.mode == Mode::Run && belt.speed >= c.sprint_at;
        self.sprint(&mut out, now, c, sprint, fast);
        out
    }

    /// Esprintar en el juego: lo pide `on`. Al empezar, el mando real vibra.
    fn sprint(&mut self, out: &mut Output, now: i64, c: &Config, sprint: u32, on: bool) {
        // El botón de esprintar del juego lo pone BodyLink, no el mando real.
        out.pad.buttons &= !sprint;
        if on != self.sprinting {
            self.sprinting = on;
            out.rumble |= on;
            self.pulse_until = now + PULSE;
        }
        let pressed = if c.buttons.sprint_style == "toggle" { now < self.pulse_until } else { self.sprinting };
        if pressed {
            out.pad.buttons |= sprint;
        }
    }

    /// La cinta ya no está andando: se suelta todo lo de andar enseguida.
    fn end_moving(&mut self, out: &mut Output, now: i64, c: &Config, sprint: u32) {
        if self.moving || self.sprinting {
            self.moving = false;
            self.mode = Mode::Walk;
            self.measure = None;
            self.measuring = false;
            self.sprint(out, now, c, sprint, false);
        }
    }

    fn measure_step(&mut self, out: &mut Output, now: i64, c: &Config, belt: &Belt) {
        let Some(m) = self.measure else { return };
        let start = match m {
            Measure::ToLow(t) | Measure::ToHigh(t) => t,
        };
        if now - start > MEASURE_MAX {
            self.measure = None;
            self.measuring = false;
            out.note = Some("No se ha podido medir: la cinta no llegaba.");
            let s = self.target(c);
            self.set(out, now, c, s, belt.incline);
            return;
        }
        match m {
            Measure::ToLow(_) => {
                self.set(out, now, c, 3.0, belt.incline);
                if (belt.speed - 3.0).abs() < 0.15 {
                    self.measure = Some(Measure::ToHigh(now));
                    self.set(out, now, c, 6.0, belt.incline);
                }
            }
            Measure::ToHigh(t) => {
                self.set(out, now, c, 6.0, belt.incline);
                if belt.speed >= 5.9 {
                    let s = ((now - t) as f64 / 1000.0).max(0.1);
                    self.measured = Some(((3.0 / s) * 100.0).round() / 100.0);
                    self.measure = None;
                    self.measuring = false;
                    let w = self.target(c);
                    self.set(out, now, c, w, belt.incline);
                }
            }
        }
        out.note = out.note.or(Some("Midiendo la cinta: de 3 a 6 km/h."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Sim;

    fn belt(phase: Phase, speed: f64, at: i64) -> Option<Belt> {
        Some(Belt { phase, speed, at, ..Belt::default() })
    }
    fn pad(buttons: u32, ly: f64) -> Option<Pad> {
        Some(Pad { buttons, ly: axis(ly), ..Pad::default() })
    }
    fn sets(o: &Output) -> Vec<f64> {
        o.orders.iter().filter_map(|o| if let Order::Set { speed, .. } = o { Some(*speed) } else { None }).collect()
    }

    #[test]
    fn stopped_belt_passes_the_pad_through() {
        let c = Config::default();
        let mut m = Motor::new(&c);
        let o = m.step(0, Some(Pad { buttons: b::A | b::L3, lx: 100, ly: -2000, ..Pad::default() }), belt(Phase::Idle, 0.0, 0), &c);
        assert_eq!((o.pad.buttons, o.pad.lx, o.pad.ly), (b::A | b::L3, 100, -2000));
        assert!(o.orders.is_empty(), "nunca se arranca la cinta");
        let o = m.step(1500, pad(0, 1.0), belt(Phase::Idle, 0.0, 1500), &c);
        assert!(o.note.is_none(), "aún no ha pasado un segundo empujando");
        let o = m.step(2600, pad(0, 1.0), belt(Phase::Idle, 0.0, 2600), &c);
        assert!(o.note.is_some_and(|n| n.contains("arranca la cinta")));
        assert!(o.orders.is_empty());
    }

    #[test]
    fn walking_follows_the_belt_not_the_stick() {
        let c = Config::default();
        let mut m = Motor::new(&c);
        let o = m.step(0, pad(0, 0.0), belt(Phase::Running, 1.0, 0), &c);
        assert_eq!(sets(&o), [4.0], "al arrancar, a la de andar");
        assert_eq!(o.pad.ly, axis(c.stick_min), "aunque vaya muy despacio, el personaje se mueve");
        let o = m.step(100, pad(0, 0.0), belt(Phase::Running, 2.5, 100), &c);
        assert_eq!(o.pad.ly, axis(0.5));
        let o = m.step(200, pad(0, 0.0), belt(Phase::Running, 6.0, 200), &c);
        assert_eq!(o.pad.ly, axis(1.0));
    }

    #[test]
    fn running_waits_for_the_belt_and_stopping_is_immediate() {
        let c = Config::default();
        let mut m = Motor::new(&c);
        m.step(0, pad(0, 0.0), belt(Phase::Running, 4.0, 0), &c);
        let o = m.step(100, pad(b::L3, 0.0), belt(Phase::Running, 4.0, 100), &c);
        assert_eq!(sets(&o), [7.5]);
        assert_eq!(o.pad.buttons & b::L3, 0, "el L3 real no llega: el sprint aún no");
        let o = m.step(3000, pad(0, 0.0), belt(Phase::Running, 6.5, 3000), &c);
        assert!(!m.sprinting && o.pad.buttons & b::L3 == 0);
        let o = m.step(4000, pad(0, 0.0), belt(Phase::Running, 7.1, 4000), &c);
        assert!(m.sprinting && o.rumble && o.pad.buttons & b::L3 != 0, "ya corre: esprinta y vibra");
        let o = m.step(4100, pad(b::L3, 0.0), belt(Phase::Running, 7.2, 4100), &c);
        assert_eq!(sets(&o), [4.0]);
        assert!(!m.sprinting && o.pad.buttons & b::L3 == 0, "al dejar de correr, el sprint se suelta ya");
    }

    #[test]
    fn toggle_sprint_is_one_press_each_way() {
        let mut c = Config::default();
        c.buttons.sprint_style = "toggle".into();
        let mut m = Motor::new(&c);
        m.step(0, pad(0, 0.0), belt(Phase::Running, 4.0, 0), &c);
        m.step(100, pad(b::L3, 0.0), belt(Phase::Running, 4.0, 100), &c);
        let o = m.step(5000, pad(0, 0.0), belt(Phase::Running, 7.5, 5000), &c);
        assert!(o.pad.buttons & b::L3 != 0);
        let o = m.step(5200, pad(0, 0.0), belt(Phase::Running, 7.5, 5200), &c);
        assert!(o.pad.buttons & b::L3 == 0, "ya se ha soltado");
    }

    #[test]
    fn pulling_back_stops_and_pause_hands_the_pad_back() {
        let c = Config::default();
        let mut m = Motor::new(&c);
        m.step(0, pad(0, 0.0), belt(Phase::Running, 4.0, 0), &c);
        let o = m.step(100, pad(0, -1.0), belt(Phase::Running, 4.0, 100), &c);
        assert_eq!(o.orders, [Order::Stop]);
        assert_eq!(o.pad.ly, 0);
        let mut m = Motor::new(&c);
        m.step(0, pad(0, 0.0), belt(Phase::Running, 4.0, 0), &c);
        let o = m.step(100, pad(b::ASSIST | b::A, 0.3), belt(Phase::Running, 4.0, 100), &c);
        assert!(m.paused && o.orders.contains(&Order::Stop));
        assert_eq!((o.pad.buttons, o.pad.ly), (b::A, axis(0.3)), "en pausa, tal cual, sin el botón de pausa");
    }

    #[test]
    fn no_data_while_moving_stops_it() {
        let c = Config::default();
        let mut m = Motor::new(&c);
        m.step(0, pad(0, 0.0), belt(Phase::Running, 4.0, 0), &c);
        let o = m.step(2500, pad(0, 0.0), belt(Phase::Running, 4.0, 0), &c);
        assert_eq!((o.orders.as_slice(), o.pad.ly), ([Order::Stop].as_slice(), 0));
        let o = m.step(2600, pad(0, 0.0), belt(Phase::Running, 4.0, 0), &c);
        assert!(o.orders.is_empty(), "una vez basta");
    }

    #[test]
    fn dpad_and_the_belts_own_buttons_change_the_walking_speed() {
        let c = Config::default();
        let mut m = Motor::new(&c);
        m.step(0, pad(0, 0.0), belt(Phase::Running, 4.0, 0), &c);
        let o = m.step(100, pad(b::UP, 0.0), belt(Phase::Running, 4.0, 100), &c);
        assert_eq!((sets(&o), o.pad.buttons & b::UP), (vec![4.5], 0));
        // Alguien la pone a 3,2 con los botones de la cinta y se queda ahí.
        for t in (7000..12000).step_by(500) {
            m.step(t, pad(0, 0.0), belt(Phase::Running, 3.2, t), &c);
        }
        assert_eq!(m.walk, 3.2);
    }

    #[test]
    fn limits_are_bodylinks() {
        let mut c = Config::default();
        c.max_speed = 6.0;
        c.run = 9.0;
        let c = c.fixed();
        let mut m = Motor::new(&c);
        m.step(0, pad(0, 0.0), belt(Phase::Running, 4.0, 0), &c);
        let o = m.step(100, pad(b::L3, 0.0), belt(Phase::Running, 4.0, 100), &c);
        assert_eq!(sets(&o), [6.0]);
        let o = m.step(800, pad(0, 0.0), belt(Phase::Running, 7.0, 800), &c);
        assert_eq!(sets(&o), [6.0], "si va más rápida que el máximo, se baja");
    }

    #[test]
    fn measuring_with_the_simulated_belt() {
        let c = Config::default();
        let mut m = Motor::new(&c);
        let mut s = Sim::new(0.5, 0);
        s.start(0);
        let mut t = 0;
        let mut asked = false;
        while t < 120_000 {
            let b = s.tick(t);
            let o = m.step(t, pad(0, 0.0), Some(b), &c);
            o.orders.iter().for_each(|x| s.order(*x));
            if b.phase == Phase::Running && !asked {
                asked = m.measure(t);
            }
            if m.measured.is_some() {
                break;
            }
            t += 100;
        }
        assert!((m.measured.unwrap() - 0.5).abs() < 0.05, "{:?}", m.measured);
    }
}

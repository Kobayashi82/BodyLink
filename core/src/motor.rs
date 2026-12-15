//! El motor: junta el mando real y la cinta y decide el mando virtual y lo que se le pide a la cinta.
//!
//! La regla: el juego sigue a la cinta, no al botón. Lo que acelera espera a que la cinta llegue; lo que frena va
//! enseguida.
//!
//! El stick izquierdo es el acelerador: adelante sube la velocidad de la cinta y atrás la baja, más deprisa cuanto más se
//! empuja; al soltarlo, se queda. Con la cinta parada, mantenerlo adelante la arranca. Atrás hasta el mínimo, y seguir, la
//! para; parada, atrás pasa al juego.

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
/// Hasta aquí, el stick está suelto: la palma apoyada no cambia la velocidad.
const DEAD: f64 = 0.25;
/// Para arrancar la cinta: el stick así de adelante durante este tiempo.
const START: f64 = 0.8;
const START_HOLD: i64 = 800;
/// Lo más despacio que va la cinta.
pub const MIN: f64 = 0.8;
/// Ya al mínimo, seguir tirando hacia atrás este tiempo la para.
const STOP_HOLD: i64 = 500;
/// Lo pedido con el stick no se aleja más que esto de lo que marca la cinta: al soltar, se queda casi donde está.
const LEAD: f64 = 1.0;
/// Entre dos cambios de velocidad con el stick, al menos esto: no inundar la cinta.
const EVERY: i64 = 300;
/// Para dejar de esprintar hay que bajar esto del umbral: en el borde, no parpadea.
const HYST: f64 = 0.3;
/// En la cuenta atrás, una vibración cada tanto.
const TICK: i64 = 1000;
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
    /// Cuántas vibraciones cortas da el mando real: una, avisa (va a arrancar, ya se mueve, ya corre); dos, no se puede.
    pub rumble: u8,
    /// Algo que contar en la pantalla.
    pub note: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
enum Measure {
    /// Bajando o subiendo a 3 km/h.
    ToLow(i64),
    /// Pedidos 6 km/h en este momento, yendo a esta velocidad.
    ToHigh(i64, f64),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Motor {
    pub mode: Mode,
    pub paused: bool,
    /// La velocidad pedida a la cinta.
    pub target: f64,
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
    /// Desde cuándo se tira hacia atrás ya al mínimo.
    #[serde(skip)]
    back_since: Option<i64>,
    /// Tras arrancar o parar con el stick, no hace nada más hasta soltarlo.
    #[serde(skip)]
    wait_release: bool,
    /// A la que vuelve el atajo de correr.
    #[serde(skip)]
    cruise: f64,
    /// La última velocidad mandada, y cuándo.
    #[serde(skip)]
    sent: (f64, i64),
    #[serde(skip)]
    last_step: i64,
    #[serde(skip)]
    next_tick: Option<i64>,
    #[serde(skip)]
    stopped_stale: bool,
}

impl Motor {
    pub fn new(c: &Config) -> Self {
        Self {
            mode: Mode::Walk, paused: false, target: c.walk, sprinting: false, measured: None, measuring: false, measure: None,
            prev: 0, moving: false, last_order: None, settle: (0.0, 0), pulse_until: 0, forward_since: None, back_since: None, wait_release: false,
            cruise: c.walk, sent: (0.0, 0), last_step: 0, next_tick: None, stopped_stale: false,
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
        let speed = tenth(speed.clamp(MIN, c.max_speed));
        self.sent = (speed, now);
        let o = Order::Set { speed, incline: incline.clamp(0.0, c.max_incline).round() };
        self.order(out, now, o);
    }

    /// El acelerador: cambia la velocidad pedida según el stick. `dt`, en segundos.
    fn throttle(&mut self, forward: f64, dt: f64, speed: f64, c: &Config) {
        // De 0 a 1 desde que sale de la zona muerta, al cuadrado: empujar poco afina.
        let push = ((forward.abs() - DEAD) / (1.0 - DEAD)).clamp(0.0, 1.0);
        if push <= 0.0 {
            return;
        }
        let d = push * push * c.throttle * dt;
        if forward > 0.0 {
            // Si estaba bajando, empieza desde donde va la cinta, no desde lo pedido.
            let from = self.target.max(speed);
            self.target = from.max((from + d).min(speed + LEAD)).min(c.max_speed);
        } else {
            let from = self.target.min(speed);
            self.target = from.min((from - d).max(speed - LEAD)).max(MIN);
        }
    }

    /// Una vuelta. `real`: el mando real, si hay. `belt`: lo último de la cinta, si hay enlace.
    pub fn step(&mut self, now: i64, real: Option<Pad>, belt: Option<Belt>, c: &Config) -> Output {
        let real = real.unwrap_or_default();
        let pressed = real.buttons & !self.prev;
        self.prev = real.buttons;
        // Tras un parón del bucle, no dar un salto.
        let dt = (now - self.last_step).clamp(0, 100) as f64 / 1000.0;
        self.last_step = now;
        let forward = real.forward();
        if forward.abs() < DEAD {
            self.wait_release = false;
        }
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
            self.wait_release = true;
            out.note = Some("Sin datos de la cinta: se ha pedido que pare.");
            self.end_moving(&mut out, now, c, sprint);
            return out;
        }
        self.stopped_stale = false;

        if self.paused {
            if moving || belt.is_some_and(|x| x.phase == Phase::Countdown) {
                self.order(&mut out, now, Order::Stop);
            }
            // Al salir de la pausa, el stick que venga empujado no arranca nada.
            self.wait_release = true;
            (self.forward_since, self.next_tick) = (None, None);
            out.note = Some("En pausa: el mando pasa tal cual.");
            self.end_moving(&mut out, now, c, sprint);
            return out;
        }

        let Some(belt) = belt.filter(|_| moving) else {
            self.end_moving(&mut out, now, c, sprint);
            if let Some(x) = belt {
                self.still(&mut out, now, forward, x.phase);
            }
            return out;
        };
        (self.forward_since, self.next_tick) = (None, None);

        if !self.moving {
            // Acaba de arrancar: a la velocidad de andar. El stick, si sigue adelante desde el arranque, ya acelera.
            self.moving = true;
            self.wait_release = false;
            self.back_since = None;
            self.settle = (belt.speed, now);
            (self.target, self.cruise) = (c.walk, c.walk);
            self.set(&mut out, now, c, self.target, belt.incline);
            out.rumble = 1;
        }

        // Si alguien cambia la velocidad con los botones de la cinta, esa es la nueva. Antes de mirar el
        // mando: si no, desharía lo que se acaba de pedir.
        if (belt.speed - self.settle.0).abs() > 0.05 {
            self.settle = (belt.speed, now);
        }
        let quiet = self.last_order.is_none_or(|(t, _)| now - t > QUIET);
        if self.measure.is_none() && quiet && now - self.settle.1 > SETTLED && (belt.speed - self.target).abs() > 0.25 {
            self.target = belt.speed.clamp(MIN, c.max_speed);
            self.sent = (tenth(self.target), now);
        }
        // Los botones de BodyLink no llegan al juego mientras se anda.
        out.pad.buttons &= !run;
        if self.measure.is_none() {
            if pressed & run != 0 {
                if self.target >= c.sprint_at {
                    self.target = self.cruise.min(c.walk.max(c.sprint_at - 0.5));
                } else {
                    (self.cruise, self.target) = (self.target, c.run);
                }
            }
            if c.buttons.dpad_speed {
                let d = if pressed & b::UP != 0 { c.step } else if pressed & b::DOWN != 0 { -c.step } else { 0.0 };
                self.target = (self.target + d).clamp(MIN, c.max_speed);
            }
            if !self.wait_release {
                self.throttle(forward, dt, belt.speed, c);
            }
        }
        if c.buttons.dpad_speed {
            out.pad.buttons &= !(b::UP | b::DOWN);
        }
        // Al mínimo y todavía tirando hacia atrás: parar.
        if forward < -DEAD && !self.wait_release && self.target <= MIN && belt.speed <= MIN + 0.25 {
            if now - *self.back_since.get_or_insert(now) >= STOP_HOLD {
                self.order(&mut out, now, Order::Stop);
                out.note = Some("La cinta se para.");
                out.pad.ly = 0;
                self.wait_release = true;
                self.end_moving(&mut out, now, c, sprint);
                return out;
            }
        } else {
            self.back_since = None;
        }
        if belt.incline > c.max_incline + 0.5 {
            self.set(&mut out, now, c, self.target, c.max_incline);
        }
        if belt.speed > c.max_speed + 0.2 {
            self.target = self.target.min(c.max_speed);
            self.set(&mut out, now, c, self.target, belt.incline);
        }
        self.measure_step(&mut out, now, c, &belt);

        if self.measure.is_none() && tenth(self.target) != self.sent.0 && (now - self.sent.1 >= EVERY || pressed != 0) {
            self.set(&mut out, now, c, self.target, belt.incline);
        }

        // El stick, según lo que marca la cinta, no lo pedido.
        let f = (belt.speed / c.stick_full).clamp(c.stick_min, 1.0);
        out.pad.ly = axis(f);
        // Esprinta al pasar del umbral de verdad, y lo suelta en cuanto se pide bajar, sin esperar a la cinta.
        let from = if self.sprinting { c.sprint_at - HYST } else { c.sprint_at };
        self.mode = if self.target >= from { Mode::Run } else { Mode::Walk };
        let fast = self.mode == Mode::Run && belt.speed >= from;
        self.sprint(&mut out, now, c, sprint, fast);
        out
    }

    /// Con la cinta sin andar: atrás y los lados pasan al juego; adelante, mantenido, la arranca.
    fn still(&mut self, out: &mut Output, now: i64, forward: f64, phase: Phase) {
        // El personaje no anda hacia delante hasta que anda la cinta. Y tras pararla tirando hacia atrás, tampoco anda
        // hacia atrás hasta soltar el stick y volver a tirar.
        if forward > 0.0 || self.wait_release || matches!(phase, Phase::Stopping | Phase::Countdown) {
            out.pad.ly = 0;
        }
        if phase == Phase::Countdown {
            out.note = Some("La cinta está a punto de arrancar.");
            if now >= *self.next_tick.get_or_insert(now) {
                self.next_tick = Some(now + TICK);
                out.rumble = 1;
            }
            // Arrepentirse: atrás la para antes de que se mueva.
            if forward < -START {
                self.order(out, now, Order::Stop);
                self.wait_release = true;
            }
            return;
        }
        self.next_tick = None;
        if phase == Phase::Fault {
            out.note = Some("Falta la llave de seguridad de la cinta: así no arranca.");
        }
        if forward < START || self.wait_release || phase == Phase::Stopping {
            self.forward_since = None;
            return;
        }
        if now - *self.forward_since.get_or_insert(now) < START_HOLD {
            return;
        }
        self.forward_since = None;
        self.wait_release = true;
        if phase == Phase::Fault {
            out.rumble = 2;
        } else {
            self.order(out, now, Order::Start);
            out.rumble = 1;
        }
    }

    /// Esprintar en el juego: lo pide `on`. Al empezar, el mando real vibra.
    fn sprint(&mut self, out: &mut Output, now: i64, c: &Config, sprint: u32, on: bool) {
        // El botón de esprintar del juego lo pone BodyLink, no el mando real.
        out.pad.buttons &= !sprint;
        if on != self.sprinting {
            self.sprinting = on;
            out.rumble = out.rumble.max(on as u8);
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
            Measure::ToLow(t) | Measure::ToHigh(t, _) => t,
        };
        if now - start > MEASURE_MAX {
            self.measure = None;
            self.measuring = false;
            out.note = Some("No se ha podido medir: la cinta no llegaba.");
            let s = self.target;
            self.set(out, now, c, s, belt.incline);
            return;
        }
        match m {
            Measure::ToLow(_) => {
                self.set(out, now, c, 3.0, belt.incline);
                if (belt.speed - 3.0).abs() < 0.15 {
                    self.measure = Some(Measure::ToHigh(now, belt.speed));
                    self.set(out, now, c, 6.0, belt.incline);
                }
            }
            Measure::ToHigh(t, from) => {
                self.set(out, now, c, 6.0, belt.incline);
                if belt.speed >= 5.9 {
                    let s = ((now - t) as f64 / 1000.0).max(0.1);
                    self.measured = Some((((belt.speed - from) / s) * 100.0).round() / 100.0);
                    self.measure = None;
                    self.measuring = false;
                    let w = self.target;
                    self.set(out, now, c, w, belt.incline);
                }
            }
        }
        out.note = out.note.or(Some("Midiendo la cinta: de 3 a 6 km/h."));
    }
}

/// Como la cinta, de 0,1 en 0,1.
fn tenth(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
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
    /// El motor y la cinta simulada juntos, como en el programa.
    struct Rig {
        c: Config,
        m: Motor,
        s: Sim,
        t: i64,
        orders: Vec<Order>,
        rumbles: u32,
    }
    impl Rig {
        fn new() -> Self {
            let c = Config::default();
            Self { m: Motor::new(&c), c, s: Sim::new(0.6, 0), t: 0, orders: vec![], rumbles: 0 }
        }
        /// El stick y los botones así durante `ms`. Devuelve lo último.
        fn hold(&mut self, ms: i64, buttons: u32, ly: f64) -> (Output, Belt) {
            let end = self.t + ms;
            loop {
                let b = self.s.tick(self.t);
                let o = self.m.step(self.t, pad(buttons, ly), Some(b), &self.c);
                o.orders.iter().for_each(|x| self.s.order(*x, self.t));
                self.orders.extend(&o.orders);
                self.rumbles += o.rumble as u32;
                self.t += 10;
                if self.t >= end {
                    return (o, b);
                }
            }
        }
        /// En marcha y ya a la velocidad de andar.
        fn walking() -> Self {
            let mut r = Self::new();
            r.hold(1000, 0, 1.0);
            let (_, b) = r.hold(12_000, 0, 0.0);
            assert_eq!((b.phase, b.speed), (Phase::Running, 4.0));
            r.orders.clear();
            r.rumbles = 0;
            r
        }
    }

    #[test]
    fn stopped_belt_back_and_sides_pass_but_forward_waits() {
        let c = Config::default();
        let mut m = Motor::new(&c);
        let o = m.step(0, Some(Pad { buttons: b::A | b::L3, lx: 100, ly: -20000, ..Pad::default() }), belt(Phase::Idle, 0.0, 0), &c);
        assert_eq!((o.pad.buttons, o.pad.lx, o.pad.ly), (b::A | b::L3, 100, -20000));
        let o = m.step(10, pad(0, 0.5), belt(Phase::Idle, 0.0, 10), &c);
        assert_eq!((o.pad.ly, o.orders.len()), (0, 0), "anda cuando anda la cinta");
        let o = m.step(20, pad(0, 0.5), None, &c);
        assert_eq!(o.pad.ly, axis(0.5), "sin cinta, es un mando normal");
    }

    #[test]
    fn holding_forward_starts_it_once() {
        let mut r = Rig::new();
        r.hold(700, 0, 1.0);
        assert!(r.orders.is_empty(), "un toque no la arranca");
        r.hold(300, 0, 1.0);
        assert_eq!(r.orders, [Order::Start]);
        let (o, b) = r.hold(1000, 0, 0.0);
        assert_eq!((b.phase, o.pad.ly), (Phase::Countdown, 0));
        r.hold(2500, 0, 0.0);
        assert_eq!(r.orders[1..], [Order::Set { speed: 4.0, incline: 0.0 }], "al moverse, a la de andar");
        assert!(r.rumbles >= 4, "al pedirlo, en la cuenta atrás y al moverse: {}", r.rumbles);
    }

    #[test]
    fn without_the_key_it_only_warns() {
        let c = Config::default();
        let mut m = Motor::new(&c);
        let mut buzz = 0;
        for t in (0..5000).step_by(10) {
            let o = m.step(t, pad(0, 1.0), belt(Phase::Fault, 0.0, t), &c);
            assert!(o.orders.is_empty());
            buzz += o.rumble;
        }
        assert_eq!(buzz, 2, "dos vibraciones, una vez");
    }

    #[test]
    fn pulling_back_cancels_the_countdown() {
        let mut r = Rig::new();
        r.hold(1000, 0, 1.0);
        r.hold(500, 0, 0.0);
        let (o, _) = r.hold(300, 0, -1.0);
        assert_eq!((r.orders.last(), o.pad.ly), (Some(&Order::Stop), 0));
    }

    #[test]
    fn the_stick_is_the_throttle() {
        let mut r = Rig::walking();
        r.hold(3000, 0, 1.0);
        let asked = r.m.target;
        assert!((5.0..=7.0).contains(&asked), "{asked}");
        let (_, b) = r.hold(6000, 0, 0.0);
        assert!((b.speed - asked).abs() < 0.11, "al soltar, se queda: {} y {asked}", b.speed);
        r.hold(2000, 0, -1.0);
        let (_, b) = r.hold(4000, 0, 0.0);
        assert!(b.speed < asked - 0.8 && b.phase == Phase::Running, "{}", b.speed);
        let before = r.m.target;
        r.hold(3000, 0, 0.2);
        assert_eq!(r.m.target, before, "la palma apoyada no cuenta");
        let n = r.orders.len();
        assert!(n < 30, "no se inunda la cinta: {n}");
    }

    #[test]
    fn it_never_passes_the_maximum() {
        let mut r = Rig::walking();
        let (_, b) = r.hold(30_000, 0, 1.0);
        assert_eq!(b.speed, r.c.max_speed);
    }

    #[test]
    fn back_to_the_minimum_and_on_stops_it_and_then_walks_backwards() {
        let mut r = Rig::walking();
        let (o, b) = r.hold(15_000, 0, -1.0);
        assert!(r.orders.contains(&Order::Stop));
        assert_eq!((b.phase, o.pad.ly), (Phase::Idle, 0), "sin soltar, el personaje no echa a andar hacia atrás");
        r.hold(100, 0, 0.0);
        let (o, _) = r.hold(100, 0, -1.0);
        assert_eq!(o.pad.ly, axis(-1.0));
    }

    #[test]
    fn easing_back_to_slow_does_not_stop_it() {
        let mut r = Rig::walking();
        while r.m.target > MIN {
            r.hold(50, 0, -1.0);
        }
        let (_, b) = r.hold(5000, 0, 0.0);
        assert_eq!((b.phase, b.speed), (Phase::Running, MIN));
    }

    #[test]
    fn walking_follows_the_belt_not_the_stick() {
        let c = Config::default();
        let mut m = Motor::new(&c);
        let o = m.step(0, pad(0, 0.0), belt(Phase::Running, 1.0, 0), &c);
        assert_eq!(o.pad.ly, axis(c.stick_min), "aunque vaya muy despacio, el personaje se mueve");
        let o = m.step(100, pad(0, 0.0), belt(Phase::Running, 2.5, 100), &c);
        assert_eq!(o.pad.ly, axis(0.5));
        let o = m.step(200, pad(0, -0.5), belt(Phase::Running, 6.0, 200), &c);
        assert_eq!(o.pad.ly, axis(1.0));
    }

    #[test]
    fn sprint_comes_alone_waits_for_the_belt_and_goes_at_once() {
        let mut r = Rig::walking();
        let mut first = None;
        for _ in 0..1500 {
            let (o, b) = r.hold(10, 0, 1.0);
            if o.pad.buttons & b::L3 != 0 {
                first = first.or(Some(b.speed));
            }
        }
        assert_eq!(first, Some(r.c.sprint_at), "esprinta solo, al pasar de verdad del umbral");
        assert_eq!(r.rumbles, 1);
        r.hold(2500, 0, -1.0);
        assert!(!r.m.sprinting);
    }

    #[test]
    fn l3_jumps_to_run_and_back() {
        let mut r = Rig::walking();
        let (o, _) = r.hold(10, b::L3, 0.0);
        assert_eq!((sets(&o), o.pad.buttons), (vec![7.5], 0), "el L3 real no llega al juego");
        let (o, b) = r.hold(9000, 0, 0.0);
        assert!(b.speed == 7.5 && r.m.sprinting && o.pad.buttons & b::L3 != 0);
        let (o, _) = r.hold(10, b::L3, 0.0);
        assert_eq!(sets(&o), [4.0]);
        assert!(!r.m.sprinting && o.pad.buttons & b::L3 == 0, "el sprint se suelta ya");
    }

    #[test]
    fn toggle_sprint_is_one_press_each_way() {
        let mut r = Rig::walking();
        r.c.buttons.sprint_style = "toggle".into();
        r.hold(10, b::L3, 0.0);
        let mut presses = 0;
        let mut was = false;
        for _ in 0..900 {
            let on = r.hold(10, 0, 0.0).0.pad.buttons & b::L3 != 0;
            presses += (on && !was) as u32;
            was = on;
        }
        assert_eq!((presses, was), (1, false), "una pulsación, y soltado");
    }

    #[test]
    fn pause_stops_and_hands_the_pad_back() {
        let mut r = Rig::walking();
        let (o, _) = r.hold(10, b::ASSIST | b::A, 0.3);
        assert!(r.m.paused && o.orders.contains(&Order::Stop));
        assert_eq!((o.pad.buttons, o.pad.ly), (b::A, axis(0.3)), "en pausa, tal cual, sin el botón de pausa");
        r.hold(8000, 0, 1.0);
        r.orders.clear();
        r.hold(10, b::ASSIST, 1.0);
        r.hold(3000, 0, 1.0);
        assert!(!r.m.paused && r.orders.is_empty(), "al salir de la pausa con el stick adelante no arranca");
        r.hold(100, 0, 0.0);
        r.hold(1000, 0, 1.0);
        assert_eq!(r.orders, [Order::Start]);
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
    fn dpad_and_the_belts_own_buttons_change_the_speed() {
        let c = Config::default();
        let mut m = Motor::new(&c);
        m.step(0, pad(0, 0.0), belt(Phase::Running, 4.0, 0), &c);
        let o = m.step(100, pad(b::UP, 0.0), belt(Phase::Running, 4.0, 100), &c);
        assert_eq!((sets(&o), o.pad.buttons & b::UP), (vec![4.5], 0));
        // Alguien la pone a 3,2 con los botones de la cinta y se queda ahí.
        for t in (7000..12000).step_by(500) {
            let o = m.step(t, pad(0, 0.0), belt(Phase::Running, 3.2, t), &c);
            assert!(o.orders.is_empty(), "no se le lleva la contraria");
        }
        assert_eq!(m.target, 3.2);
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
        let mut r = Rig::walking();
        r.s.rate = 0.5;
        assert!(r.m.measure(r.t));
        while r.m.measured.is_none() && r.t < 120_000 {
            r.hold(100, 0, 0.0);
        }
        assert!((r.m.measured.unwrap() - 0.5).abs() < 0.05, "{:?}", r.m.measured);
    }
}

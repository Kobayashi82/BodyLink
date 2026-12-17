//! El motor: junta el mando real, la cinta y lo que cuenta el juego, y decide el mando virtual y lo que se le pide a la
//! cinta.
//!
//! La regla: el juego sigue a la cinta, no al botón, al acelerar y al frenar.
//!
//! - La primera vez, mantener el stick adelante arranca la cinta. Después no se para sola: con el personaje quieto va al
//!   mínimo, y así al volver a empujar el personaje anda al momento, sin cuenta atrás.
//! - El stick izquierdo es el acelerador: adelante sube la velocidad y atrás la baja, más deprisa cuanto más se empuja; al
//!   soltarlo, se queda. Atrás hasta el mínimo, el personaje se para.
//! - El botón de parar: un toque, el personaje quieto y la cinta al mínimo; mantenido, la cinta se para.
//! - Manos libres (otro botón): el mando pasa tal cual y la cinta va al mínimo, hasta pulsarlo otra vez o el de parar.
//! - En combate, en un diálogo o a caballo, el mando pasa tal cual y la cinta va al mínimo. Pero si el combate empieza
//!   corriendo, se sigue corriendo: igual se quiere huir.

use serde::Serialize;

use crate::{
    Belt, Order, Phase,
    config::Config,
    game::Game,
    pad::{Pad, axis, b, button},
};

/// Sin datos de la cinta durante esto, con ella en marcha, se para por si acaso.
/// Tras cada orden la cinta calla 1,5 segundos (medido): menos que eso no es haberla perdido.
const STALE: i64 = 4000;
/// Una pulsación del botón de esprintar, en los juegos en que se pulsa una vez.
const PULSE: i64 = 120;
/// Con `tap`, cada cuánto se pulsa (ms).
const TAP_EVERY: i64 = 240;
/// Con un stick progresivo, cuánto se corrige por cada km/h de más o de menos y segundo.
const STICK_FIX: f64 = 0.02;
/// Con el sprint de interruptor, cuánto se espera (ms) a que el juego haga caso antes de volver a pulsar.
const SPRINT_SYNC: i64 = 2500;
/// Hasta aquí, el stick está suelto: la palma apoyada no cambia la velocidad.
const DEAD: f64 = 0.25;
/// Un empujón así de fuerte ya es un toque: cambia un escalón al momento. Mantenido, después de `RAMP`, sigue cambiando.
const TAP: f64 = 0.5;
const RAMP: i64 = 500;
/// Para arrancar la cinta: el stick así de adelante durante este tiempo.
const START: f64 = 0.8;
const START_HOLD: i64 = 800;
/// Andando, el stick atrás mantenido este rato (ms) baja la cinta al mínimo de una vez.
const BACK_HOLD: i64 = 1000;
/// Por debajo de esto (km/h) lo que diga la cámara no cuenta: al mínimo de la cinta los pasos son muy cortos, y K-Fitness
/// no siempre los ve (medido: a 0,8, el 70 % del tiempo; desde 1, siempre).
const CAMERA_FROM: f64 = 1.0;
/// Lo más despacio que va la cinta.
pub const MIN: f64 = 0.8;
/// Mantener el botón de parar este tiempo para la cinta del todo.
const LONG: i64 = 700;
/// Lo pedido con el stick no se aleja más que esto de lo que marca la cinta: al soltar, se queda casi donde está.
const LEAD: f64 = 1.5;
/// El combate tiene que llevar acabado este rato para volver al modo cinta.
const CALM: i64 = 1500;
/// Por debajo de estos km/h, el personaje está quieto, y la inclinación no se toca.
const STILL: f64 = 0.5;
/// Agotado el aguante, no se vuelve a esprintar hasta tenerlo lleno. El máximo baja con el hambre, el sueño o las heridas, y
/// no siempre llega al de antes: si deja de subir durante `FULL_HOLD`, por encima de `FULL_MIN`, también está lleno.
const FULL: f64 = 0.95;
const FULL_MIN: f64 = 0.2;
const FULL_HOLD: i64 = 1500;
/// Para dejar de esprintar hay que bajar esto del umbral: en el borde, no parpadea.
const HYST: f64 = 0.3;
/// En la cuenta atrás, una vibración cada tanto.
const TICK: i64 = 1000;
/// La misma orden no se repite antes de esto: hay que dejar que la cinta conteste.
const AGAIN: i64 = 2500;
/// Mientras se empuja el stick, la velocidad se manda a saltos de esto: cada orden cuesta segundo y medio sin datos.
const JUMP: f64 = 0.5;
/// Si la velocidad no cambia en este rato y no es la pedida, la ha cambiado alguien con los botones de la cinta.
const SETTLED: i64 = 3000;
/// Tras una orden, esperar esto antes de pensar que la han cambiado a mano.
const QUIET: i64 = 6000;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Walk,
    Run,
}

/// Los pitidos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Beep {
    HandsOn,
    HandsOff,
    /// Sin aguante: la cinta baja.
    Tired,
}

/// Lo que sale en cada vuelta.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Output {
    /// El mando que ve el juego.
    pub pad: Pad,
    pub orders: Vec<Order>,
    /// Cuántas vibraciones cortas da el mando real: una, avisa (va a arrancar, ya se mueve, ya corre); dos, no se puede.
    pub rumble: u8,
    /// El tope de velocidad del personaje, en km/h, para el mod. `None`: sin tope, el juego manda.
    pub character: Option<f64>,
    pub beep: Option<Beep>,
    /// Algo que contar en la pantalla.
    pub note: Option<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Motor {
    pub mode: Mode,
    pub paused: bool,
    /// La velocidad pedida a la cinta.
    pub target: f64,
    /// El personaje está quieto, con la cinta al mínimo.
    pub standing: bool,
    /// El mando pasa tal cual por lo que pasa en el juego (combate, diálogo, a caballo).
    pub free: bool,
    /// Manos libres, pedido con su botón.
    pub hands: bool,
    /// El personaje se ha quedado sin aguante: ni esprintar ni subir hasta que lo recupere.
    pub tired: bool,
    /// Tras agotarse no se esprinta por velocidad: hay que pedirlo con L3, o bajar antes a andar.
    pub locked: bool,
    /// La velocidad de correr se pidió con L3 y no se ha tocado después: otro L3 vuelve a la de antes.
    #[serde(skip)]
    jumped: bool,
    /// El aguante más alto desde que se agotó, y cuándo se vio.
    #[serde(skip)]
    recovered: (f64, i64),
    /// Pedido desde la ventana o el icono: como pulsar su botón.
    #[serde(skip)]
    ask_hands: bool,
    /// El combate empezó corriendo: se sigue con la cinta hasta que acabe o se pulse parar.
    pub fleeing: bool,
    /// El juego está esprintando.
    pub sprinting: bool,
    /// A la que va la cinta de verdad, calculada: lo que marca se adelanta.
    pub real: f64,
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
    /// Con `tap`: trotando, el botón se mantiene.
    #[serde(skip)]
    trot_held: bool,
    #[serde(skip)]
    forward_since: Option<i64>,
    /// Desde cuándo se mantiene el botón de parar.
    #[serde(skip)]
    button_since: Option<i64>,
    /// Desde cuándo se tira del stick hacia atrás andando.
    #[serde(skip)]
    back_since: Option<i64>,
    /// Lo que dice la cámara de la cinta (de K-Fitness): si se anda en ella. `None`: no hay, o no lo sabe.
    pub seen: Option<bool>,
    #[serde(skip)]
    seen_was: Option<bool>,
    /// Desde cuándo la cámara no te ve andar.
    unseen_since: Option<i64>,
    /// La última vez que el juego pedía el mando tal cual.
    #[serde(skip)]
    busy_at: i64,
    /// Tras arrancar o pararse con el stick, no hace nada más hasta soltarlo.
    #[serde(skip)]
    wait_release: bool,
    /// A la que vuelve el atajo de correr.
    #[serde(skip)]
    cruise: f64,
    /// La última velocidad mandada, y cuándo.
    #[serde(skip)]
    sent: (f64, i64),
    /// La cinta ya ha marcado la última velocidad pedida, o la última inclinación.
    #[serde(skip)]
    confirmed: bool,
    #[serde(skip)]
    tilt_confirmed: bool,
    /// Desde cuándo hace falta cambiarla.
    #[serde(skip)]
    tilt_since: Option<i64>,
    /// La inclinación pedida por la cuesta del juego, y cuándo.
    #[serde(skip)]
    tilt: Option<(f64, i64)>,
    #[serde(skip)]
    trotting: bool,
    /// Con un stick progresivo, lo que se le suma para que el personaje vaya a lo que toca: aprendido de su velocidad.
    #[serde(skip)]
    stick_fix: f64,
    /// Para medir un juego (solo con la cinta simulada): el stick, fijo a esto mientras se anda.
    #[serde(skip)]
    pub test_stick: Option<f64>,
    /// Y los dos gatillos apretados (en Death Stranding, agarrar las correas).
    #[serde(skip)]
    pub test_grip: bool,
    /// A cuánto va el personaje, si el juego lo dice; y desde cuándo no esprinta cuando debería (o al revés).
    #[serde(skip)]
    game_speed: Option<f64>,
    #[serde(skip)]
    sprint_off_since: Option<i64>,
    /// Desde cuándo se empuja el stick, y hacia dónde: el primer empujón es un escalón entero.
    #[serde(skip)]
    push: Option<(i64, bool)>,
    #[serde(skip)]
    last_step: i64,
    #[serde(skip)]
    next_tick: Option<i64>,
    #[serde(skip)]
    stopped_stale: bool,
}

impl Default for Motor {
    fn default() -> Self {
        Self::new()
    }
}

impl Motor {
    pub fn new() -> Self {
        Self {
            mode: Mode::Walk, paused: false, target: MIN, standing: true, free: false, hands: false, tired: false, locked: false, jumped: false, recovered: (0.0, 0), ask_hands: false, fleeing: false, sprinting: false, real: 0.0,
            prev: 0, moving: false, last_order: None, settle: (0.0, 0), pulse_until: 0, trot_held: false, forward_since: None, button_since: None, back_since: None, seen: None, seen_was: None, unseen_since: None, busy_at: i64::MIN / 2, wait_release: false,
            cruise: MIN, sent: (0.0, 0), confirmed: false, tilt_confirmed: false, tilt_since: None, tilt: None, trotting: false, stick_fix: 0.0, test_stick: None, test_grip: false, game_speed: None, sprint_off_since: None, push: None, last_step: 0, next_tick: None, stopped_stale: false,
        }
    }

    /// El botón de pausa de la ventana.
    pub fn set_paused(&mut self, on: bool) {
        self.paused = on;
    }

    /// Manos libres o volver, como con su botón.
    pub fn ask_hands(&mut self) {
        self.ask_hands = true;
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
        self.confirmed = false;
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
            self.target = from.max((from + d).min(speed + LEAD)).min(c.run.max(self.target));
        } else {
            let from = self.target.min(speed);
            self.target = from.min((from - d).max(speed - LEAD)).max(MIN);
        }
    }

    /// El personaje quieto y la cinta al mínimo.
    fn stand(&mut self) {
        self.target = MIN;
        self.standing = true;
        self.mode = Mode::Walk;
    }

    /// De manos libres a la cinta, con el personaje quieto.
    fn leave_hands(&mut self, out: &mut Output) {
        if self.hands {
            (self.hands, self.free, self.busy_at) = (false, false, i64::MIN / 2);
            self.stand();
            self.wait_release = true;
            out.beep = Some(Beep::HandsOff);
        }
    }

    /// Lo que pasa en el juego: pone `free` (el mando, tal cual) y `fleeing`.
    fn watch_game(&mut self, now: i64, game: Option<Game>, moving: bool) {
        let g = game.unwrap_or_default();
        let combat_starts = g.combat && now - self.busy_at > CALM;
        if g.combat || g.dialog || g.mounted || self.hands {
            self.busy_at = now;
        }
        if now - self.busy_at > CALM {
            if self.free {
                // Vuelve el modo cinta: el personaje sigue si el stick sigue empujado, desde el mínimo.
                self.free = false;
                self.stand();
                self.wait_release = !moving;
            }
            self.fleeing = false;
            return;
        }
        if combat_starts && moving && self.mode == Mode::Run {
            self.fleeing = true;
        }
        if g.dialog || g.mounted || self.hands {
            self.fleeing = false;
        }
        if !self.fleeing && !self.free {
            self.free = true;
            self.stand();
        }
    }

    /// Una vuelta. `real`: el mando real, si hay. `belt`: lo último de la cinta, si hay enlace. `game`: lo último del juego,
    /// si lo cuenta.
    pub fn step(&mut self, now: i64, real: Option<Pad>, belt: Option<Belt>, game: Option<Game>, c: &Config) -> Output {
        self.game_speed = game.map(|g| g.speed);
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
        let hands = button(&c.buttons.hands);
        // Estos botones no llegan al juego: son de BodyLink.
        let ours = pause | hands;
        out.pad.buttons &= !ours;
        let asked = std::mem::take(&mut self.ask_hands);
        if asked || hands != 0 && pressed & hands != 0 {
            if self.paused {
                // Parada con el botón: de la pausa a manos libres, sin arrancarla.
                (self.paused, self.hands, self.wait_release) = (false, true, true);
                out.beep = Some(Beep::HandsOn);
            } else if self.hands {
                self.leave_hands(&mut out);
            } else {
                self.hands = true;
                out.beep = Some(Beep::HandsOn);
            }
        }
        if pause != 0 && pressed & pause != 0 {
            if self.paused {
                self.paused = false;
            } else {
                // Al pulsar ya frena; si se mantiene, además se para.
                self.button_since = Some(now);
                self.leave_hands(&mut out);
                self.fleeing = false;
                self.stand();
                self.wait_release = true;
            }
        }
        if pause != 0 && !real.has(pause) {
            self.button_since = None;
        }
        if self.button_since.is_some_and(|t| now - t >= LONG) {
            self.button_since = None;
            self.paused = true;
            out.rumble = 1;
        }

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
            out.note = Some("En pausa: la cinta, parada, y el mando pasa tal cual.");
            self.end_moving(&mut out, now, c, sprint);
            return out;
        }
        self.watch_game(now, game, moving);

        let Some(belt) = belt.filter(|_| moving) else {
            self.end_moving(&mut out, now, c, sprint);
            if self.free {
                self.forward_since = None;
                out.note = Some(if self.hands { "Manos libres: el mando pasa tal cual." } else { "Combate, diálogo, a caballo o en un vehículo: el mando pasa tal cual." });
            } else if let Some(x) = belt {
                self.still(&mut out, now, forward, x.phase);
            }
            return out;
        };
        (self.forward_since, self.next_tick) = (None, None);

        if !self.moving {
            // Acaba de arrancar, al mínimo. El stick, si sigue adelante desde el arranque, ya acelera.
            self.moving = true;
            self.wait_release = false;
            self.stand();
            (self.tilt, self.tilt_confirmed) = (None, false);
            self.settle = (belt.speed, now);
            self.real = belt.speed;
            self.sent = (tenth(belt.speed.max(MIN)), now);
            out.rumble = 1;
            if belt.speed > MIN + 0.25 {
                // Ya andaba cuando se ha abierto BodyLink: sigue a su velocidad.
                (self.target, self.standing) = (belt.speed.min(c.max_speed), false);
            }
        }

        // Los botones de la propia cinta. Cuando ya marca lo que se le pidió, si luego marca otra cosa es que la han cambiado
        // ahí: esa es la velocidad. (A veces manda un cero suelto: eso no cuenta.) Antes de mirar el mando: si no,
        // desharía lo que se acaba de pedir.
        if (belt.speed - self.settle.0).abs() > 0.05 {
            self.settle = (belt.speed, now);
        }
        if belt.at > self.sent.1 {
            let other = (belt.speed - self.sent.0).abs() > 0.05;
            // Si nunca llega a marcar lo pedido, se espera a que lleve un rato quieta en otra velocidad.
            let settled = now - self.sent.1 > QUIET && now - self.settle.1 > SETTLED;
            if !other {
                self.confirmed = true;
            } else if (self.confirmed || settled) && belt.speed >= MIN - 0.05 {
                self.target = belt.speed.clamp(MIN, c.max_speed);
                self.standing = self.target <= MIN;
                self.real = belt.speed;
                self.sent.0 = tenth(belt.speed);
                self.confirmed = true;
            }
            if self.tilt.is_some_and(|t| (belt.incline - t.0).abs() < 0.5) {
                self.tilt_confirmed = true;
            }
        }
        self.real = if self.real < belt.speed { (self.real + c.belt_rate * dt).min(belt.speed) } else { (self.real - c.brake_rate * dt).max(belt.speed) };

        // La cámara deja de verte andar (quieto en los laterales, o te has bajado): como un toque del botón central. Solo al
        // cambiar: si luego se empuja el stick, manda el stick.
        let seen = self.seen.filter(|_| c.camera);
        // Desde cuándo dice, sin parar, que no andas. Si duda, es que vuelve a ver pasos: se empieza otra vez.
        if seen == Some(false) {
            self.unseen_since.get_or_insert(now);
        } else {
            self.unseen_since = None;
        }
        if self.real < CAMERA_FROM {
            self.unseen_since = None;
            // Despacio no se fía: y al acelerar, tiene que haberle visto andar antes de contar que se ha parado.
            self.seen_was = Some(false);
        } else if self.unseen_since.is_some_and(|t| (now - t) as f64 >= c.camera_wait * 1000.0) && self.seen_was == Some(true) && !self.standing && !self.free {
            self.seen_was = Some(false);
            self.fleeing = false;
            self.stand();
            self.wait_release = true;
            out.rumble = out.rumble.max(1);
        }
        if self.real >= CAMERA_FROM && seen == Some(true) {
            self.seen_was = seen;
        }
        if seen == Some(false) && self.standing {
            out.note = Some("La cámara no te ve andar en la cinta: el personaje espera.");
        }

        if self.free {
            self.speed_order(&mut out, now, c, &belt, game, false, pressed & pause != 0);
            self.sprint(&mut out, now, c, sprint, false);
            // El sprint y el salto a correr son del juego aquí: el mando, tal cual.
            out.pad.buttons = real.buttons & !ours;
            out.note = Some(if self.hands { "Manos libres: el mando pasa tal cual y la cinta va al mínimo." } else { "Combate, diálogo, a caballo o en un vehículo: el mando pasa tal cual y la cinta va al mínimo." });
            return out;
        }

        // Sin aguante, el personaje ya no esprinta: la cinta baja a trotar con él. Subir otra vez, solo quien anda.
        let stamina = game.and_then(|g| g.stamina).filter(|_| c.rest);
        let trot = (c.sprint_at - HYST - 0.1).max(MIN);
        if self.tired {
            if let Some(s) = stamina.filter(|s| *s > self.recovered.0 + 0.002) {
                self.recovered = (s, now);
            }
            let (most, at) = self.recovered;
            self.tired = stamina.is_some() && most < FULL && !(most >= FULL_MIN && now - at >= FULL_HOLD);
        } else if self.sprinting && stamina.is_some_and(|s| s <= 0.005) {
            (self.tired, self.locked) = (true, true);
            self.recovered = (0.0, now);
            out.beep = Some(Beep::Tired);
            self.target = self.target.min(trot);
        }
        let before = self.target;

        // Los botones de BodyLink no llegan al juego mientras se anda.
        out.pad.buttons &= !run;
        let stop_now = pressed & pause != 0;
        // Un cambio entero (un toque, L3): no hace falta juntarlo con más.
        let mut whole = false;
        if pressed & run != 0 {
            whole = true;
            if self.target >= c.sprint_at && !self.locked {
                // Empujando adelante se hunde el stick sin querer: eso no puede ser para frenar.
                if forward < DEAD {
                    self.target = if self.jumped { self.cruise.min(trot) } else { trot };
                    self.jumped = false;
                }
            } else if !self.tired {
                (self.cruise, self.target) = (self.target, c.run.max(self.target));
                (self.jumped, self.locked) = (true, false);
            }
            self.standing = self.target <= MIN;
        }
        if c.buttons.dpad_speed {
            let d = if pressed & b::UP != 0 { c.step } else if pressed & b::DOWN != 0 { -c.step } else { 0.0 };
            if d != 0.0 {
                self.target = (self.target + d).clamp(MIN, c.run.max(self.target));
                self.standing = self.target <= MIN;
            }
        }
        // Un segundo atrás: al mínimo de una vez, y sigue andando.
        if forward < -DEAD && !self.wait_release && !self.standing && self.target > MIN {
            if now - *self.back_since.get_or_insert(now) >= BACK_HOLD {
                (self.target, self.wait_release, whole) = (MIN, true, true);
                self.jumped = false;
            }
        } else {
            self.back_since = None;
        }
        if !self.wait_release && !(self.standing && forward < 0.0) {
            if forward.abs() < DEAD {
                self.push = None;
            } else if forward.abs() >= TAP && self.push.is_none_or(|(_, up)| up != (forward > 0.0)) {
                self.push = Some((now, forward > 0.0));
                self.target = (self.target + c.step.copysign(forward)).clamp(MIN, c.run.max(self.target));
                self.jumped &= self.target == before;
                whole = true;
            } else if self.push.is_none_or(|(t, _)| now - t >= RAMP) {
                self.throttle(forward, dt, belt.speed, c);
                self.jumped &= self.target == before;
            }
            // Atrás nunca le para (decisión del usuario): al mínimo, sigue andando despacio. Se para con el botón central.
            if forward > DEAD {
                self.standing = false;
            }
        }
        if self.target < c.trot_at {
            self.locked = false;
        }
        if self.tired && self.target > trot.max(before) {
            self.target = trot.max(before);
        }
        if c.buttons.dpad_speed {
            out.pad.buttons &= !(b::UP | b::DOWN);
        }
        if belt.incline > c.max_incline + 0.5 {
            self.set(&mut out, now, c, self.target, c.max_incline);
        }
        if belt.speed > c.max_speed + 0.2 {
            self.target = self.target.min(c.max_speed);
            self.set(&mut out, now, c, self.target, belt.incline);
        }
        self.speed_order(&mut out, now, c, &belt, game, forward.abs() > DEAD && !self.wait_release && !whole, stop_now);

        let braking = self.standing && self.real > MIN + 0.2;
        if self.standing && !braking {
            // Quieto: atrás y los lados, del mando; adelante no llega nunca, porque ya habría dejado de estar quieto.
            if forward > 0.0 || self.wait_release {
                out.pad.ly = 0;
            }
            (self.trotting, self.trot_held) = (false, false);
            self.sprint(&mut out, now, c, sprint, false);
            return out;
        }
        // El stick, según la velocidad de la cinta, no la pedida. Al pararse, el personaje frena con ella.
        let mut stick = c.stick(self.real, self.trotting);
        if c.analog {
            // No hay tope que ponerle: se mira a cuánto va y se inclina más o menos (despacio, y solo andando).
            if let Some(g) = game.filter(|g| g.speed > 1.0 && !self.sprinting && stick < 1.0) {
                self.stick_fix = (self.stick_fix + STICK_FIX * (c.character(self.real) - g.speed) * dt).clamp(-0.3, 0.3);
            }
            stick = (stick + self.stick_fix).clamp(c.stick_walk, 1.0);
        }
        if let Some(t) = self.test_stick {
            stick = t;
            if self.test_grip {
                (out.pad.lt, out.pad.rt) = (255, 255);
            }
        }
        self.trotting = stick > c.stick_walk;
        out.pad.ly = axis(stick);
        out.character = Some(c.character(self.real));
        // Esprinta al pasar del umbral de verdad, y lo deja al bajar de él.
        let from = if self.sprinting { c.sprint_at - HYST } else { c.sprint_at };
        self.mode = if self.target >= from { Mode::Run } else { Mode::Walk };
        // Agotado, se suelta ya, aunque la cinta aún vaya rápida: pulsado, no se recupera.
        let fast = self.real >= from && !self.tired && !self.locked;
        self.sprint(&mut out, now, c, sprint, fast);
        if c.buttons.sprint_style == "tap" {
            self.trot_held = !self.sprinting && self.real >= c.trot_at - if self.trot_held { HYST } else { 0.0 };
            if self.trot_held {
                out.pad.buttons |= sprint;
            }
        }
        out
    }

    /// La inclinación que toca, si hay que cambiarla: la cuesta del juego, hasta el máximo. También en combate, en un diálogo
    /// o a caballo: el terreno es el mismo.
    fn tilt_to(&mut self, now: i64, c: &Config, belt: &Belt, game: Option<Game>) -> Option<f64> {
        let wanted = game.filter(|g| c.slope && g.speed >= STILL).and_then(|g| {
            let (is, _) = self.tilt.unwrap_or((belt.incline, 0));
            let to = (g.slope * c.tilt.part).clamp(0.0, c.max_incline).round();
            // Un punto es casi llano, y desde ahí no se podría volver a cero.
            let to = if to < c.tilt.step { 0.0 } else { to };
            // Con los botones de la cinta no se cambia: manda el juego, y se vuelve a pedir.
            let moved = self.tilt_confirmed && (belt.incline - is).abs() >= 0.5;
            (moved || (to - is).abs() >= c.tilt.step).then_some(to)
        });
        if wanted.is_none() {
            self.tilt_since = None;
        }
        let to = wanted?;
        let since = *self.tilt_since.get_or_insert(now);
        ((now - since) as f64 >= c.tilt.hold * 1000.0 && self.tilt.is_none_or(|t| (now - t.1) as f64 >= c.tilt.every * 1000.0)).then_some(to)
    }

    /// Manda la velocidad pedida si ha cambiado. Nunca dos órdenes sin que la cinta haya contestado a la primera: con órdenes
    /// seguidas no manda datos, se la daría por perdida y se pararía. Lo que se pida entre medias va junto en la siguiente.
    /// `pushing`: el stick sigue empujando, y conviene juntar el cambio. `urgent`: el botón de parar, que no espera.
    fn speed_order(&mut self, out: &mut Output, now: i64, c: &Config, belt: &Belt, game: Option<Game>, pushing: bool, urgent: bool) {
        let tilt = self.tilt_to(now, c, belt, game);
        let to = tenth(self.target.min(c.max_speed));
        let end = to <= MIN || to >= tenth(c.run);
        if (to == self.sent.0 && tilt.is_none()) || (pushing && !end && !urgent && (to - self.sent.0).abs() < JUMP) {
            return;
        }
        if urgent || belt.at > self.sent.1 {
            if let Some(v) = tilt {
                (self.tilt, self.tilt_confirmed) = (Some((v, now)), false);
            }
            let incline = if c.slope && game.is_some() { self.tilt.map_or(belt.incline, |t| t.0) } else { belt.incline };
            self.set(out, now, c, self.target, incline);
        }
    }

    /// Con la cinta parada: atrás y los lados pasan al juego; adelante, mantenido, la arranca.
    fn still(&mut self, out: &mut Output, now: i64, forward: f64, phase: Phase) {
        // El personaje no anda hacia delante hasta que anda la cinta.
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
        // Con un interruptor (Death Stranding), el juego también lo apaga solo: si frena, gira o pisa mal. Se mira a cuánto
        // va: si no esprinta cuando toca, o sigue cuando ya no, otra pulsación. Con calma: arrancar a esprintar lleva un rato.
        if c.analog && c.buttons.sprint_style == "toggle" && let Some(v) = self.game_speed {
            let fast = v > c.gears[2] + 2.0;
            if fast == self.sprinting || now < self.pulse_until + SPRINT_SYNC {
                self.sprint_off_since = None;
            } else if now - *self.sprint_off_since.get_or_insert(now) >= SPRINT_SYNC {
                (self.pulse_until, self.sprint_off_since) = (now + PULSE, None);
            }
        }
        let pressed = match c.buttons.sprint_style.as_str() {
            "toggle" => now < self.pulse_until,
            // Unas cuatro pulsaciones por segundo.
            "tap" => self.sprinting && now.rem_euclid(TAP_EVERY) < TAP_EVERY / 2,
            _ => self.sprinting,
        };

        if pressed {
            out.pad.buttons |= sprint;
        }
    }

    /// La cinta ya no está andando: se suelta todo lo de andar enseguida.
    fn end_moving(&mut self, out: &mut Output, now: i64, c: &Config, sprint: u32) {
        if self.moving || self.sprinting {
            self.moving = false;
            self.mode = Mode::Walk;
            // Lo aprendido vale para esta vez: con otra carga u otro sitio, se vuelve a empezar.
            self.stick_fix = 0.0;
            self.stand();
            self.sprint(out, now, c, sprint, false);
        }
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
    const COMBAT: Option<Game> = Some(Game { combat: true, dialog: false, mounted: false, speed: 0.0, height: 0.0, slope: 0.0, stamina: None, at: 0 });
    const DIALOG: Option<Game> = Some(Game { combat: false, dialog: true, mounted: false, speed: 0.0, height: 0.0, slope: 0.0, stamina: None, at: 0 });

    /// El motor y la cinta simulada juntos, como en el programa. La simulada calla tras cada orden, como la de verdad.
    struct Rig {
        c: Config,
        m: Motor,
        s: Sim,
        t: i64,
        game: Option<Game>,
        orders: Vec<Order>,
        rumbles: u32,
    }
    impl Rig {
        fn new() -> Self {
            Self { m: Motor::new(), c: Config::default(), s: Sim::new(0.6, 0), t: 0, game: None, orders: vec![], rumbles: 0 }
        }
        /// El stick y los botones así durante `ms`. Devuelve lo último.
        fn hold(&mut self, ms: i64, buttons: u32, ly: f64) -> (Output, Belt) {
            let end = self.t + ms;
            loop {
                let b = self.s.tick(self.t);
                let o = self.m.step(self.t, pad(buttons, ly), Some(b), self.game, &self.c);
                o.orders.iter().for_each(|x| self.s.order(*x, self.t));
                self.orders.extend(&o.orders);
                self.rumbles += o.rumble as u32;
                self.t += 10;
                if self.t >= end {
                    return (o, b);
                }
            }
        }
        /// La cinta en marcha, al mínimo, y el personaje quieto.
        fn started() -> Self {
            let mut r = Self::new();
            r.hold(1000, 0, 1.0);
            let (o, b) = r.hold(6000, 0, 0.0);
            assert_eq!((b.phase, b.speed, o.pad.ly), (Phase::Running, MIN, 0));
            r.orders.clear();
            r.rumbles = 0;
            r
        }
        fn at(speed: f64) -> Self {
            let mut r = Self::started();
            while r.m.target < speed {
                r.hold(10, 0, 1.0);
            }
            let (_, b) = r.hold(9000, 0, 0.0);
            assert!((b.speed - speed).abs() < 0.15, "{} y {speed}", b.speed);
            r.orders.clear();
            r.rumbles = 0;
            r
        }
        fn stopped(&self) -> bool {
            self.orders.contains(&Order::Stop)
        }
    }

    #[test]
    fn stopped_belt_back_and_sides_pass_but_forward_waits() {
        let c = Config::default();
        let mut m = Motor::new();
        let o = m.step(0, Some(Pad { buttons: b::A | b::L3, lx: 100, ly: -20000, ..Pad::default() }), belt(Phase::Idle, 0.0, 0), None, &c);
        assert_eq!((o.pad.buttons, o.pad.lx, o.pad.ly), (b::A | b::L3, 100, -20000));
        let o = m.step(10, pad(0, 0.5), belt(Phase::Idle, 0.0, 10), None, &c);
        assert_eq!((o.pad.ly, o.orders.len()), (0, 0), "anda cuando anda la cinta");
        let o = m.step(20, pad(0, 0.5), None, None, &c);
        assert_eq!(o.pad.ly, axis(0.5), "sin cinta, es un mando normal");
    }

    #[test]
    fn holding_forward_starts_it_once_and_it_waits_at_the_minimum() {
        let mut r = Rig::new();
        r.hold(700, 0, 1.0);
        assert!(r.orders.is_empty(), "un toque no la arranca");
        r.hold(300, 0, 1.0);
        assert_eq!(r.orders, [Order::Start]);
        let (o, b) = r.hold(9000, 0, 0.0);
        assert_eq!((b.phase, b.speed, o.pad.ly, r.orders.len()), (Phase::Running, MIN, 0, 1));
        assert!(r.rumbles >= 3, "al pedirlo, en la cuenta atrás y al moverse: {}", r.rumbles);
    }

    #[test]
    fn without_the_key_it_only_warns() {
        let c = Config::default();
        let mut m = Motor::new();
        let mut buzz = 0;
        for t in (0..5000).step_by(10) {
            let o = m.step(t, pad(0, 1.0), belt(Phase::Fault, 0.0, t), None, &c);
            assert!(o.orders.is_empty());
            buzz += o.rumble;
        }
        assert_eq!(buzz, 2, "dos vibraciones, una vez");
    }

    #[test]
    fn pulling_back_cancels_the_countdown() {
        let mut r = Rig::new();
        r.hold(1000, 0, 1.0);
        r.hold(2000, 0, 0.0);
        let (o, _) = r.hold(300, 0, -1.0);
        assert!(r.stopped() && o.pad.ly == 0);
    }

    #[test]
    fn from_standing_he_walks_at_once() {
        let mut r = Rig::started();
        let (o, _) = r.hold(30, 0, 1.0);
        assert!(o.pad.ly > 0, "sin cuenta atrás ni espera");
    }

    #[test]
    fn pushing_forward_for_long_never_stops_it() {
        // Lo que pasaba: con órdenes seguidas la cinta no manda datos, y se daba por perdida.
        let mut r = Rig::started();
        let (_, b) = r.hold(40_000, 0, 1.0);
        assert!(!r.stopped());
        assert_eq!(b.speed, r.c.run, "y el stick no pasa de ir a tope");
        assert!(r.orders.len() < 25, "{}", r.orders.len());
    }

    #[test]
    fn the_stick_is_the_throttle_and_release_keeps_it() {
        let mut r = Rig::started();
        r.hold(5000, 0, 1.0);
        let asked = r.m.target;
        assert!((2.0..=5.0).contains(&asked), "poco a poco: {asked}");
        let (o, b) = r.hold(8000, 0, 0.0);
        assert!((b.speed - asked).abs() < 0.11 && o.pad.ly > 0, "al soltar, se queda: {} y {asked}", b.speed);
        let before = r.m.target;
        r.hold(3000, 0, 0.2);
        assert_eq!(r.m.target, before, "la palma apoyada no cuenta");
    }

    #[test]
    fn back_never_stands_him_the_central_button_does() {
        let mut r = Rig::at(5.0);
        r.hold(900, 0, -1.0);
        assert!(r.m.target > 3.0, "menos de un segundo: baja poco a poco ({})", r.m.target);
        let (o, b) = r.hold(12_000, 0, -1.0);
        assert_eq!((b.phase, b.speed, r.m.target), (Phase::Running, MIN, MIN), "un segundo: al mínimo de una vez");
        assert!(!r.m.standing && o.pad.ly > 0, "y sigue andando, aunque no se suelte");
        r.hold(100, 0, 0.0);
        let (o, b) = r.hold(3000, 0, -1.0);
        assert!(!r.m.standing && o.pad.ly > 0 && b.speed == MIN && !r.stopped(), "soltar y tirar al mínimo: tampoco se para");
        r.hold(100, b::GUIDE, 0.0);
        r.hold(5000, 0, 0.0);
        assert!(r.m.standing, "se para con el botón central");
        r.hold(100, 0, 0.0);
        let (o, _) = r.hold(100, 0, -1.0);
        assert_eq!(o.pad.ly, axis(-1.0), "soltar y tirar: hacia atrás");
        assert!(!r.stopped());
    }

    #[test]
    fn a_tap_stands_him_and_holding_stops_the_belt() {
        let mut r = Rig::at(5.0);
        let (o, _) = r.hold(100, b::GUIDE | b::A, 0.0);
        assert_eq!((o.pad.ly, o.pad.buttons & b::A), (axis(1.0), b::A), "frena con la cinta, y el botón no llega al juego");
        assert_eq!(r.orders, [Order::Set { speed: MIN, incline: 0.0 }]);
        r.hold(3000, 0, 0.0);
        assert!(r.m.standing && r.m.real > 2.0, "aún frenando");
        let (o, b) = r.hold(9000, 0, 0.0);
        assert!(b.phase == Phase::Running && b.speed == MIN && !r.m.paused && o.pad.ly == 0, "y quieto");
        r.hold(1000, b::GUIDE, 0.0);
        let (o, b) = r.hold(8000, 0, 0.4);
        assert!(r.m.paused && r.stopped() && b.phase == Phase::Idle);
        assert_eq!(o.pad.ly, axis(0.4), "parada, el mando tal cual");
        r.orders.clear();
        r.hold(100, b::GUIDE, 1.0);
        r.hold(3000, 0, 1.0);
        assert!(!r.m.paused && r.orders.is_empty(), "otro toque sale, y el stick empujado no arranca hasta soltarlo");
        r.hold(100, 0, 0.0);
        r.hold(1000, 0, 1.0);
        assert_eq!(r.orders, [Order::Start]);
    }

    #[test]
    fn combat_hands_the_pad_over_and_slows_the_belt() {
        let mut r = Rig::at(4.0);
        r.game = COMBAT;
        let (o, _) = r.hold(50, b::L3 | b::UP, 1.0);
        assert_eq!((o.pad.ly, o.pad.buttons), (axis(1.0), b::L3 | b::UP), "el mando, tal cual");
        let (_, b) = r.hold(15_000, 0, 1.0);
        assert!(b.speed == MIN && b.phase == Phase::Running && r.m.free);
        // Huye corriendo con el stick y dejan de seguirle: sigue con la cinta, desde el mínimo.
        r.game = Some(Game::default());
        r.hold(1000, 0, 1.0);
        assert!(r.m.free, "un momento de calma no basta");
        let (o, b) = r.hold(8000, 0, 1.0);
        assert!(!r.m.free && b.speed > 1.5 && o.pad.ly > 0);
    }

    #[test]
    fn running_into_combat_keeps_running_until_the_button() {
        let mut r = Rig::at(5.9);
        assert!(r.m.sprinting);
        r.game = COMBAT;
        let (_, b) = r.hold(10_000, 0, 0.0);
        assert!(r.m.fleeing && r.m.sprinting && (b.speed - 5.9).abs() < 0.11, "igual quiere huir");
        r.hold(100, b::GUIDE, 0.0);
        let (o, b) = r.hold(20_000, 0, -0.5);
        assert!(r.m.free && !r.m.sprinting && b.speed == MIN && o.pad.ly == axis(-0.5), "se planta a pelear");
    }

    #[test]
    fn hands_free_and_back() {
        let mut r = Rig::at(4.0);
        let (o, _) = r.hold(50, b::ASSIST, 0.0);
        assert!(r.m.hands && r.m.free && o.pad.buttons == 0);
        let (o, b) = r.hold(12_000, b::L3 | b::UP, 0.6);
        assert_eq!((o.pad.ly, o.pad.buttons, o.character, b.speed), (axis(0.6), b::L3 | b::UP, None, MIN), "un mando normal, y la cinta al mínimo");
        // Un combate en medio no lo quita.
        r.game = COMBAT;
        r.hold(3000, 0, 1.0);
        r.game = Some(Game::default());
        r.hold(5000, 0, 1.0);
        assert!(r.m.hands && r.m.free);
        // Volver: quieto al momento, y hasta soltar el stick no anda.
        let (o, _) = r.hold(50, b::ASSIST, 1.0);
        assert!(!r.m.free && r.m.standing && o.pad.ly == 0);
        r.hold(3000, 0, 1.0);
        assert!(r.m.standing);
        r.hold(50, 0, 0.0);
        assert!(r.hold(50, 0, 1.0).0.pad.ly > 0, "y empujando, anda con la cinta");
        // Desde el icono, lo mismo.
        r.m.ask_hands();
        r.hold(50, 0, 0.0);
        assert!(r.m.hands && r.m.free);
        r.m.ask_hands();
        r.hold(50, 0, 0.0);
        assert!(!r.m.hands);
        // El botón de parar también devuelve a la cinta.
        r.hold(50, b::ASSIST, 0.0);
        r.hold(50, 0, 0.0);
        r.hold(50, b::GUIDE, 0.0);
        assert!(!r.m.hands && !r.m.free && r.m.standing && !r.m.paused && !r.stopped());
    }

    #[test]
    fn the_camera_stands_him_when_nobody_walks() {
        let mut r = Rig::at(4.0);
        r.c.camera_wait = 0.0;
        r.m.seen = Some(true);
        r.hold(500, 0, 0.0);
        assert!(!r.m.standing);
        r.m.seen = Some(false);
        let (o, b) = r.hold(9000, 0, 0.0);
        assert!(r.m.standing && b.speed == MIN && !r.stopped() && o.pad.ly == 0, "quieto y al mínimo, sin pararla");
        r.hold(100, 0, 1.0);
        r.hold(1500, 0, 1.0);
        assert!(!r.m.standing, "aunque la cámara siga sin verle, el stick manda");
        let mut r = Rig::at(1.5);
        r.c.camera_wait = 0.0;
        r.hold(1200, 0, -1.0);
        r.hold(100, 0, 0.0);
        r.m.seen = Some(false);
        r.hold(3000, 0, 0.0);
        assert!(!r.m.standing, "despacio, la cámara no cuenta: los pasos cortos no los ve");
        r.hold(4000, 0, 1.0);
        r.hold(2000, 0, 0.0);
        assert!(!r.m.standing && r.m.real > 2.5, "y al acelerar sin que aún le vea, tampoco");
        r.m.seen = Some(true);
        r.hold(500, 0, 0.0);
        r.m.seen = Some(false);
        r.hold(500, 0, 0.0);
        assert!(r.m.standing, "visto andar y luego no: ahora sí");
        let mut r = Rig::at(4.0);
        r.c.camera_wait = 4.0;
        // Te pierde un momento, dos veces: nada. Cuatro segundos seguidos, aunque antes dudara: te has parado.
        for (seen, ms) in [(Some(true), 500), (Some(false), 3000), (Some(true), 100), (None, 500), (Some(false), 3000)] {
            r.m.seen = seen;
            r.hold(ms, 0, 0.0);
            assert!(!r.m.standing, "{seen:?}");
        }
        r.hold(1500, 0, 0.0);
        assert!(r.m.standing);
        let mut r = Rig::at(4.0);
        r.c.camera = false;
        r.m.seen = Some(false);
        r.hold(2000, 0, 0.0);
        assert!(!r.m.standing, "sin el ajuste, la cámara no cuenta");
    }

    #[test]
    fn a_progressive_stick_follows_the_belt_and_corrects_itself() {
        let mut c = Config::default().for_game(Some("ds"));
        c.trot_at = 3.0;
        assert!(c.analog && c.stick_walk == 0.3);
        c.sprint_at = 6.0;
        let s = |v: f64| (c.stick(v, false) * 100.0).round();
        assert_eq!((s(0.8), s(3.0), s(4.5), s(6.0), s(7.0)), (30.0, 41.0, 70.0, 100.0, 100.0), "andando, a su paso; trotando, sube");
        let mut r = Rig::at(1.9);
        r.c = c;
        // Va más despacio de lo que toca (una cuesta): se inclina más.
        r.game = Some(Game { speed: 4.0, ..Game::default() });
        let (before, _) = r.hold(10, 0, 0.0);
        let (after, _) = r.hold(5000, 0, 0.0);
        assert!(after.pad.ly > before.pad.ly, "{} {}", before.pad.ly, after.pad.ly);
    }

    #[test]
    fn a_toggled_sprint_that_the_game_dropped_is_asked_again() {
        let mut r = Rig::at(5.0);
        r.c = Config { sprint_at: 4.5, trot_at: 2.5, ..Config::default() }.for_game(Some("ds"));
        let presses = |r: &mut Rig, ms: i64, v: f64| {
            r.game = Some(Game { speed: v, ..Game::default() });
            let (mut n, mut was) = (0, false);
            for _ in 0..ms / 10 {
                let on = r.hold(10, 0, 0.0).0.pad.buttons & b::L3 != 0;
                n += (on && !was) as u32;
                was = on;
            }
            n
        };
        assert!(r.m.sprinting);
        assert_eq!(presses(&mut r, 3000, 20.0), 0, "esprintando, nada");
        assert_eq!(presses(&mut r, 6000, 12.0), 1, "el juego lo ha quitado: otra");
        assert_eq!(presses(&mut r, 4000, 20.0), 0, "y vuelve");
    }

    #[test]
    fn hands_free_also_from_the_pause() {
        let mut r = Rig::at(3.0);
        r.hold(1000, b::GUIDE, 0.0);
        r.hold(8000, 0, 0.0);
        assert!(r.m.paused && r.stopped());
        r.orders.clear();
        let (o, _) = r.hold(10, b::ASSIST, 0.0);
        assert!(!r.m.paused && r.m.hands && o.beep == Some(Beep::HandsOn));
        let (o, _) = r.hold(3000, 0, 1.0);
        assert!(r.orders.is_empty() && o.pad.ly == axis(1.0), "el mando tal cual, y la cinta sigue parada");
        r.hold(100, 0, 0.0);
        r.hold(10, b::ASSIST, 0.0);
        assert!(!r.m.hands);
        r.hold(100, 0, 0.0);
        r.hold(1000, 0, 1.0);
        assert_eq!(r.orders, [Order::Start], "otra vez: modo cinta, y adelante la arranca");
    }

    #[test]
    fn hands_free_with_the_belt_stopped_does_not_start_it() {
        let mut r = Rig::new();
        r.hold(50, b::ASSIST, 0.0);
        let (o, _) = r.hold(3000, 0, 1.0);
        assert!(r.orders.is_empty() && o.pad.ly == axis(1.0));
    }

    #[test]
    fn out_of_stamina_the_belt_goes_down_to_a_trot() {
        let mut r = Rig::at(5.9);
        let left = |s: f64| Some(Game { stamina: Some(s), speed: 20.0, ..Game::default() });
        r.game = left(0.1);
        r.hold(3000, 0, 0.0);
        assert!(r.m.sprinting && !r.m.tired, "mientras quede, sigue");
        r.game = left(0.0);
        let (o, _) = r.hold(10, 0, 0.0);
        assert_eq!(o.beep, Some(Beep::Tired));
        assert!(!r.m.sprinting && o.pad.buttons & b::L3 == 0, "se suelta ya, para que se recupere");
        let (o, b) = r.hold(8000, 0, 0.0);
        assert!((b.speed - 4.1).abs() < 0.11 && o.pad.ly == axis(1.0) && !r.stopped(), "trotando: {}", b.speed);
        // Antes de recuperarse, ni el stick ni L3 la suben; bajar, sí.
        r.hold(2000, 0, 1.0);
        r.hold(50, b::L3, 0.0);
        r.hold(3000, 0, 0.0);
        assert!((r.m.target - 4.1).abs() < 0.11, "{}", r.m.target);
        r.hold(120, 0, -1.0);
        r.hold(3000, 0, 0.0);
        assert!(r.m.target < 3.8);
        // A medias, todavía no.
        for s in 1..8 {
            r.game = left(s as f64 / 10.0);
            r.hold(500, 0, 0.0);
            assert!(r.m.tired);
        }
        // Lleno, aunque el máximo haya bajado: no sube sola; con L3, sí.
        r.game = left(0.8);
        let (_, b) = r.hold(8000, 0, 0.0);
        assert!(!r.m.tired && b.speed < 3.8, "nunca sola");
        // Con el stick sube, pero trotando; el sprint hay que pedirlo.
        let (o, b) = r.hold(9000, 0, 1.0);
        assert!(b.speed == r.c.run && !r.m.sprinting && o.pad.buttons & b::L3 == 0);
        r.hold(50, b::L3, 0.0);
        let (_, b) = r.hold(3000, 0, 0.0);
        assert!(b.speed == r.c.run && r.m.sprinting);
        // Otro agotamiento, y bajar a andar: después vuelve a esprintar por velocidad.
        r.game = left(0.0);
        r.hold(3000, 0, 0.0);
        r.game = left(1.0);
        r.hold(9000, 0, -1.0);
        assert!(!r.m.locked);
    }

    #[test]
    fn pressing_the_stick_by_accident_does_not_brake() {
        // Le pasó al usuario: a 8 y empujando, el stick se hundió y la cinta bajó de golpe a 1,3.
        let mut r = Rig::at(1.3);
        r.hold(50, b::L3, 0.0);
        r.hold(9000, 0, 0.0);
        r.hold(200, 0, 1.0);
        r.hold(100, b::L3, 0.6);
        let (_, b) = r.hold(4000, 0, 0.0);
        assert_eq!(b.speed, r.c.run);
        // Sin empujar, vuelve a la de antes; si se ha subido con el stick, solo a trotar.
        r.hold(50, b::L3, 0.0);
        assert!((r.m.target - 1.3).abs() < 0.11);
        let mut r = Rig::at(5.5);
        r.hold(50, b::L3, 0.0);
        assert!((r.m.target - 4.1).abs() < 0.01, "{}", r.m.target);
    }

    #[test]
    fn dialog_stops_him_even_running() {
        let mut r = Rig::at(5.9);
        r.game = DIALOG;
        let (_, b) = r.hold(20_000, 0, 0.0);
        assert!(r.m.free && b.speed == MIN && !r.stopped());
    }

    #[test]
    fn combat_with_the_belt_stopped_is_a_normal_pad() {
        let mut r = Rig::new();
        r.game = COMBAT;
        let (o, _) = r.hold(3000, 0, 1.0);
        assert!(r.orders.is_empty() && o.pad.ly == axis(1.0));
        r.game = None;
        r.hold(4000, 0, 1.0);
        assert!(r.orders.is_empty(), "al acabar, el stick que ya venía empujado no la arranca");
    }

    #[test]
    fn he_walks_then_trots_without_flickering() {
        let c = Config::default();
        assert_eq!((c.stick(0.8, false), c.stick(2.4, false), c.stick(2.5, false)), (0.55, 0.55, 1.0));
        assert_eq!((c.stick(2.3, true), c.stick(2.1, true)), (1.0, 0.55));
    }

    #[test]
    fn his_speed_is_scaled_from_the_belts() {
        let c = Config::default();
        assert_eq!((c.character(0.8), c.character(2.5), c.character(4.5), c.character(6.0), c.character(8.0)), (2.0, 6.6, 12.0, 22.0, 22.0));
        let mut last = 2.0;
        for i in 8..80 {
            let v = c.character(i as f64 / 10.0);
            assert!(v >= last && v - last < 0.8, "sin saltos");
            last = v;
        }
        let mut r = Rig::started();
        assert_eq!(r.hold(10, 0, 0.0).0.character, None, "quieto, sin tope: los pasos al lado son del juego");
        r.hold(120, 0, 1.0);
        let (o, b) = r.hold(6000, 0, 0.0);
        assert_eq!(o.character, Some(c.character(b.speed)));
        r.game = COMBAT;
        assert_eq!(r.hold(50, 0, 1.0).0.character, None, "en combate, sin tope");
    }

    #[test]
    fn the_belt_tilts_with_the_hills() {
        let mut r = Rig::at(4.0);
        r.c.tilt.part = 0.5;
        let before = r.hold(10, 0, 0.0).1.speed;
        let hill = |slope: f64| Some(Game { slope: slope * 2.0, speed: 6.0, ..Game::default() });
        r.game = hill(4.2);
        let (_, b) = r.hold(20_000, 0, 0.0);
        assert_eq!((b.incline, b.speed), (4.0, before), "y sin tocar la velocidad");
        // Con los botones de la cinta: vuelve la del juego.
        r.s.order(Order::Set { speed: before, incline: 9.0 }, r.t);
        let (_, b) = r.hold(50_000, 0, 0.0);
        assert_eq!((b.incline, b.speed), (4.0, before));
        r.game = hill(30.0);
        let (_, b) = r.hold(40_000, 0, 0.0);
        assert_eq!(b.incline, r.c.max_incline);
        r.game = hill(4.0).map(|g| Game { combat: true, ..g });
        let (_, b) = r.hold(40_000, 0, 0.0);
        assert_eq!((b.incline, b.speed), (4.0, MIN), "en combate, al mínimo pero con la cuesta");
        r.game = hill(0.8);
        let (_, b) = r.hold(40_000, 0, 0.0);
        assert_eq!(b.incline, 0.0, "casi llano, llano");
        assert!(!r.stopped());
    }

    #[test]
    fn the_incline_motor_rests() {
        let mut r = Rig::at(4.0);
        r.c.tilt.part = 1.0;
        let tilts = |r: &Rig| {
            let mut last = 0.0;
            r.orders.iter().filter(|o| matches!(o, Order::Set { incline, .. } if std::mem::replace(&mut last, *incline) != *incline)).count()
        };
        let hill = |slope: f64, speed: f64| Some(Game { slope, speed, ..Game::default() });
        // Un montículo de dos segundos.
        r.game = hill(6.0, 6.0);
        r.hold(2000, 0, 0.0);
        r.game = hill(0.0, 6.0);
        r.hold(10_000, 0, 0.0);
        assert_eq!(tilts(&r), 0);
        // Dos minutos de cuestas que cambian cada siete segundos.
        for i in 0..17 {
            r.game = hill(if i % 2 == 0 { 6.0 } else { 0.0 }, 6.0);
            r.hold(7000, 0, 0.0);
        }
        assert!((1..=6).contains(&tilts(&r)), "{}", tilts(&r));
        // Un punto de diferencia, o quieto: nada.
        r.game = hill(4.0, 6.0);
        r.hold(40_000, 0, 0.0);
        let n = r.orders.len();
        r.game = hill(5.0, 6.0);
        r.hold(40_000, 0, 0.0);
        r.game = hill(0.0, 0.0);
        r.hold(40_000, 0, 0.0);
        assert_eq!(r.orders.len(), n);
        // Más viva, si se pide: un punto, sin esperar a que se mantenga y cada 5 segundos.
        r.c.tilt = crate::config::Tilt { part: 1.0, step: 1.0, hold: 0.0, every: 5.0, ..Default::default() };
        r.game = hill(5.0, 6.0);
        assert_eq!(r.hold(6000, 0, 0.0).1.incline, 5.0);
        r.game = hill(8.0, 6.0);
        assert_eq!(r.hold(9000, 0, 0.0).1.incline, 8.0);
    }

    #[test]
    fn many_quick_taps_never_stop_it() {
        // Lo que le pasaba al usuario: cada toque mandaba su orden, la cinta callaba y se paraba.
        let mut r = Rig::started();
        for (n, way) in [(12, 1.0), (12, -1.0), (30, 1.0), (30, -1.0), (8, 1.0)] {
            for _ in 0..n {
                r.hold(80, 0, way);
                r.hold(90, 0, 0.0);
            }
        }
        for _ in 0..20 {
            r.hold(80, b::L3, 0.0);
            r.hold(90, 0, 0.0);
        }
        for _ in 0..20 {
            r.hold(80, 0, 1.0);
            r.hold(90, b::GUIDE, 0.0);
        }
        let (_, b) = r.hold(10_000, 0, 0.0);
        assert!(!r.stopped() && b.phase == Phase::Running);
        assert!((b.speed - r.m.target).abs() < 0.11, "y acaba donde se pidió: {} y {}", b.speed, r.m.target);
    }

    #[test]
    fn each_tap_is_a_step() {
        let mut r = Rig::started();
        for _ in 0..3 {
            r.hold(120, 0, 1.0);
            r.hold(400, 0, 0.0);
        }
        assert!((r.m.target - (MIN + 1.5)).abs() < 1e-9, "{}", r.m.target);
        let (_, b) = r.hold(6000, 0, 0.0);
        assert_eq!(b.speed, 2.3);
        r.hold(120, 0, -1.0);
        let (_, b) = r.hold(6000, 0, 0.0);
        assert_eq!(b.speed, 1.8);
        assert!(!r.stopped());
    }

    #[test]
    fn sprint_comes_alone_and_follows_the_belt() {
        let mut r = Rig::started();
        let mut first = None;
        for _ in 0..3000 {
            let (o, b) = r.hold(10, 0, 1.0);
            if o.pad.buttons & b::L3 != 0 {
                first = first.or(Some(b.speed));
            }
        }
        assert!(first.is_some_and(|v| v >= r.c.sprint_at), "{first:?}");
        assert_eq!(r.rumbles, 1);
        r.hold(6000, 0, -1.0);
        assert!(!r.m.sprinting);
    }

    #[test]
    fn l3_jumps_to_run_and_back() {
        let mut r = Rig::at(3.0);
        let cruise = r.m.target;
        let (o, _) = r.hold(10, b::L3, 0.0);
        assert_eq!((r.orders.as_slice(), o.pad.buttons), ([Order::Set { speed: 6.0, incline: 0.0 }].as_slice(), 0), "el L3 real no llega al juego");
        let (o, b) = r.hold(12_000, 0, 0.0);
        assert!(b.speed == 6.0 && r.m.sprinting && o.pad.buttons & b::L3 != 0);
        let (o, _) = r.hold(10, b::L3, 0.0);
        assert_eq!(r.m.target, cruise);
        assert!(o.pad.buttons & b::L3 != 0, "la cinta aún va rápida");
        let (o, _) = r.hold(5000, 0, 0.0);
        assert!(!r.m.sprinting && o.pad.buttons & b::L3 == 0, "el sprint se suelta al frenar");
    }

    #[test]
    fn toggle_sprint_is_one_press_each_way() {
        let mut r = Rig::at(3.0);
        r.c.buttons.sprint_style = "toggle".into();
        r.hold(10, b::L3, 0.0);
        let (mut presses, mut was) = (0, false);
        for _ in 0..1200 {
            let on = r.hold(10, 0, 0.0).0.pad.buttons & b::L3 != 0;
            presses += (on && !was) as u32;
            was = on;
        }
        assert_eq!((presses, was), (1, false), "una pulsación, y soltado");
    }

    #[test]
    fn tap_holds_to_trot_and_taps_to_sprint() {
        let presses = |r: &mut Rig| {
            let (mut n, mut held, mut was) = (0, 0, false);
            for _ in 0..100 {
                let on = r.hold(10, 0, 0.0).0.pad.buttons & b::L3 != 0;
                (n, held, was) = (n + (on && !was) as u32, held + on as u32, on);
            }
            (n, held)
        };
        let mut r = Rig::at(1.5);
        r.c.buttons.sprint_style = "tap".into();
        assert_eq!(presses(&mut r), (0, 0), "andando, nada");
        let mut r = Rig::at(3.0);
        r.c.buttons.sprint_style = "tap".into();
        assert_eq!(presses(&mut r), (1, 100), "trotando, mantenido");
        let mut r = Rig::at(5.0);
        r.c.buttons.sprint_style = "tap".into();
        let (n, held) = presses(&mut r);
        assert!(n >= 4 && held < 70, "esprintando, seguido: {n} {held}");
    }

    #[test]
    fn no_data_while_moving_stops_it() {
        let c = Config::default();
        let mut m = Motor::new();
        m.step(0, pad(0, 0.0), belt(Phase::Running, 4.0, 0), None, &c);
        let o = m.step(3000, pad(0, 0.0), belt(Phase::Running, 4.0, 0), None, &c);
        assert!(o.orders.is_empty(), "callar un rato es normal tras una orden");
        let o = m.step(4100, pad(0, 0.0), belt(Phase::Running, 4.0, 0), None, &c);
        assert_eq!((o.orders.as_slice(), o.pad.ly), ([Order::Stop].as_slice(), 0));
        let o = m.step(4200, pad(0, 0.0), belt(Phase::Running, 4.0, 0), None, &c);
        assert!(o.orders.is_empty(), "una vez basta");
    }

    #[test]
    fn the_belts_own_buttons_change_the_speed() {
        let mut r = Rig::started();
        r.hold(8000, 0, 0.0);
        // Alguien la pone a 3,2 con los botones de la cinta y se queda ahí.
        r.s.order(Order::Set { speed: 3.2, incline: 0.0 }, r.t);
        let (o, _) = r.hold(12_000, 0, 0.0);
        assert!(r.orders.is_empty(), "no se le lleva la contraria");
        assert!(r.m.target == 3.2 && o.pad.ly > 0);
        // Y aunque se acabe de acelerar con el stick: lo de la cinta no se pierde.
        r.hold(120, 0, 1.0);
        r.hold(3000, 0, 0.0);
        r.s.order(Order::Set { speed: 5.2, incline: 0.0 }, r.t);
        let n = r.orders.len();
        r.hold(8000, 0, 0.0);
        assert_eq!((r.m.target, r.orders.len()), (5.2, n));
    }

    #[test]
    fn limits_are_bodylinks() {
        let c = Config { max_speed: 6.0, run: 9.0, ..Config::default() }.fixed();
        assert_eq!(c.run, 6.0);
        let mut m = Motor::new();
        m.step(0, pad(0, 0.0), belt(Phase::Running, 7.0, 0), None, &c);
        let o = m.step(800, pad(0, 0.0), belt(Phase::Running, 7.0, 800), None, &c);
        assert!(matches!(o.orders[..], []) || matches!(o.orders[0], Order::Set { speed, .. } if speed <= 6.0));
    }
}

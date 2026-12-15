//! Lo andado en la sesión de juego, para el panel: totales y la velocidad y la inclinación a lo largo del tiempo.
//!
//! El tiempo es el de la cinta en marcha: con ella parada no corre, y las gráficas no tienen huecos. La cinta pone sus
//! totales a cero cada vez que se para; aquí se van sumando.

use serde::Serialize;

use crate::{Belt, Phase};

/// Un punto por segundo.
const EVERY: i64 = 1000;
/// Al abrir un juego empieza otra sesión, si hace más que esto que no se anda: un cierre y vuelta a abrir no la corta.
const NEW: i64 = 10 * 60_000;
/// Seis horas. Más allá, se junta de dos en dos.
const MAX: usize = 6 * 3600;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Point {
    /// Segundos de cinta en marcha.
    pub t: f64,
    pub speed: f64,
    pub incline: f64,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub seconds: f64,
    pub meters: f64,
    /// Metros subidos: la cuesta de la cinta, no la del juego.
    pub climbed: f64,
    pub top: f64,
    #[serde(skip)]
    points: Vec<Point>,
    /// Los metros de la cinta en el último dato.
    #[serde(skip)]
    seen: f64,
    #[serde(skip)]
    last: i64,
    #[serde(skip)]
    moved: Option<i64>,
    #[serde(skip)]
    game: Option<&'static str>,
    /// El último juego al que se ha jugado: otro distinto es otra sesión.
    #[serde(skip)]
    before: Option<&'static str>,
    /// Lo del segundo que se está juntando: tiempo, velocidad e inclinación por segundo.
    #[serde(skip)]
    sum: (f64, f64, f64),
}

impl Session {
    /// Una vuelta. `speed`: a la que va la cinta de verdad. `game`: el juego abierto.
    pub fn step(&mut self, now: i64, belt: Option<Belt>, speed: f64, game: Option<&'static str>) {
        let dt = (now - self.last).clamp(0, 1000) as f64 / 1000.0;
        self.last = now;
        let other = game.is_some() && self.before.is_some() && game != self.before;
        if other || (game.is_some() && self.game.is_none() && self.moved.is_none_or(|t| now - t > NEW)) {
            *self = Self { last: now, seen: self.seen, ..Self::default() };
        }
        self.game = game;
        self.before = game.or(self.before);
        let Some(b) = belt else { return };
        // Los metros los cuenta la cinta: los mismos que guarda K-Fitness. Si han bajado, ha empezado de cero.
        if b.meters > self.seen {
            self.meters += b.meters - self.seen;
        }
        self.seen = b.meters;
        if b.phase != Phase::Running {
            return;
        }
        self.moved = Some(now);
        self.seconds += dt;
        self.top = self.top.max(speed);
        self.climbed += speed / 3.6 * dt * b.incline / 100.0;
        self.sum = (self.sum.0 + dt, self.sum.1 + speed * dt, self.sum.2 + b.incline * dt);
        if self.sum.0 >= EVERY as f64 / 1000.0 {
            self.points.push(Point { t: self.seconds, speed: self.sum.1 / self.sum.0, incline: self.sum.2 / self.sum.0 });
            self.sum = (0.0, 0.0, 0.0);
            if self.points.len() > MAX {
                self.points = squeeze(&self.points, MAX / 2);
            }
        }
    }

    /// Al abrir BodyLink con la cinta ya en marcha, lo de antes no es de esta sesión.
    pub fn start_from(&mut self, meters: f64) {
        self.seen = meters;
    }

    /// Como mucho `n` puntos, juntando los vecinos.
    pub fn curve(&self, n: usize) -> Vec<Point> {
        squeeze(&self.points, n)
    }

    pub fn reset(&mut self) {
        *self = Self { last: self.last, seen: self.seen, game: self.game, before: self.before, ..Self::default() };
    }
}

fn squeeze(p: &[Point], n: usize) -> Vec<Point> {
    if p.len() <= n {
        return p.to_vec();
    }
    p.chunks(p.len().div_ceil(n)).map(|c| {
        let k = c.len() as f64;
        Point { t: c[c.len() - 1].t, speed: c.iter().map(|x| x.speed).sum::<f64>() / k, incline: c.iter().map(|x| x.incline).sum::<f64>() / k }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walk(s: &mut Session, from: i64, secs: i64, m0: f64, speed: f64, incline: f64) -> i64 {
        for i in 0..secs * 10 {
            let b = Belt { phase: Phase::Running, speed, incline, meters: m0 + (speed / 3.6 * i as f64 / 10.0).floor(), ..Belt::default() };
            s.step(from + i * 100, Some(b), speed, Some("kcd2"));
        }
        from + secs * 1000
    }

    #[test]
    fn adds_up_across_stops() {
        let mut s = Session::default();
        let t = walk(&mut s, 0, 100, 0.0, 3.6, 5.0);
        // Parada: la cinta vuelve a cero y el tiempo no corre.
        for i in 0..300 {
            s.step(t + i * 100, Some(Belt::default()), 0.0, Some("kcd2"));
        }
        walk(&mut s, t + 30_000, 100, 0.0, 7.2, 0.0);
        assert!((s.seconds - 200.0).abs() < 1.0, "{}", s.seconds);
        assert!((s.meters - 298.0).abs() < 2.0, "{}", s.meters);
        assert!((s.climbed - 5.0).abs() < 0.1 && s.top == 7.2);
        let c = s.curve(1000);
        assert!((180..=200).contains(&c.len()) && c.windows(2).all(|w| w[1].t > w[0].t && w[1].t - w[0].t < 2.2), "sin huecos");
        assert_eq!((c[10].speed.round(), c[10].incline.round(), c[170].speed.round()), (4.0, 5.0, 7.0));
        assert!(s.curve(50).len() <= 50);
    }

    #[test]
    fn a_game_opens_a_new_one_unless_just_played() {
        let mut s = Session::default();
        let t = walk(&mut s, 0, 60, 0.0, 3.6, 0.0);
        s.step(t, None, 0.0, None);
        s.step(t + 60_000, None, 0.0, Some("kcd2"));
        assert!(s.seconds > 50.0, "se ha cerrado y vuelto a abrir");
        s.step(t + 61_000, None, 0.0, None);
        s.step(t + 60 * 60_000, None, 0.0, Some("kcd2"));
        assert_eq!((s.seconds, s.meters), (0.0, 0.0));
        // Otro juego, aunque sea enseguida.
        let t = walk(&mut s, t + 61 * 60_000, 60, 0.0, 3.6, 0.0);
        s.step(t, None, 0.0, None);
        s.step(t + 1000, None, 0.0, Some("rdr2"));
        assert_eq!(s.seconds, 0.0);
    }

    #[test]
    fn what_was_already_walked_is_not_counted() {
        let mut s = Session::default();
        s.start_from(500.0);
        walk(&mut s, 0, 10, 500.0, 3.6, 0.0);
        assert!(s.meters < 11.0);
        s.reset();
        assert_eq!(s.meters, 0.0);
    }
}

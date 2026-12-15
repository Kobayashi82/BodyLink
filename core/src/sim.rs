//! Una cinta de mentira para probar desde la silla: arranca con cuenta atrás, tarda en cambiar de velocidad como la de
//! verdad y manda lo que marca dos veces por segundo.

use crate::{Belt, Order, Phase};

/// La cuenta atrás de la MERACH antes de moverse.
const COUNTDOWN: i64 = 3000;
/// Tras recibir una orden, la cinta no manda datos en este rato (medido en la de verdad).
const MUTE: i64 = 1500;
/// A la que sale al arrancar.
const FIRST: f64 = 0.8;

#[derive(Debug, Clone)]
pub struct Sim {
    phase: Phase,
    speed: f64,
    target: f64,
    incline: f64,
    target_incline: f64,
    meters: f64,
    ms: i64,
    since: i64,
    last: i64,
    mute_until: i64,
    sent: Belt,
    /// km/h por segundo.
    pub rate: f64,
}

impl Sim {
    pub fn new(rate: f64, now: i64) -> Self {
        Self { phase: Phase::Idle, speed: 0.0, target: 0.0, incline: 0.0, target_incline: 0.0, meters: 0.0, ms: 0, since: now, last: now, mute_until: 0, sent: Belt { at: now, ..Belt::default() }, rate }
    }

    /// Como el botón de arranque de la cinta, o la orden de arrancar.
    pub fn start(&mut self, now: i64) {
        if self.phase == Phase::Idle || self.phase == Phase::Paused {
            (self.phase, self.since) = (Phase::Countdown, now);
        }
    }

    /// Como el botón de pausa de la cinta.
    pub fn pause(&mut self, now: i64) {
        if self.phase == Phase::Running {
            (self.phase, self.since, self.target) = (Phase::Stopping, now, 0.0);
        }
    }

    /// Los botones + y − de la propia cinta: medio km/h cada vez, solo en marcha.
    pub fn nudge(&mut self, delta: f64) {
        if self.phase == Phase::Running {
            self.target = (self.target + delta).clamp(0.8, 12.0);
        }
    }

    pub fn order(&mut self, o: Order, now: i64) {
        self.mute_until = now + MUTE;
        match o {
            Order::Start => self.start(now),
            Order::Set { speed, incline } if self.phase == Phase::Running => {
                self.target = speed.clamp(0.8, 12.0);
                self.target_incline = incline.clamp(0.0, 15.0);
            }
            Order::Set { .. } => {}
            Order::Stop => {
                if matches!(self.phase, Phase::Running | Phase::Countdown) {
                    self.phase = Phase::Stopping;
                    self.target = 0.0;
                }
            }
        }
    }

    pub fn tick(&mut self, now: i64) -> Belt {
        let dt = (now - self.last).max(0) as f64 / 1000.0;
        self.last = now;
        let toward = |v: f64, to: f64, per_s: f64| if v < to { (v + per_s * dt).min(to) } else { (v - per_s * dt).max(to) };
        match self.phase {
            Phase::Countdown if now - self.since >= COUNTDOWN => {
                (self.phase, self.speed, self.target) = (Phase::Running, FIRST, FIRST);
            }
            Phase::Running => {
                self.speed = toward(self.speed, self.target, self.rate);
                self.incline = toward(self.incline, self.target_incline, 0.5);
            }
            Phase::Stopping => {
                self.speed = toward(self.speed, 0.0, self.rate * 2.0);
                if self.speed <= 0.0 {
                    (self.phase, self.meters, self.ms, self.incline, self.target_incline) = (Phase::Idle, 0.0, 0, 0.0, 0.0);
                }
            }
            _ => {}
        }
        if self.phase == Phase::Running || self.phase == Phase::Stopping {
            self.meters += self.speed / 3.6 * dt;
            self.ms += (dt * 1000.0) as i64;
        }
        // Como la de verdad, de 0,1 en 0,1.
        if now < self.mute_until {
            return self.sent;
        }
        self.sent = Belt { phase: self.phase, speed: (self.speed * 10.0).round() / 10.0, incline: self.incline.round(), meters: self.meters.floor(), seconds: self.ms / 1000, at: now };
        self.sent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_after_the_countdown_and_takes_time() {
        let mut s = Sim::new(0.5, 0);
        assert_eq!(s.tick(1000).phase, Phase::Idle);
        s.order(Order::Set { speed: 5.0, incline: 0.0 }, 0);
        s.start(1000);
        assert_eq!(s.tick(2000).phase, Phase::Countdown);
        let b = s.tick(4000);
        assert_eq!((b.phase, b.speed), (Phase::Running, 0.8));
        s.order(Order::Set { speed: 5.0, incline: 0.0 }, 0);
        assert_eq!(s.tick(6000).speed, 1.8, "medio km/h por segundo");
        assert_eq!(s.tick(20000).speed, 5.0);
        s.order(Order::Stop, 0);
        assert_eq!(s.tick(22000).phase, Phase::Stopping);
        let b = s.tick(30000);
        assert_eq!((b.phase, b.meters), (Phase::Idle, 0.0));
    }
}

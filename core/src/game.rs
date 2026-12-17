//! Lo que cuenta el juego: dónde está el personaje y qué está haciendo. Lo escribe el mod en el registro del juego, una
//! línea cada cuarto de segundo mientras se mueve:
//!   [BodyLink] pos <x> <y> <z> c=<combate> d=<diálogo> m=<a caballo> h=<rumbo> s=<aguante> t=<segundos>
//! El rumbo es hacia dónde mira, en grados: 0 hacia +x y 90 hacia +y.

use std::collections::VecDeque;

use serde::Serialize;

/// La velocidad se mira en este rato (segundos).
const WINDOW: f64 = 0.9;
/// La cuesta se mira en los últimos metros de camino, para que un bache no la cambie: estos, si no se pide otra cosa.
const SLOPE: f64 = 10.0;
/// Quieto cuenta hacia dónde mira, pero solo si lleva este rato (segundos) mirando ahí, grado arriba o abajo: echar un
/// vistazo no mueve la cinta.
const GAZE: f64 = 1.5;
const SAME: f64 = 30.0;
/// Andando, la dirección sale de este último trecho (metros).
const STRIDE: f64 = 0.8;

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
pub struct Game {
    pub combat: bool,
    pub dialog: bool,
    pub mounted: bool,
    /// km/h en horizontal.
    pub speed: f64,
    /// Metros.
    pub height: f64,
    /// Lo que sube el terreno hacia donde va (o hacia donde mira, quieto), en %; bajando, negativo.
    pub slope: f64,
    /// Aguante que queda, de 0 a 1, si el juego lo dice.
    pub stamina: Option<f64>,
    /// Milisegundos (del reloj de quien llama) de la última línea.
    pub at: i64,
}

#[derive(Debug, Default)]
pub struct Reader {
    /// En cuántos metros mirar la cuesta, si no son los de siempre.
    pub meters: Option<f64>,
    last: VecDeque<(f64, f64, f64)>,
    /// Metros andados, posición y altura, para la cuesta.
    road: VecDeque<(f64, [f64; 3])>,
    /// Hacia dónde va, o mira: vector de longitud 1.
    way_to: Option<(f64, f64)>,
    /// El aguante más alto que se ha visto: el máximo no lo dice el juego.
    stamina_max: f64,
    /// El rumbo que mantiene la mirada, y desde cuándo.
    gaze: Option<(f64, f64)>,
    way: f64,
    from: Option<(f64, f64)>,
}

impl Reader {
    /// Cuánto sube el terreno por metro hacia +x y hacia +y: el plano que mejor pasa por el último trecho de camino. Con un
    /// camino recto, lo que pasa a los lados no se sabe, y cuenta como llano.
    fn ground(&self) -> (f64, f64) {
        let n = self.road.len() as f64;
        let mean = |k: usize| self.road.iter().map(|r| r.1[k]).sum::<f64>() / n;
        let m = [mean(0), mean(1), mean(2)];
        let sum = |a: usize, b: usize| self.road.iter().map(|r| (r.1[a] - m[a]) * (r.1[b] - m[b])).sum::<f64>();
        let (mut xx, xy, mut yy, xz, yz) = (sum(0, 0), sum(0, 1), sum(1, 1), sum(0, 2), sum(1, 2));
        // Un poco de más en la diagonal: con un camino recto, si no, no hay solución única.
        let extra = 0.01 * (xx + yy) + 1e-6;
        (xx, yy) = (xx + extra, yy + extra);
        let det = xx * yy - xy * xy;
        ((xz * yy - yz * xy) / det, (yz * xx - xz * xy) / det)
    }

    /// Una línea del registro. `None` si no es del mod.
    pub fn line(&mut self, text: &str, now: i64) -> Option<Game> {
        let rest = text.split_once("[BodyLink] pos ")?.1;
        let mut it = rest.split_whitespace();
        let mut num = || it.next()?.parse::<f64>().ok();
        let (x, y, z) = (num()?, num()?, num()?);
        let mut look = None;
        let (mut g, mut t) = (Game { height: z, at: now, ..Game::default() }, now as f64 / 1000.0);
        for w in it {
            match w.split_once('=') {
                Some(("c", v)) => g.combat = v == "1",
                Some(("d", v)) => g.dialog = v == "1",
                Some(("m", v)) => g.mounted = v == "1",
                Some(("h", v)) => look = v.parse::<f64>().ok(),
                Some(("s", v)) => {
                    if let Ok(v) = v.parse::<f64>() {
                        self.stamina_max = self.stamina_max.max(v);
                        g.stamina = Some(if self.stamina_max > 0.0 { v / self.stamina_max } else { 0.0 });
                    }
                }
                Some(("t", v)) => t = v.parse().unwrap_or(t),
                _ => {}
            }
        }
        // Otra partida, un viaje rápido o un parón: se empieza de nuevo.
        if self.last.back().is_some_and(|l| t <= l.0 || t - l.0 > 1.5 || (x - l.1).hypot(y - l.2) > 15.0) {
            self.last.clear();
        }
        if self.from.is_some_and(|f| (x - f.0).hypot(y - f.1) > 15.0) {
            (self.road, self.from, self.way_to) = (VecDeque::new(), None, None);
        }
        let moved = self.from.map_or(0.0, |f| (x - f.0).hypot(y - f.1));
        self.way += moved;
        self.from = Some((x, y));
        if self.road.back().is_none_or(|r| self.way - r.0 > 0.2) {
            self.road.push_back((self.way, [x, y, z]));
        }
        let slope = self.meters.unwrap_or(SLOPE);
        while self.road.len() > 2 && self.way - self.road[1].0 >= slope {
            self.road.pop_front();
        }
        if let Some(h) = look
            && self.gaze.is_none_or(|(g, _)| ((h - g + 540.0).rem_euclid(360.0) - 180.0).abs() > SAME)
        {
            self.gaze = Some((h, t));
        }
        if moved > 0.02 {
            if let Some((_, p)) = self.road.iter().rev().find(|r| self.way - r.0 >= STRIDE) {
                let (dx, dy) = (x - p[0], y - p[1]);
                let d = dx.hypot(dy);
                if d > STRIDE / 2.0 {
                    self.way_to = Some((dx / d, dy / d));
                }
            }
        } else if let (Some(h), Some((_, since))) = (look, self.gaze)
            && t - since >= GAZE
        {
            self.way_to = Some((h.to_radians().cos(), h.to_radians().sin()));
        }
        // Con menos de media distancia aún no se sabe.
        if self.way - self.road[0].0 >= slope / 2.0 && let Some((hx, hy)) = self.way_to {
            let (gx, gy) = self.ground();
            g.slope = (gx * hx + gy * hy) * 100.0;
        }
        self.last.push_back((t, x, y));
        while self.last.len() > 2 && t - self.last[1].0 >= WINDOW {
            self.last.pop_front();
        }
        let first = self.last[0];
        if t > first.0 {
            // El camino andado, no la línea recta: al girar no va más despacio.
            let way: f64 = self.last.iter().zip(self.last.iter().skip(1)).map(|(a, b)| (b.1 - a.1).hypot(b.2 - a.2)).sum();
            g.speed = way / (t - first.0) * 3.6;
        }
        Some(g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_mod() {
        let mut r = Reader::default();
        assert_eq!(r.line("Loading config file", 0), None);
        let g = r.line("[BodyLink] pos 2894.13 2918.21 106.75 c=0 d=1 m=-1 t=10.00", 5).unwrap();
        assert_eq!((g.combat, g.dialog, g.mounted, g.speed, g.height, g.at), (false, true, false, 0.0, 106.75, 5));
        let g = r.line("[BodyLink] pos 2894.63 2918.21 106.75 c=1 d=0 m=0 t=10.25", 260).unwrap();
        assert!(g.combat && (g.speed - 7.2).abs() < 0.01, "medio metro en un cuarto de segundo: {}", g.speed);
        let g = r.line("[BodyLink] pos 100.0 100.0 10.0 c=0 d=0 m=0 t=10.50", 500).unwrap();
        assert_eq!((g.speed, g.stamina), (0.0, None), "un viaje rápido no es correr");
        r.line("[BodyLink] pos 100.0 100.0 10.0 c=0 d=0 m=0 s=160.0 t=10.75", 750);
        let g = r.line("[BodyLink] pos 100.0 100.0 10.0 c=0 d=0 m=0 s=40.0 t=11.00", 1000).unwrap();
        assert_eq!(g.stamina, Some(0.25));
    }

    #[test]
    fn the_slope_of_the_road() {
        let mut r = Reader::default();
        let mut go = |i: i32, z: f64| r.line(&format!("[BodyLink] pos {:.2} 0.00 {z:.2} c=0 d=0 m=0 t={:.2}", i as f64 * 0.5, i as f64 * 0.25), i as i64 * 250).unwrap().slope;
        assert_eq!(go(0, 0.0), 0.0);
        let up = (1..60).map(|i| go(i, i as f64 * 0.5 * 0.06)).last().unwrap();
        assert!((up - 6.0).abs() < 0.2, "{up}");
        assert!((go(59, 59.0 * 0.5 * 0.06) - 6.0).abs() < 0.2, "quieto, se queda");
        let down = (60..120).map(|i| go(i, 1.8 - (i - 60) as f64 * 0.05)).last().unwrap();
        assert!((down + 10.0).abs() < 0.3, "{down}");
    }

    #[test]
    fn turning_round_on_a_hill() {
        let mut r = Reader::default();
        let mut t = 0.0;
        // `x`: metros; sube un 10 % hacia +x.
        let mut go = |x: f64, look: f64, dt: f64| {
            t += dt;
            r.line(&format!("[BodyLink] pos {x:.2} 0.00 {:.2} c=0 d=0 m=0 h={look:.0} t={t:.2}", x * 0.1), (t * 1000.0) as i64).unwrap().slope
        };
        let up = (0..60).map(|i| go(i as f64 * 0.5, 0.0, 0.25)).last().unwrap();
        assert!((up - 10.0).abs() < 0.5, "{up}");
        assert!(go(29.5, 180.0, 0.25) > 9.0, "un vistazo atrás no cuenta");
        let back = go(29.5, 178.0, 2.0);
        assert!((back + 10.0).abs() < 0.5, "quieto y mirando abajo: {back}");
        let side = (go(29.5, 90.0, 0.25), go(29.5, 90.0, 2.0)).1;
        assert!(side.abs() < 0.5, "de lado: {side}");
        // Baja por donde ha subido, y vuelve a subir: nunca al revés.
        let down: Vec<f64> = (1..30).map(|i| go(29.5 - i as f64 * 0.5, 180.0, 0.25)).skip(4).collect();
        assert!(down.iter().all(|s| (s + 10.0).abs() < 0.8), "{down:?}");
        let again: Vec<f64> = (1..30).map(|i| go(15.0 + i as f64 * 0.5, 0.0, 0.25)).skip(4).collect();
        assert!(again.iter().all(|s| (s - 10.0).abs() < 0.8), "{again:?}");
    }
}

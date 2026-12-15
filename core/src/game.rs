//! Lo que cuenta el juego: dónde está el personaje y qué está haciendo. Lo escribe el mod en el registro del juego, una
//! línea cada cuarto de segundo mientras se mueve:
//!   [BodyLink] pos <x> <y> <z> c=<combate> d=<diálogo> m=<a caballo> t=<segundos>

use std::collections::VecDeque;

use serde::Serialize;

/// La velocidad se mira en este rato (segundos).
const WINDOW: f64 = 0.9;

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
pub struct Game {
    pub combat: bool,
    pub dialog: bool,
    pub mounted: bool,
    /// km/h en horizontal.
    pub speed: f64,
    /// Metros.
    pub height: f64,
    /// Milisegundos (del reloj de quien llama) de la última línea.
    pub at: i64,
}

#[derive(Debug, Default)]
pub struct Reader {
    last: VecDeque<(f64, f64, f64)>,
}

impl Reader {
    /// Una línea del registro. `None` si no es del mod.
    pub fn line(&mut self, text: &str, now: i64) -> Option<Game> {
        let rest = text.split_once("[BodyLink] pos ")?.1;
        let mut it = rest.split_whitespace();
        let mut num = || it.next()?.parse::<f64>().ok();
        let (x, y, z) = (num()?, num()?, num()?);
        let (mut g, mut t) = (Game { height: z, at: now, ..Game::default() }, now as f64 / 1000.0);
        for w in it {
            match w.split_once('=') {
                Some(("c", v)) => g.combat = v == "1",
                Some(("d", v)) => g.dialog = v == "1",
                Some(("m", v)) => g.mounted = v == "1",
                Some(("t", v)) => t = v.parse().unwrap_or(t),
                _ => {}
            }
        }
        // Otra partida, un viaje rápido o un parón: se empieza de nuevo.
        if self.last.back().is_some_and(|l| t <= l.0 || t - l.0 > 1.5 || (x - l.1).hypot(y - l.2) > 15.0) {
            self.last.clear();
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
        assert_eq!(g.speed, 0.0, "un viaje rápido no es correr");
    }
}

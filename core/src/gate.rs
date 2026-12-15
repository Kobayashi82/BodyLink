//! Sin juego, BodyLink no toca la cinta (decidido por el usuario): ni la arranca, ni la acelera, ni la para si la lleva otro.
//! Si el juego se cierra con ella en marcha, la para antes de soltarla: si no, se quedaría andando sin nadie al mando.

use crate::{Belt, Phase};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Gate {
    /// Sin juego: la cinta no es cosa de BodyLink.
    #[default]
    Off,
    On,
    /// El juego se ha cerrado: parándola.
    Closing,
}

impl Gate {
    /// Una vuelta. `active`: hay juego. `guided`: la cinta la lleva una sesión de K-Fitness, y esa no se para.
    pub fn step(self, active: bool, belt: Option<Belt>, guided: bool) -> Self {
        let moving = belt.is_some_and(|b| matches!(b.phase, Phase::Running | Phase::Countdown));
        match self {
            Gate::Off | Gate::On if active => Gate::On,
            Gate::On if moving && !guided => Gate::Closing,
            // Hasta que se vea que frena, aunque entretanto se abra otro juego.
            Gate::Closing if moving => Gate::Closing,
            Gate::Closing if active => Gate::On,
            _ => Gate::Off,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(phase: Phase) -> Option<Belt> {
        Some(Belt { phase, ..Belt::default() })
    }

    #[test]
    fn closing_the_game_stops_the_belt_and_lets_go() {
        let g = Gate::Off.step(true, b(Phase::Idle), false);
        assert_eq!(g, Gate::On);
        let g = g.step(false, b(Phase::Running), false);
        assert_eq!(g, Gate::Closing);
        assert_eq!(g.step(true, b(Phase::Running), false), Gate::Closing);
        assert_eq!(g.step(false, b(Phase::Stopping), false), Gate::Off);
        assert_eq!(g.step(true, b(Phase::Idle), false), Gate::On);
        assert_eq!(g.step(false, None, false), Gate::Off, "sin conexión no hay nada que parar");
    }

    #[test]
    fn without_a_game_the_belt_is_someone_elses() {
        assert_eq!(Gate::Off.step(false, b(Phase::Running), false), Gate::Off, "andando con sus botones, no se para");
        assert_eq!(Gate::On.step(false, b(Phase::Running), true), Gate::Off, "ni una sesión guiada");
        assert_eq!(Gate::On.step(false, b(Phase::Idle), false), Gate::Off);
    }
}

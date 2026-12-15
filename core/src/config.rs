//! Lo que se ajusta en la ventana: los límites de la cinta (los pone BodyLink, no K-Fitness) y los botones.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    /// km/h a los que se pone al arrancar.
    pub walk: f64,
    /// km/h al correr.
    pub run: f64,
    /// Nunca más rápido que esto, se pida lo que se pida.
    pub max_speed: f64,
    /// %. Si la cinta pasa de aquí, se baja.
    pub max_incline: f64,
    /// Desde esta velocidad real, el juego esprinta.
    pub sprint_at: f64,
    /// A esta velocidad el stick va del todo hacia delante.
    pub stick_full: f64,
    /// Lo mínimo que se inclina el stick con la cinta en marcha: por debajo, muchos juegos no se mueven.
    pub stick_min: f64,
    /// Cuánto cambia la velocidad cada pulsación de la cruceta.
    pub step: f64,
    /// Con el stick a fondo, cuánto cambia la velocidad pedida: km/h por segundo.
    pub throttle: f64,
    /// Lo que tarda la cinta en cambiar de velocidad, en km/h por segundo. Se mide en Probar.
    pub belt_rate: f64,
    pub buttons: Buttons,
}

/// Qué botón del mando real hace cada cosa, y qué botón del virtual es esprintar en el juego.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Buttons {
    /// Atajo: a la velocidad de correr, y otra vez para volver a la de antes (con la cinta en marcha).
    pub run: String,
    /// Modo pausa: para la cinta y devuelve el mando tal cual.
    pub pause: String,
    /// La cruceta arriba y abajo cambia la velocidad.
    pub dpad_speed: bool,
    /// El botón de esprintar del juego.
    pub sprint: String,
    /// `hold`: se mantiene pulsado mientras se corre; `toggle`: una pulsación al empezar y otra al acabar.
    pub sprint_style: String,
}

impl Default for Config {
    fn default() -> Self {
        Self { walk: 4.0, run: 7.5, max_speed: 8.0, max_incline: 6.0, sprint_at: 7.0, stick_full: 5.0, stick_min: 0.35, step: 0.5, throttle: 1.0, belt_rate: 0.6, buttons: Buttons::default() }
    }
}

impl Default for Buttons {
    fn default() -> Self {
        Self { run: "L3".into(), pause: "Asistente".into(), dpad_speed: true, sprint: "L3".into(), sprint_style: "hold".into() }
    }
}

impl Config {
    /// Lo que no tiene sentido, a algo que sí: velocidades dentro de lo que da la cinta y en orden.
    pub fn fixed(mut self) -> Self {
        let d = Self::default();
        let ok = |v: f64, lo: f64, hi: f64, def: f64| if v.is_finite() { v.clamp(lo, hi) } else { def };
        self.max_speed = ok(self.max_speed, 0.8, 12.0, d.max_speed);
        self.walk = ok(self.walk, 0.8, self.max_speed, d.walk);
        self.run = ok(self.run, self.walk, self.max_speed, d.run);
        self.sprint_at = ok(self.sprint_at, 0.8, 12.0, d.sprint_at);
        self.max_incline = ok(self.max_incline, 0.0, 15.0, d.max_incline);
        self.stick_full = ok(self.stick_full, 1.0, 12.0, d.stick_full);
        self.stick_min = ok(self.stick_min, 0.0, 1.0, d.stick_min);
        self.step = ok(self.step, 0.1, 2.0, d.step);
        self.throttle = ok(self.throttle, 0.2, 3.0, d.throttle);
        self.belt_rate = ok(self.belt_rate, 0.05, 5.0, d.belt_rate);
        self
    }
}

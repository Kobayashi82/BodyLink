//! Un mando de Xbox: el real que se lee y el virtual que ve el juego tienen la misma forma (la de XInput).

use serde::{Deserialize, Serialize};

/// Los botones, con los valores de XInput. Por encima de los 16 bits, los que no tiene un mando de Xbox (los del de
/// Stadia y el de Steam): nunca llegan al juego, así que valen para BodyLink sin chocar con nada.
pub mod b {
    pub const UP: u32 = 0x0001;
    pub const DOWN: u32 = 0x0002;
    pub const LEFT: u32 = 0x0004;
    pub const RIGHT: u32 = 0x0008;
    pub const START: u32 = 0x0010;
    pub const BACK: u32 = 0x0020;
    pub const L3: u32 = 0x0040;
    pub const R3: u32 = 0x0080;
    pub const LB: u32 = 0x0100;
    pub const RB: u32 = 0x0200;
    pub const A: u32 = 0x1000;
    pub const B: u32 = 0x2000;
    pub const X: u32 = 0x4000;
    pub const Y: u32 = 0x8000;
    pub const GUIDE: u32 = 0x0400;
    /// Stadia: el botón del Asistente de Google. Steam: el de los tres puntos.
    pub const ASSIST: u32 = 1 << 16;
    /// Stadia: el de captura.
    pub const CAPTURE: u32 = 1 << 17;
    /// Steam: los de detrás, los de arriba y los de abajo.
    pub const L4: u32 = 1 << 18;
    pub const R4: u32 = 1 << 19;
    pub const L5: u32 = 1 << 20;
    pub const R5: u32 = 1 << 21;
    /// Lo que entiende un mando de Xbox.
    pub const XBOX: u32 = 0xFFFF;
}

/// Los nombres que se usan en la configuración y en la pantalla.
pub const NAMES: [(&str, u32); 21] = [
    ("A", b::A), ("B", b::B), ("X", b::X), ("Y", b::Y), ("LB", b::LB), ("RB", b::RB), ("View", b::BACK), ("Menu", b::START),
    ("L3", b::L3), ("R3", b::R3), ("Arriba", b::UP), ("Abajo", b::DOWN), ("Izquierda", b::LEFT), ("Derecha", b::RIGHT),
    ("Stadia", b::GUIDE), ("Asistente", b::ASSIST), ("Captura", b::CAPTURE),
    ("L4", b::L4), ("R4", b::R4), ("L5", b::L5), ("R5", b::R5),
];

pub fn button(name: &str) -> u32 {
    NAMES.iter().find(|(n, _)| *n == name).map_or(0, |(_, v)| *v)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Pad {
    pub buttons: u32,
    pub lt: u8,
    pub rt: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}

impl Pad {
    pub fn has(&self, b: u32) -> bool {
        b != 0 && self.buttons & b == b
    }

    /// El stick izquierdo hacia delante, de -1 a 1.
    pub fn forward(&self) -> f64 {
        self.ly as f64 / 32767.0
    }
}

/// De 0 a 1, al eje de un stick.
pub fn axis(v: f64) -> i16 {
    (v.clamp(-1.0, 1.0) * 32767.0).round() as i16
}

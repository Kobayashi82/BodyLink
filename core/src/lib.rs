//! BodyLink: lo que hace el mando virtual a partir del mando real y la cinta.
//!
//! Aquí no hay nada de Windows ni de Bluetooth: entra el estado del mando real y de la cinta, y sale el mando virtual y
//! las órdenes para la cinta. Así se prueba sin nada conectado.

pub mod config;
pub mod game;
pub mod gate;
pub mod motor;
pub mod pad;
pub mod session;
pub mod sim;

/// En qué está la cinta, como lo cuenta K-Fitness (`docs/enlace.md` de su repo).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    #[default]
    Idle,
    Countdown,
    Running,
    Stopping,
    Paused,
    Fault,
}

/// Lo último que ha marcado la cinta (la de verdad o la simulada).
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Serialize)]
pub struct Belt {
    pub phase: Phase,
    /// km/h
    pub speed: f64,
    /// %
    pub incline: f64,
    pub meters: f64,
    pub seconds: i64,
    /// Milisegundos (del reloj de quien llama) en que llegó.
    pub at: i64,
}

/// Lo que se le pide a la cinta. Arrancarla, solo con un gesto claro de quien está encima (el stick adelante, mantenido).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
#[serde(tag = "cmd", rename_all = "lowercase")]
pub enum Order {
    Start,
    Set { speed: f64, incline: f64 },
    Stop,
}

//! Death Stranding (Director's Cut): dónde está Sam, leído de la memoria del juego sin tocarlo. Las direcciones son las que
//! ha mapeado el mod cooperativo openstrand (MIT, `mod/gamelayout.h` y `mod/game_offsets.md`) para la compilación 13300582
//! de Steam. Con otra no se lee nada: podría ser cualquier cosa.
//!
//! El jugador: gestor en ejecutable+0x7bc7568 → lista (+0x40, cuántos en +0x38) → el de número 0 (+0x88) → su entidad
//! (+0x70). De la entidad: la posición, 3 f64 en +0xc8 (z arriba, metros); el giro, 9 f32 en +0xe0, con la fila 1 hacia
//! delante; y en +0x70 su padre, que solo tiene subido a un vehículo. Su aguante: el componente de vida (entidad +0x54e0,
//! comprobado por su tabla virtual, ejecutable+0x3d7cbb0), f32 en +0x110 de un máximo en +0x104.

pub const EXE: &str = "ds.exe";
pub const APP: &str = "1850570";
pub const BUILD: &str = "13300582";

const GESTOR: u64 = 0x7bc7568;
const VIDA: u64 = 0x54e0;
const VIDA_TABLA: u64 = 0x3d7cbb0;

use crate::memoria::Proceso;

#[derive(Debug, Clone, Copy)]
pub struct Sam {
    pub pos: [f64; 3],
    /// Hacia dónde mira, en grados: 0 hacia +x y 90 hacia +y.
    pub rumbo: Option<f64>,
    pub vehiculo: bool,
    /// De 0 a 1.
    pub aguante: Option<f64>,
}

pub fn lee(p: &Proceso) -> Option<Sam> {
    let gestor = p.puntero(p.base + GESTOR)?;
    let n: i32 = p.lee(gestor + 0x38)?;
    if !(1..=64).contains(&n) {
        return None;
    }
    let lista = p.puntero(gestor + 0x40)?;
    let jugador = (0..n as u64).filter_map(|i| p.puntero(lista + 8 * i)).find(|j| p.lee::<u32>(j + 0x88) == Some(0))?;
    let e = p.puntero(jugador + 0x70)?;
    let pos: [f64; 3] = p.lee(e + 0xc8)?;
    if !pos.iter().all(|v| v.is_finite() && v.abs() < 1e6) {
        return None;
    }
    let giro: [f32; 9] = p.lee(e + 0xe0)?;
    let (fx, fy) = (giro[3] as f64, giro[4] as f64);
    let rumbo = (fx.abs() + fy.abs() > 0.01).then(|| fy.atan2(fx).to_degrees());
    let vehiculo = p.lee::<u64>(e + 0x70).is_some_and(|v| v != 0);
    let aguante = p.puntero(e + VIDA).filter(|v| p.lee::<u64>(*v) == Some(p.base + VIDA_TABLA)).and_then(|v| {
        let (hay, max) = (p.lee::<f32>(v + 0x110)?, p.lee::<f32>(v + 0x104)?);
        (max > 0.0 && hay.is_finite()).then(|| (hay / max).clamp(0.0, 1.0) as f64)
    });
    Some(Sam { pos, rumbo, vehiculo, aguante })
}

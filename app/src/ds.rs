//! Death Stranding (Director's Cut): dónde está Sam, leído de la memoria del juego sin tocarlo. Las direcciones son las que
//! ha mapeado el mod cooperativo openstrand (MIT, `mod/gamelayout.h` y `mod/game_offsets.md`) para la compilación 13300582
//! de Steam. Con otra no se lee nada: podría ser cualquier cosa.
//!
//! El jugador: gestor en ejecutable+0x7bc7568 → lista (+0x40, cuántos en +0x38) → el de número 0 (+0x88) → su entidad
//! (+0x70). De la entidad: la posición, 3 f64 en +0xc8 (z arriba, metros); el giro, 9 f32 en +0xe0, con la fila 1 hacia
//! delante; y en +0x70 su padre, que solo tiene subido a un vehículo. Su aguante: el componente de vida (entidad +0x54e0,
//! comprobado por su tabla virtual, ejecutable+0x3d7cbb0), f32 en +0x110 de un máximo en +0x104.

/// Un juego que se lee de su memoria: su ejecutable, su número en Steam, la compilación para la que valen las
/// direcciones, su registro y cómo se lee.
pub struct Leido {
    pub nombre: &'static str,
    pub exe: &'static str,
    pub app: &'static str,
    pub build: &'static str,
    pub log: &'static str,
    pub lee: fn(&Proceso) -> Option<Sam>,
}

pub const DS1: Leido = Leido { nombre: "Death Stranding", exe: "ds.exe", app: "1850570", build: "13300582", log: "ds.log", lee };
pub const DS2: Leido = Leido { nombre: "Death Stranding 2", exe: "DS2.exe", app: "3280350", build: "23923251", log: "ds2.log", lee: lee2 };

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

/// Death Stranding 2 (Steam 1.10.89.0, compilación 23923251), con las direcciones del mod «Sam Overhaul» de
/// gutzufuss1477 (`construction_shelter.cpp`, `probeSpatial`): gestor en ejecutable+0x0623DF40 → filas (+0x40) → la primera →
/// el jugador (+0x48), comprobado por su tabla virtual → la posición, 3 f64 en +0xE8 (z arriba). El giro, por analogía con
/// el primero, 9 f32 justo detrás (+0x100); si no tiene sentido, se deja sin rumbo y la cuesta sale de por dónde va. En un
/// vehículo, su padre en +0x90 (el +0x70 del primero, desplazado como la posición), vacío a pie: encontrado comparando a Sam
/// subido y bajado dos veces (2026-12-15). Su aguante: la pieza en +0x56E8 (tabla virtual ejecutable+0x3245E20), f32 en +0x13C
/// de un máximo en +0x130 (1000; en +0x134, un techo algo menor): encontrado grabándolo al cansarse y al recuperarse.
fn lee2(p: &Proceso) -> Option<Sam> {
    let gestor = p.puntero(p.base + 0x0623_DF40)?;
    let filas = p.puntero(gestor + 0x40)?;
    let fila = p.puntero(filas)?;
    let j = p.puntero(fila + 0x48)?;
    let tabla = p.lee::<u64>(j)?;
    if tabla != p.base + 0x0323_3158 && tabla != p.base + 0x0323_3A68 {
        return None;
    }
    let pos: [f64; 3] = p.lee(j + 0xe8)?;
    if !pos.iter().all(|v| v.is_finite() && v.abs() < 1e6) {
        return None;
    }
    let giro: [f32; 9] = p.lee(j + 0x100)?;
    let fila1 = (giro[3] as f64, giro[4] as f64, giro[5] as f64);
    let unidad = (fila1.0 * fila1.0 + fila1.1 * fila1.1 + fila1.2 * fila1.2 - 1.0).abs() < 0.05;
    let rumbo = (unidad && fila1.0.abs() + fila1.1.abs() > 0.01).then(|| fila1.1.atan2(fila1.0).to_degrees());
    let vehiculo = p.lee::<u64>(j + 0x90).is_some_and(|v| v != 0);
    let aguante = p.puntero(j + 0x56e8).filter(|v| p.lee::<u64>(*v) == Some(p.base + 0x0324_5E20)).and_then(|v| {
        let (hay, max) = (p.lee::<f32>(v + 0x13c)?, p.lee::<f32>(v + 0x130)?);
        (max > 0.0 && hay.is_finite()).then(|| (hay / max).clamp(0.0, 1.0) as f64)
    });
    Some(Sam { pos, rumbo, vehiculo, aguante })
}

fn lee(p: &Proceso) -> Option<Sam> {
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

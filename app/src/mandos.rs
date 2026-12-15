//! El mando real, por XInput, y el virtual, con ViGEmBus: el único que debe ver el juego (el real se le oculta con
//! HidHide).

use std::sync::{Arc, Mutex};

use bodylink_core::pad::Pad;
use vigem_client::{Client, TargetId, XButtons, XGamepad, Xbox360Wired};
use windows::Win32::UI::Input::XboxController::{XINPUT_STATE, XINPUT_VIBRATION, XInputGetState, XInputSetState};

/// El primer mando XInput conectado que no sea el virtual. `None` si no hay ninguno.
pub fn real(virtual_slot: Option<u32>) -> Option<(u32, Pad)> {
    (0..4u32).filter(|i| Some(*i) != virtual_slot).find_map(|i| {
        let mut s = XINPUT_STATE::default();
        // 0 es ERROR_SUCCESS: está conectado.
        (unsafe { XInputGetState(i, &mut s) } == 0).then(|| {
            let g = s.Gamepad;
            (i, Pad { buttons: g.wButtons.0 as u32, lt: g.bLeftTrigger, rt: g.bRightTrigger, lx: g.sThumbLX, ly: g.sThumbLY, rx: g.sThumbRX, ry: g.sThumbRY })
        })
    })
}

/// Los dos motores, el grande y el pequeño, de 0 a 255.
pub fn vibra(slot: u32, (grande, chico): (u8, u8)) {
    let v = XINPUT_VIBRATION { wLeftMotorSpeed: grande as u16 * 257, wRightMotorSpeed: chico as u16 * 257 };
    unsafe { XInputSetState(slot, &v) };
}

pub struct Virtual {
    mando: Xbox360Wired<Client>,
    /// En qué hueco de XInput ha caído, para no leerlo como si fuera el real.
    pub slot: Option<u32>,
    /// Lo que pide vibrar el juego: el motor grande y el pequeño.
    juego: Arc<Mutex<(u8, u8)>>,
}

impl Virtual {
    pub fn conecta() -> Result<Self, String> {
        let client = Client::connect().map_err(|e| format!("no se encuentra ViGEmBus: {e}"))?;
        let mut mando = Xbox360Wired::new(client, TargetId::XBOX360_WIRED);
        mando.plugin().map_err(|e| format!("no se ha podido crear el mando virtual: {e}"))?;
        mando.wait_ready().map_err(|e| format!("el mando virtual no responde: {e}"))?;
        let juego = Arc::new(Mutex::new((0, 0)));
        // Sin esto se juega igual, solo que sin vibración.
        if let Ok(avisos) = mando.request_notification() {
            let j = juego.clone();
            avisos.spawn_thread(move |_, n| *j.lock().unwrap() = (n.large_motor, n.small_motor));
        }
        let mut v = Self { mando, slot: None, juego };
        v.busca_slot();
        Ok(v)
    }

    /// Windows tarda un poco en darle hueco: se pregunta hasta saberlo.
    pub fn busca_slot(&mut self) {
        if self.slot.is_none() {
            self.slot = self.mando.get_user_index().ok();
        }
    }

    pub fn vibra_juego(&self) -> (u8, u8) {
        *self.juego.lock().unwrap()
    }

    pub fn manda(&mut self, p: &Pad) -> Result<(), String> {
        // Lo que no tiene un mando de Xbox (los botones de Stadia) no llega al juego.
        let g = XGamepad { buttons: XButtons((p.buttons & bodylink_core::pad::b::XBOX) as u16), left_trigger: p.lt, right_trigger: p.rt, thumb_lx: p.lx, thumb_ly: p.ly, thumb_rx: p.rx, thumb_ry: p.ry };
        self.mando.update(&g).map_err(|e| e.to_string())
    }
}

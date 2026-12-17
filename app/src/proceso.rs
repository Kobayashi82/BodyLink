//! Qué juego de los conocidos está abierto, por su ejecutable. Tiene que tener ventana: al cerrarse, el proceso puede seguir
//! ahí un rato.

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use bodylink_core::config::GAMES;
use windows::Win32::{
    Foundation::{CloseHandle, HWND, LPARAM},
    System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS},
};
use windows::{
    Win32::UI::{Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F11}, WindowsAndMessaging::{EnumWindows, GetForegroundWindow, GetWindowThreadProcessId, IsWindowVisible}},
    core::BOOL,
};

/// Cuál, y su proceso.
#[derive(Clone, Default)]
pub struct Abierto(Arc<Mutex<Option<(&'static str, u32)>>>);

/// ¿Tiene este proceso alguna ventana a la vista? Minimizada también vale.
fn con_ventana(pid: u32) -> bool {
    unsafe extern "system" fn mira(h: HWND, l: LPARAM) -> BOOL {
        let busca = unsafe { &mut *(l.0 as *mut (u32, bool)) };
        let mut p = 0;
        unsafe { GetWindowThreadProcessId(h, Some(&mut p)) };
        if p == busca.0 && unsafe { IsWindowVisible(h) }.as_bool() {
            busca.1 = true;
        }
        BOOL::from(!busca.1)
    }
    let mut b = (pid, false);
    // Cortar al encontrarla cuenta como error: lo que vale es lo apuntado.
    let _ = unsafe { EnumWindows(Some(mira), LPARAM(&mut b as *mut _ as isize)) };
    b.1
}

/// Los procesos, por su ejecutable, hasta que `f` diga algo.
fn procesos<T>(mut f: impl FnMut(&str, u32) -> Option<T>) -> Option<T> {
    let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut hay = Process32FirstW(s, &mut e).is_ok();
        let mut r = None;
        while hay && r.is_none() {
            let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
            let nombre = String::from_utf16_lossy(&e.szExeFile[..n]);
            r = f(&nombre, e.th32ProcessID);
            hay = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
        r
    }
}

fn busca() -> Option<(&'static str, u32)> {
    procesos(|nombre, pid| GAMES.iter().find(|g| g.2.eq_ignore_ascii_case(nombre) && con_ventana(pid)).map(|g| (g.0, pid)))
}

/// El proceso de un programa abierto.
pub fn pid(exe: &str) -> Option<u32> {
    procesos(|nombre, pid| nombre.eq_ignore_ascii_case(exe).then_some(pid))
}

impl Abierto {
    pub fn arranca() -> Self {
        let a = Self::default();
        let otro = a.clone();
        std::thread::spawn(move || {
            loop {
                let j = busca();
                *otro.0.lock().unwrap() = j;
                std::thread::sleep(Duration::from_secs(1));
            }
        });
        a
    }

    pub fn ahora(&self) -> Option<&'static str> {
        self.0.lock().unwrap().map(|j| j.0)
    }

    /// F11 pulsado, con el juego o BodyLink delante: en otros programas, como el navegador, es suyo. Solo se mira: al juego
    /// le llega igual.
    pub fn f11(&self) -> bool {
        if unsafe { GetAsyncKeyState(VK_F11.0 as i32) } >= 0 {
            return false;
        }
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid)) };
        pid == std::process::id() || self.0.lock().unwrap().is_some_and(|j| j.1 == pid)
    }
}

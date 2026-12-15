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
    Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsWindowVisible},
    core::BOOL,
};

#[derive(Clone, Default)]
pub struct Abierto(Arc<Mutex<Option<&'static str>>>);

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

fn busca() -> Option<&'static str> {
    let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut hay = Process32FirstW(s, &mut e).is_ok();
        let mut juego = None;
        while hay && juego.is_none() {
            let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
            let nombre = String::from_utf16_lossy(&e.szExeFile[..n]);
            juego = GAMES.iter().find(|g| g.2.eq_ignore_ascii_case(&nombre) && con_ventana(e.th32ProcessID)).map(|g| g.0);
            hay = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
        juego
    }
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
        *self.0.lock().unwrap()
    }
}

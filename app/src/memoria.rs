//! Leer la memoria de otro programa, sin escribir nada ni meter nada en él: para los juegos sin mods, como Death Stranding.

use std::ffi::c_void;

use windows::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::{
        Diagnostics::{
            Debug::ReadProcessMemory,
            ToolHelp::{CreateToolhelp32Snapshot, MODULEENTRY32W, Module32FirstW, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPMODULE, TH32CS_SNAPPROCESS},
        },
        Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ},
    },
};

pub struct Proceso {
    h: HANDLE,
    /// Dónde está cargado su ejecutable: las direcciones de los mods se cuentan desde aquí.
    pub base: u64,
    pub pid: u32,
}

// Solo se lee: el asa se puede usar desde cualquier hilo.
unsafe impl Send for Proceso {}

fn pid(exe: &str) -> Option<u32> {
    let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut hay = Process32FirstW(s, &mut e).is_ok();
        let mut pid = None;
        while hay && pid.is_none() {
            let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
            if String::from_utf16_lossy(&e.szExeFile[..n]).eq_ignore_ascii_case(exe) {
                pid = Some(e.th32ProcessID);
            }
            hay = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
        pid
    }
}

impl Proceso {
    /// El programa con este ejecutable, si está abierto.
    pub fn abre(exe: &str) -> Option<Self> {
        let pid = pid(exe)?;
        unsafe {
            let s = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE, pid).ok()?;
            let mut m = MODULEENTRY32W { dwSize: size_of::<MODULEENTRY32W>() as u32, ..Default::default() };
            // El primer módulo es el propio ejecutable.
            let base = Module32FirstW(s, &mut m).is_ok().then(|| m.modBaseAddr as u64);
            let _ = CloseHandle(s);
            let h = OpenProcess(PROCESS_VM_READ | PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            Some(Self { h, base: base?, pid })
        }
    }

    pub fn lee<T: Copy + Default>(&self, at: u64) -> Option<T> {
        let mut v = T::default();
        let mut n = 0usize;
        unsafe { ReadProcessMemory(self.h, at as *const c_void, &mut v as *mut T as *mut c_void, size_of::<T>(), Some(&mut n)) }.ok()?;
        (n == size_of::<T>()).then_some(v)
    }

    /// Un puntero de verdad: ni nulo ni fuera de lo que usa un programa.
    pub fn puntero(&self, at: u64) -> Option<u64> {
        self.lee::<u64>(at).filter(|p| *p != 0 && *p < 0x0000_8000_0000_0000)
    }
}

impl Drop for Proceso {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.h) };
    }
}

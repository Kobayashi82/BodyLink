//! Prueba: lo que manda el panel derecho del Steam Controller alrededor de cada vez que se suelta.
//! Con BodyLink abierto está escondido: antes, `HidHideCLI --app-reg <este exe>`, y después `--app-unreg`.
use std::{collections::VecDeque, time::{Duration, Instant}};

fn main() {
    let veces: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(10);
    let api = hidapi::HidApi::new().expect("hidapi");
    let l: Vec<_> = api.device_list().filter(|d| d.vendor_id() == 0x28DE && d.usage_page() >= 0xff00).filter_map(|d| d.open_device(&api).ok()).collect();
    println!("abiertos: {}", l.len());
    let t0 = Instant::now();
    let (mut v, mut van, mut tocaba): (VecDeque<String>, usize, bool) = Default::default();
    let mut buf = [0u8; 64];
    while van < veces && t0.elapsed() < Duration::from_secs(240) {
        for d in &l {
            let Ok(n) = d.read_timeout(&mut buf, 3) else { continue };
            if n < 30 || buf[0] != 0x42 {
                continue;
            }
            let toca = buf[4] & 0x20 != 0;
            let e = |i: usize| i16::from_le_bytes([buf[i], buf[i + 1]]);
            v.push_back(format!("{:.0}ms toca {} x {} y {} presion {} | stick der {} {}", t0.elapsed().as_secs_f64() * 1000.0, toca as u8, e(24), e(26), u16::from_le_bytes([buf[28], buf[29]]), e(14), e(16)));
            if v.len() > 22 {
                v.pop_front();
            }
            if tocaba && !toca {
                van += 1;
                println!("--- suelta {van}");
                v.iter().for_each(|x| println!("{x}"));
            }
            tocaba = toca;
        }
    }
}

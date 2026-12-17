//! Prueba: lee unos segundos lo que manda el Steam Controller de 2026, en crudo, sin mandarle nada.
//! cargo run --release --example steam_crudo [segundos]
use std::time::{Duration, Instant};

fn main() {
    let seg = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(6);
    let api = hidapi::HidApi::new().expect("hidapi");
    let mut abiertos = Vec::new();
    for d in api.device_list().filter(|d| d.vendor_id() == 0x28DE) {
        let a = d.open_device(&api);
        println!("{:04x} interfaz {} uso {:x}/{:x} {:?} abre: {:?}\n  {}", d.product_id(), d.interface_number(), d.usage_page(), d.usage(), d.product_string(), a.as_ref().map(|_| ()), d.path().to_string_lossy());
        if let Ok(a) = a && d.usage_page() >= 0xff00 {
            abiertos.push((d.interface_number(), a, std::collections::BTreeMap::<(u8, usize), u32>::new(), Vec::new()));
        }
    }
    let fin = Instant::now() + Duration::from_secs(seg);
    let mut buf = [0u8; 64];
    while Instant::now() < fin {
        for (i, d, cuenta, ultimo) in &mut abiertos {
            let Ok(n) = d.read_timeout(&mut buf, 2) else { continue };
            if n == 0 {
                continue;
            }
            let c = cuenta.entry((buf[0], n)).or_default();
            *c += 1;
            if *c <= 2 || *c % 250 == 0 || (buf[0] == 0x42 || buf[0] == 0x45 || buf[0] == 0x47) && n > 6 && buf[2..6] != ultimo[..] {
                println!("i{i} {:02x?}", &buf[..n.min(34)]);
            }
            if n > 6 {
                *ultimo = buf[2..6].to_vec();
            }
        }
    }
    for (i, _, c, _) in &abiertos {
        println!("interfaz {i}: {c:x?}");
    }
}

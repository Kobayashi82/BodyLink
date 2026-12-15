//! Prueba: lee unos segundos lo que manda el mando de Stadia, en crudo.  cargo run --example stadia_crudo
fn main() {
    let api = hidapi::HidApi::new().expect("hidapi");
    for d in api.device_list().filter(|d| d.vendor_id() == 0x18D1) {
        println!("{:04x}:{:04x} uso {:x}/{:x} {:?} {}", d.vendor_id(), d.product_id(), d.usage_page(), d.usage(), d.product_string(), d.path().to_string_lossy());
    }
    let d = api.device_list().find(|d| d.vendor_id() == 0x18D1 && d.product_id() == 0x9400).expect("no está el mando");
    let dev = d.open_device(&api).expect("abrir");
    let mut buf = [0u8; 64];
    let fin = std::time::Instant::now() + std::time::Duration::from_secs(6);
    let mut ultimo = Vec::new();
    while std::time::Instant::now() < fin {
        if let Ok(n) = dev.read_timeout(&mut buf, 200) {
            if n > 0 && buf[..n] != ultimo[..] {
                println!("{:02x?}", &buf[..n]);
                ultimo = buf[..n].to_vec();
            }
        }
    }
}

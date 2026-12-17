fn main() {
    // Sin esto, al cambiar el icono el ejecutable se queda con el viejo.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}

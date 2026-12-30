include!("recursos.rs");
// El enlazador no admite rutas con espacios: todo lo que necesita se deja en la carpeta de trabajo.
fn main() {
    let o = std::env::var("OUT_DIR").unwrap();
    std::fs::copy("enlace/libadvapi32.a", format!("{o}/libadvapi32.a")).unwrap();
    std::fs::write(format!("{o}/nada.res"), recursos("Nāda", [1, 0, 0])).unwrap();
    println!("cargo:rustc-link-search=native={o}\ncargo:rustc-link-arg-bins={o}/nada.res");
    for f in ["enlace/libadvapi32.a", "recursos.rs", "src/icono.rs", "build.rs"] { println!("cargo:rerun-if-changed={f}"); }
}

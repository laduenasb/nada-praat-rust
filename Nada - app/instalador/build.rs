include!("../recursos.rs");
use std::io::Write;
// NADA_PAQUETE: carpeta con los archivos que se instalan. Se comprimen aquí y van dentro del instalador.
fn main() {
    let o = std::env::var("OUT_DIR").unwrap(); std::fs::copy("../enlace/libadvapi32.a", format!("{o}/libadvapi32.a")).unwrap();
    std::fs::write(format!("{o}/i.res"), recursos("Instalador de Nāda", [1, 0, 0])).unwrap(); println!("cargo:rustc-link-search=native={o}\ncargo:rustc-link-arg-bins={o}/i.res\ncargo:rerun-if-env-changed=NADA_PAQUETE");
    let mut l = String::from("pub const ARCHIVOS: &[(&str, &[u8])] = &["); 
    if let Ok(p) = std::env::var("NADA_PAQUETE") { println!("cargo:rerun-if-changed={p}"); let mut f: Vec<_> = std::fs::read_dir(&p).unwrap().flatten().collect(); f.sort_by_key(|e| e.file_name());
        for (i, e) in f.iter().enumerate() { let mut z = flate2::write::DeflateEncoder::new(vec![], flate2::Compression::best()); z.write_all(&std::fs::read(e.path()).unwrap()).unwrap(); std::fs::write(format!("{o}/{i}.z"), z.finish().unwrap()).unwrap(); println!("cargo:rerun-if-changed={}", e.path().display()); l += &format!("({:?}, include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{i}.z\"))),", e.file_name().to_string_lossy()); } }
    std::fs::write(format!("{o}/archivos.rs"), l + "];").unwrap();
}

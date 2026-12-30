fn main() {
    let out=std::env::var("OUT_DIR").unwrap();
    std::fs::copy("../enlace/libadvapi32.a",format!("{out}/libadvapi32.a")).unwrap();
    println!("cargo:rustc-link-search=native={out}");
}

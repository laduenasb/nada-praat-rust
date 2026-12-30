//! muestras CARPETA: un objeto de muestra por clase legible, en texto, texto corto y binario; comprueba la vuelta en Rust.
use praat_melder::writefile::OutputEncoding::Utf8;
use praat_objetos::{clases::READABLE, data::*, muestra::Azar, muestras::sample, thing::*};
fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    for c in READABLE {
        for seed in 1..=3u64 {
            let Some(me) = sample(c.name, &mut Azar(seed * 7919)) else { continue };
            for kind in ["text", "short", "binary"] {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let write = |x: &dyn Data| if kind == "binary" { write_to_binary(x) } else { write_to_text(x, kind == "text", Utf8, true) };
                    let bytes = write(&*me)?;
                    std::fs::write(dir.join(format!("{}.{seed}.{kind}", c.name)), &bytes).unwrap();
                    let again = if kind == "binary" { read_from_binary(&bytes)? } else { read_from_text(&bytes)? };
                    Ok::<_, praat_melder::MelderError>(data_equal(&*me, &*again) && write(&*again)? == bytes)
                }));
                match r { Ok(Ok(true)) => {} Ok(Ok(false)) => println!("{} {seed} {kind}: cambia", c.name), Ok(Err(e)) => println!("{} {seed} {kind}: {}", c.name, e.0.replace('\n', " | ")), Err(_) => println!("{} {seed} {kind}: PÁNICO", c.name) }
            }
        }
    }
}

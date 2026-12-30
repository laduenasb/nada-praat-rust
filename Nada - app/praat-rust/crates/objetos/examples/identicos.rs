//! identicos archivo…: de cada archivo, si se lee; y si cada uno es idéntico al primero. Mismo formato que pruebas/identicos.praat.
use praat_objetos::{data::*, thing::*};
fn main() {
    let read: Vec<_> = std::env::args().skip(1).map(|a| std::panic::catch_unwind(|| read_from_file(std::path::Path::new(&a)).map_err(|e| e.0)).unwrap_or(Err("PÁNICO".into()))).collect();
    for r in &read {
        let same = match (&read[0], r) { (Ok(a), Ok(b)) => data_equal(&**a, &**b) as i32, _ => -1 };
        println!("{}\t{same}", match r { Ok(x) => x.class_info().name.to_string(), Err(_) => "ERROR".into() });
        if let Err(e) = r { eprintln!("{e}\n"); }
    }
}

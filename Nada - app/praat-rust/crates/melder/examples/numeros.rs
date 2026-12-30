//! Lee bits de f64 en hexadecimal (uno por línea) y escribe las formas de Praat.
use praat_melder::ftoa::*;
fn main() {
    let mut out = String::new();
    for line in std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap().lines() {
        let x = atof(line);
        out += &[double(x), fixed(x, 0), fixed(x, 3), fixed(x, 17), percent(x, 2), big_integer(atoi(line)), hexadecimal(atoi(line).max(0), 4)].join("\t");
        out.push('\n');
    }
    print!("{out}");
}

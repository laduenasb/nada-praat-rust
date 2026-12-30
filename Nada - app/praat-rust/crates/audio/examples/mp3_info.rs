// SPDX-License-Identifier: GPL-3.0-or-later
// Comparador del análisis de external/mp3/mp3.cpp de Erez Volk.
fn main() {
    let data = std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
    match praat_audio::check_mp3_file(&data) {
        Ok(m) => println!("{} {} {}", m.channels, m.samples(), m.frequency),
        Err(e) => { eprintln!("{e}"); std::process::exit(1); }
    }
}

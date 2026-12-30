// SPDX-License-Identifier: GPL-3.0-or-later
// Comparador para melder/melder_audiofiles.cpp, Paul Boersma, David Weenink y Erez Volk.
fn main() {
    let path = std::env::args_os().nth(1).unwrap();
    let data = std::fs::read(path).unwrap();
    if praat_audio::mp3::recognize(&data) {
        match praat_audio::read_mp3_file(&data) {
            Ok((info, channels)) => {
                println!("{} {} {}", info.channels, info.samples(), info.frequency);
                for x in channels.iter().flatten() { println!("{:016x}", x.to_bits()) }
            }
            Err(e) => { eprintln!("{e}"); std::process::exit(1) }
        }
        return;
    }
    match praat_audio::read_flac_file(&data, |s|if s.starts_with("Rewinding") { eprintln!("{s}") } else { eprintln!("Warning: {s}") }) {
        Ok(audio) => {
            println!("{} {} {}", audio.info.channels, audio.info.samples, audio.info.rate);
            for x in audio.channels.iter().flatten() { println!("{:016x}", x.to_bits()) }
        }
        Err(e) => { eprintln!("{e}");std::process::exit(1) }
    }
}


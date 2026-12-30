// SPDX-License-Identifier: GPL-3.0-or-later
//! Guarda sonidos sintéticos en MP3 con LAME traducido y escribe al lado las muestras de partida.
//! Uso: guarda_mp3 carpeta   → un .mp3 y un .f64 (canales, muestras y frecuencia en tres f64 y luego las muestras) por caso.
use praat_audio::mp3_guarda::{kSoundToMP3Encoding::*, *};
use std::f64::consts::TAU;
fn azar(s: &mut u64) -> f64 { *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; (*s >> 11) as f64 / (1u64 << 52) as f64 - 1.0 }
fn sonido(que: &str, f: f64, seg: f64, canal: usize) -> Vec<f64> {
    let n = (seg * f).round() as usize; let mut s = 0x9e3779b97f4a7c15u64 + canal as u64; let k = canal as f64;
    (0..n).map(|i| { let t = (i as f64 + 0.5) / f; match que {
        "tono" => 0.4 * (TAU * (440.0 + 110.0 * k) * t).sin(),
        "armonico" => (1..=12).filter(|h| 220.0 * (*h as f64) < f / 2.0).map(|h| 0.3 / h as f64 * (TAU * 220.0 * h as f64 * t + k).sin()).sum(),
        "ruido" => 0.2 * azar(&mut s),
        "golpes" => { let u = t % 0.25; 0.7 * (-u * 60.0).exp() * (TAU * (900.0 + 300.0 * k) * u).sin() + 0.01 * azar(&mut s) }
        "barrido" => 0.5 * (TAU * (100.0 * t + 0.5 * (f * 0.4 - 100.0) / seg * t * t)).sin(),
        _ => 0.0,   // silencio
    } }).collect()
}
fn main() {
    let dir = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap()); std::fs::create_dir_all(&dir).unwrap();
    for que in ["tono", "armonico", "ruido", "golpes", "barrido", "silencio"] { for f in [8000.0, 16000.0, 22050.0, 44100.0, 48000.0] { for canales in [1usize, 2] {
        let z: Vec<Vec<f64>> = (0..canales).map(|c| sonido(que, f, 1.3, c)).collect(); let v: Vec<&[f64]> = z.iter().map(|x| &x[..]).collect();
        let base = format!("{que}-{f}-{canales}");
        let mut b: Vec<u8> = [canales as f64, z[0].len() as f64, f].iter().flat_map(|x| x.to_le_bytes()).collect(); for x in z.iter().flatten() { b.extend_from_slice(&x.to_le_bytes()) }
        std::fs::write(dir.join(format!("{base}.f64")), b).unwrap();
        for (m, r) in [("v0", Sound_saveAsMP3File_VBR(1.0 / f, &v, 0.0)), ("v5", Sound_saveAsMP3File_VBR(1.0 / f, &v, 5.0)), ("abr", Sound_saveAsMP3File(1.0 / f, &v, ABR, 128)), ("cbr", Sound_saveAsMP3File(1.0 / f, &v, CBR, 128))] {
            match r { Ok(x) => std::fs::write(dir.join(format!("{base}-{m}.mp3")), x).unwrap(), Err(e) => println!("{base}-{m}: {e}") }
        }
    } } }
}

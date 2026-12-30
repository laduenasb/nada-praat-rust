// SPDX-License-Identifier: GPL-3.0-or-later
// Banco de prueba de FLAC__stream_encoder_process_interleaved (Josh Coalson y Xiph.Org).
use std::io::{Read, Write};

fn main() {
    let args: Vec<usize> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let (channels, rate, bps) = (args[0], args[1] as u32, args[2]);
    let mut bytes = Vec::new();
    std::io::stdin().read_to_end(&mut bytes).unwrap();
    let pcm: Vec<_> = bytes.chunks_exact(4)
        .map(|x| i32::from_le_bytes(x.try_into().unwrap())).collect();
    let output = if args[3] == 0 {
        let mut e = praat_audio::flac_encoder(channels, rate, bps).unwrap();
        for chunk in pcm.chunks(73*channels) { assert!(e.process_interleaved(chunk)); }
        e.finish().unwrap()
    } else {
        let input: Vec<Vec<_>> = (0..channels).map(|c|
            pcm[c..].iter().step_by(channels).map(|&v| v as f64/65536.0).collect()
        ).collect();
        let rows: Vec<_> = input.iter().map(Vec::as_slice).collect();
        let (data, clipped) = praat_audio::write_float_flac(&rows, rate, bps).unwrap();
        eprintln!("{clipped}");
        data
    };
    std::io::stdout().write_all(&output).unwrap();
}

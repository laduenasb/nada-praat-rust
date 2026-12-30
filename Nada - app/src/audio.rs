// Lee cualquier audio común y lo deja en mono a 16 kHz para medirlo.
use std::{fs::File, path::Path};
use symphonia::core::{audio::SampleBuffer, codecs::DecoderOptions, errors::Error, formats::FormatOptions, io::MediaSourceStream, meta::MetadataOptions, probe::Hint};
pub const SR: usize = 16000;

pub fn lee(p: &Path, hasta: Option<f64>) -> Result<Vec<f32>, String> {
    let (x, sr) = decodifica(p, hasta)?; if x.len() < sr { return Err("El audio dura menos de un segundo o está dañado.".into()) } Ok(remuestrea(&x, sr))
}
/// Mono, a la frecuencia del archivo: (muestras, frecuencia, si se cortó en `tope` segundos)
pub fn lee_original(p: &Path, tope: f64) -> Result<(Vec<f32>, usize, bool), String> {
    let (mut x, sr) = decodifica(p, Some(tope + 0.1))?; if x.len() < sr / 20 { return Err("El audio es demasiado corto o está dañado.".into()) } let m = (tope * sr as f64) as usize; let c = x.len() > m; x.truncate(m); Ok((x, sr, c))
}
fn decodifica(p: &Path, hasta: Option<f64>) -> Result<(Vec<f32>, usize), String> {
    let f = File::open(p).map_err(|_| "No encuentro ese archivo.".to_string())?;
    let mut h = Hint::new();
    if let Some(e) = p.extension().and_then(|e| e.to_str()) { h.with_extension(e); }
    let nada = |_| "Este archivo no es un audio que la app sepa leer. Prueba con MP3, WAV, FLAC, OGG o M4A.".to_string();
    let r = symphonia::default::get_probe().format(&h, MediaSourceStream::new(Box::new(f), Default::default()), &FormatOptions { enable_gapless: true, ..Default::default() }, &MetadataOptions::default()).map_err(nada)?;
    let mut fo = r.format;
    let t = fo.tracks().iter().find(|t| t.codec_params.sample_rate.is_some()).ok_or("El archivo no tiene ninguna pista de audio.")?;
    let (id, sr) = (t.id, t.codec_params.sample_rate.unwrap() as usize);
    let mut d = symphonia::default::get_codecs().make(&t.codec_params, &DecoderOptions::default()).map_err(nada)?;
    let mut x: Vec<f32> = vec![];
    let tope = hasta.map(|s| (s * sr as f64) as usize).unwrap_or(usize::MAX);
    loop {
        let p = match fo.next_packet() { Ok(p) => p, Err(_) => break };
        if p.track_id() != id { continue }
        match d.decode(&p) {
            Ok(b) => {
                let s = *b.spec(); let n = s.channels.count();
                let mut q = SampleBuffer::<f32>::new(b.capacity() as u64, s); q.copy_interleaved_ref(b);
                x.extend(q.samples().chunks(n).map(|c| c.iter().sum::<f32>() / n as f32));
            }
            Err(Error::DecodeError(_)) => continue,
            Err(_) => break,
        }
        if x.len() >= tope { break }
    }
    Ok((x, sr))
}

/// Filtro sinc con ventana de Hann, calculado por hilos.
fn remuestrea(x: &[f32], sr: usize) -> Vec<f32> {
    if sr == SR { return x.to_vec() }
    let r = sr as f64 / SR as f64; let n = (x.len() as f64 / r) as usize;
    let fc = 0.47 / r.max(1.0); let l = (14.0 / fc).ceil() as i64; // frecuencia de corte, en ciclos por muestra de entrada
    const T: usize = 512; // tabla del filtro
    let tab: Vec<f32> = (0..=(l as usize + 1) * T).map(|i| { let u = i as f64 / T as f64; let w = if u < l as f64 { 0.5 + 0.5 * (std::f64::consts::PI * u / l as f64).cos() } else { 0.0 };
        let a = 2.0 * std::f64::consts::PI * fc * u; (2.0 * fc * w * if a.abs() < 1e-9 { 1.0 } else { a.sin() / a }) as f32 }).collect();
    let mut o = vec![0f32; n]; let tr = n / hilos() + 1;
    std::thread::scope(|s| for (k, c) in o.chunks_mut(tr).enumerate() { let tab = &tab; s.spawn(move || for (j, y) in c.iter_mut().enumerate() {
        let p = (k * tr + j) as f64 * r; let a = (p.floor() as i64 - l + 1).max(0); let b = (p.floor() as i64 + l).min(x.len() as i64 - 1); let mut q = 0f32;
        for i in a..=b { q += x[i as usize] * tab[((i as f64 - p).abs() * T as f64) as usize]; } *y = q; }); });
    o
}
pub fn hilos() -> usize { std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).saturating_sub(1).clamp(1, 12) }
pub fn wav16(x: &[f32], sr: usize) -> Vec<u8> {
    let n = x.len() * 2; let mut o = Vec::with_capacity(44 + n);
    o.extend(b"RIFF"); o.extend((36 + n as u32).to_le_bytes()); o.extend(b"WAVEfmt "); o.extend(16u32.to_le_bytes()); o.extend(1u16.to_le_bytes()); o.extend(1u16.to_le_bytes());
    o.extend((sr as u32).to_le_bytes()); o.extend((sr as u32 * 2).to_le_bytes()); o.extend(2u16.to_le_bytes()); o.extend(16u16.to_le_bytes()); o.extend(b"data"); o.extend((n as u32).to_le_bytes());
    for s in x { o.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()); } o
}

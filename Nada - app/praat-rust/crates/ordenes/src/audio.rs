// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/melder_audiofiles.cpp (Paul Boersma, Erez Volk) y Sound_readFromSoundFile de fon/Sound_files.cpp: AIFF, AIFC, WAV, NeXT/Sun y NIST.
//! FLAC, MP3, Ogg y Polyphone los lee praat_audio.
use crate::{comun::*, fon::*};
use praat_interprete::Praat;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Codigo { Con8, Sin8, Entero(usize, bool), Real32(bool), Real64(bool), MuLaw, ALaw, Shorten, Polyphone }
use Codigo::*;
impl Codigo { pub fn bytes(self) -> usize { match self { Con8 | Sin8 | MuLaw | ALaw | Shorten | Polyphone => 1, Entero(n, _) => n, Real32(_) => 4, Real64(_) => 8 } } }
/// Los números de melder_audiofiles.h.
pub fn numero_de_codigo(c: Codigo) -> i32 {
    match c { Con8 => 1, Sin8 => 2, Entero(n, le) => 2 * n as i32 - 1 + le as i32, MuLaw => 9, ALaw => 10, Shorten => 11, Polyphone => 12, Real32(le) => 13 + le as i32, Real64(le) => 15 + le as i32 }
}
pub struct Audio { pub canales: i64, pub codigo: Codigo, pub frecuencia: f64, pub inicio: usize, pub muestras: i64 }
/// Lee como fread sobre el archivo entero.
struct Cur<'a> { d: &'a [u8], i: usize }
impl<'a> Cur<'a> {
    fn toma(&mut self, n: usize) -> Option<&'a [u8]> { let r = self.d.get(self.i..self.i + n); self.i = if r.is_some() { self.i + n } else { self.d.len() }; r }
    fn pide(&mut self, n: usize, error: &str) -> R<&'a [u8]> { self.toma(n).ok_or_else(|| MelderError(error.into())) }
    fn n<const N: usize>(&mut self, que: &str, bytes: &str) -> R<[u8; N]> { match self.toma(N) { Some(x) => Ok(x.try_into().unwrap()), None => throw(format!("Reached end of file while trying to read {bytes}.\n{que}")) } }
    // En x86 los de orden alto van byte a byte, y el mensaje lo dice.
    fn i16be(&mut self) -> R<i64> { Ok(i16::from_be_bytes(self.n("Signed integer not read from 2 bytes in binary file.", "two bytes")?) as i64) }
    fn i32be(&mut self) -> R<i64> { Ok(i32::from_be_bytes(self.n("Signed integer not read from 4 bytes in binary file.", "four bytes")?) as i64) }
    fn i16le(&mut self) -> R<i64> { Ok(i16::from_le_bytes(self.n("Signed integer not read from 2 bytes in binary file.", "a signed 16-bit integer")?) as i64) }
    fn u16le(&mut self) -> R<i64> { Ok(u16::from_le_bytes(self.n("Unsigned integer not read from 2 bytes in binary file.", "an unsigned 16-bit integer")?) as i64) }
    fn i32le(&mut self) -> R<i64> { Ok(i32::from_le_bytes(self.n("Signed integer not read from 4 bytes in binary file.", "a signed 32-bit integer")?) as i64) }
    fn u32le(&mut self) -> R<i64> { Ok(u32::from_le_bytes(self.n("Unsigned integer not read from 4 bytes in binary file.", "an unsigned 32-bit integer")?) as i64) }
    /// bingetr80
    fn r80(&mut self) -> R<f64> {
        let b: [u8; 10] = self.n("Floating-point number not read from 10 bytes in binary file.", "ten bytes")?;
        let e = ((b[0] as i32 & 0x7f) << 8) | b[1] as i32;
        let (h, l) = (u32::from_be_bytes([b[2], b[3], b[4], b[5]]), u32::from_be_bytes([b[6], b[7], b[8], b[9]]));
        let x = if e == 0 && h == 0 && l == 0 { 0.0 } else if e == 0x7fff { undefined } else { let e = e - 16383; h as f64 * 2f64.powi(e - 31) + l as f64 * 2f64.powi(e - 63) };
        Ok(if b[0] & 0x80 != 0 { -x } else { x })
    }
    fn salta(&mut self, desde: i64, n: i64, error: impl Fn(i64) -> String) -> R<()> {
        let quedan = (self.d.len() - self.i) as i64; let pide = (n - desde + 1).max(0);
        if pide > quedan { return throw(error(desde + quedan)) } self.i += pide as usize; Ok(())
    }
}
fn entero(bits: i64, le: bool, ocho: Codigo) -> Codigo { if bits > 24 { Entero(4, le) } else if bits > 16 { Entero(3, le) } else if bits > 8 { Entero(2, le) } else { ocho } }
fn aiff(d: &[u8]) -> R<Audio> {
    let f = &mut Cur { d, i: 0 };
    let corto = "File too small: ";
    if f.pide(4, &format!("{corto}no FORM statement."))? != b"FORM" { return throw("Not an AIFF or AIFC file (FORM statement expected).") }
    f.pide(4, &format!("{corto}no size of FORM chunk."))?;
    let q = f.pide(4, &format!("{corto}no file type info (expected AIFF or AIFC)."))?;
    if q != b"AIFF" && q != b"AIFC" { return throw("Not an AIFF or AIFC file (wrong file type info).") }
    let (mut comun, mut datos) = (None, None);
    while let Some(id) = f.toma(4) {
        let mut n = f.i32be()?; if n & 1 != 0 { n += 1 }
        // Un error de «soundeditor», de SGI.
        if id == b"NONE" && (n as i32 == i32::from_be_bytes([14, b'n', b'o', b't']) || n as i32 == i32::from_be_bytes([b't', b'o', b'n', 14])) { f.toma(12); continue }
        if id == b"COMM" {
            let canales = f.i16be()?; if canales <= 0 { return throw(format!("Too few sound channels ({canales}).")) }
            let muestras = f.i32be()?; if muestras <= 0 { return throw(format!("Too few samples {muestras}).")) }
            let bits = f.i16be()?; if bits > 32 { return throw(format!("Too many bits per sample ({bits}; the maximum is 32).")) }
            let mut codigo = entero(bits, false, Con8);
            let frecuencia = f.r80()?; if !(frecuencia > 0.0) { return throw(format!("Wrong sampling frequency ({} Hz).", d_(frecuencia))) }
            if q == b"AIFC" {
                let c = f.pide(4, &format!("{corto}no compression info."))?;
                if c != b"NONE" && c != b"sowt" { return throw(format!("Cannot read compressed AIFC files (compression type {}).", String::from_utf8_lossy(c))) }
                if c == b"sowt" { codigo = entero(bits, true, Con8) }
                f.salta(23, n, |i| format!("{corto}expected chunk of {n} bytes, but found {}.", i + 22))?;
            }
            comun = Some((canales, codigo, frecuencia, muestras));
        } else if id == b"SSND" { datos = Some(f.i + 8); if comun.is_some() { break } }
        else { f.salta(1, n, |i| format!("{corto}expected {n} bytes, but found {i}."))? }
    }
    let Some((canales, codigo, frecuencia, muestras)) = comun else { return throw("Found no Common Chunk.") };
    let Some(inicio) = datos else { return throw("Found no Data Chunk.") };
    Ok(Audio { canales, codigo, frecuencia, inicio, muestras })
}
fn wav(d: &[u8]) -> R<Audio> {
    let f = &mut Cur { d, i: 0 };
    let corto = "File too small: ";
    if f.pide(4, &format!("{corto}no RIFF statement."))? != b"RIFF" { return throw("Not a WAV file (RIFF statement expected).") }
    f.pide(4, &format!("{corto}no size of RIFF chunk."))?;
    let q = f.pide(4, &format!("{corto}no file type info (expected WAVE statement)."))?;
    if q != b"WAVE" && q != b"CDDA" { return throw("Not a WAVE or CD audio file (wrong file type info).") }
    let (mut forma, mut datos, mut bits) = (None, None, 0);
    let codigo = |que: i64, bits: i64| -> R<Codigo> { Ok(match que { 1 => entero(bits, true, Sin8), 3 => if bits == 64 { Real64(true) } else { Real32(true) }, 6 => ALaw, 7 => MuLaw,
        0x11 => return throw("Cannot read lossy compressed audio files (this one is DVI ADPCM).\nPlease use uncompressed audio files. If you must open this file,\nplease use an audio converter program to convert it first to normal (PCM) WAV format\n(Praat may have difficulty analysing the poor recording, though)."),
        _ => return throw(format!("Unsupported Windows audio encoding {que}.")) }) };
    while let Some(id) = f.toma(4) {
        let mut n = f.u32le()?;
        if id == b"fmt " {
            let que = f.u16le()?;
            let canales = f.i16le()?; if canales < 1 { return throw(format!("Too few sound channels ({canales}).")) }
            let frecuencia = f.i32le()? as f64; if frecuencia <= 0.0 { return throw(format!("Wrong sampling frequency ({} Hz).", d_(frecuencia))) }
            f.i32le()?; f.i16le()?;
            bits = f.i16le()?; if bits == 0 { bits = 16 }
            if bits < 4 { return throw(format!("Too few bits per sample ({bits}; the minimum is 4).")) }
            if bits > 64 { return throw(format!("Too many bits per sample ({bits}; the maximum is 64).")) }
            if que == 0xfffe {
                if n < 40 { return throw("Not enough format data in extensible WAV format") }
                f.i16le()?; f.i16le()?; f.i32le()?;
                forma = Some((canales, codigo(f.u16le()?, bits)?, frecuencia));
                f.pide(14, &format!("{corto}no SubFormat data."))?; continue;
            }
            forma = Some((canales, codigo(que, bits)?, frecuencia));
            if n & 1 != 0 { n += 1 }
            f.salta(17, n, |i| format!("{corto}expected {n} bytes in fmt chunk, but found {i}."))?;
        } else if id == b"data" {
            if n > u32::MAX as i64 - 100 { n = (d.len() - f.i) as i64 }
            datos = Some((f.i, n));
            if forma.is_some() { break }   // En Praat, sin «fmt» delante no salta los datos: los toma por trozos.
        } else { if n & 1 != 0 { n += 1 } f.salta(1, n, |i| format!("{corto}expected {n} bytes, but found {i}."))? }
    }
    let Some((canales, codigo, frecuencia)) = forma else { return throw("Found no Format Chunk.") };
    let Some((inicio, n)) = datos else { return throw("Found no Data Chunk.") };
    Ok(Audio { canales, codigo, frecuencia, inicio, muestras: n / canales / ((bits + 7) / 8) })
}
fn sun(d: &[u8]) -> R<Audio> {
    let f = &mut Cur { d, i: 4 };
    let inicio = f.i32be()?; if !(24..=320).contains(&inicio) { return throw(format!("Cannot read header of audio file. Length {inicio}.")) }
    let mut n = f.i32be()?; if n <= 0 { n = d.len() as i64 - inicio }
    let q = f.i32be()?;
    let codigo = match q { 1 => MuLaw, 2 => Con8, 3 => Entero(2, false), 27 => ALaw, _ => return throw(format!("Cannot translate audio file encoding {q}.")) };
    let frecuencia = f.i32be()? as f64; if frecuencia <= 0.0 { return throw(format!("Impossible sampling frequency {} Hz.", d_(frecuencia))) }
    let canales = f.i32be()?; if canales < 1 { return throw(format!("Wrong number of channels in audio file ({canales}).")) }
    Ok(Audio { canales, codigo, frecuencia, inicio: inicio as usize, muestras: n / codigo.bytes() as i64 / canales })
}
fn nist(d: &[u8]) -> R<Audio> {
    if d.len() < 1024 { return throw("Cannot read NISTheader.") }
    let h = if d[7..].starts_with(b"\n   1024") { &d[..1024] } else if d[7..].starts_with(b"\n   2048") { if d.len() < 2048 { return throw("Cannot read longer NISTheader.") } &d[..2048] } else { return throw("Incomplete or too long NISTheader.") };
    // atol (header + 9)
    let inicio = h[9..].iter().skip_while(|b| b.is_ascii_whitespace()).take_while(|b| b.is_ascii_digit()).fold(0usize, |n, b| n.saturating_mul(10).saturating_add((b - b'0') as usize));
    let h = String::from_utf8_lossy(h).split('\0').next().unwrap_or("").to_string();
    // nistGetValue: (número, texto)
    let valor = |que: &str| -> Option<((f64, bool), String)> { let mut p = h[h.find(que)?..].split_whitespace(); p.next()?; let t = p.next()?; let v = p.next()?.to_string(); if t == "-i" || t == "-r" { Some(((Melder_atof(&v), false), v)) } else if t.starts_with("-s") { Some(((0.0, true), v)) } else { None } };
    // Praat reutiliza rval: un campo «-s» lo deja con el valor del campo anterior.
    let mut rval = 0.0;
    let mut num = |que: &str| valor(que).map(|(x, _)| { if !x.1 { rval = x.0 } rval });
    let muestras = num("sample_count").filter(|x| *x >= 1.0); let Some(muestras) = muestras else { return throw("Incorrect number of samples in NIST file.") };
    let Some(bytes) = num("sample_n_bytes").filter(|x| (1.0..=2.0).contains(x)) else { return throw("Incorrect number of bytes per sample (should be 1 or 2).") };
    let Some(canales) = num("channel_count").filter(|x| *x >= 1.0) else { return throw("Incorrect number of channels.") };
    // sample_rate se escribe directamente en la frecuencia: con «-s» queda sin valor.
    let frecuencia = valor("sample_rate").map_or(0.0, |x| (x.0).0); if !(frecuencia >= 1.0) { return throw(format!("Incorrect sampling frequency {} Hz.", d_(frecuencia))) }
    let mut codigo = Entero(2, valor("sample_byte_format").is_some_and(|x| x.1 == "01"));
    if Melder_iround(bytes)? == 1 { codigo = Con8 }
    if let Some((_, v)) = valor("sample_coding") {
        if v.starts_with("ulaw") { codigo = MuLaw }
        else if v.contains("embedded-shorten-v") { return if valor("database_id").is_some_and(|x| x.1 == "POLYPHONE-NL") { Ok(Audio { canales: Melder_iround(canales)?, codigo: Polyphone, frecuencia, inicio, muestras: Melder_iround(muestras)? }) } else { Ok(Audio { canales: Melder_iround(canales)?, codigo: Shorten, frecuencia, inicio, muestras: Melder_iround(muestras)? }) } }
        else if v.starts_with("alaw") { codigo = ALaw }
    }
    Ok(Audio { canales: Melder_iround(canales)?, codigo, frecuencia, inicio, muestras: Melder_iround(muestras)? })
}
fn d_(x: f64) -> String { d(x) }
fn mp3(d: &[u8]) -> bool { d.len() >= 16 && praat_audio::mp3::recognize(d) }
/// MelderFile_checkSoundFile
pub fn comprueba(d: &[u8]) -> R<Option<Audio>> {
    if d.len() < 16 { return Ok(None) }
    if d.starts_with(b"FORM") && (&d[8..12] == b"AIFF" || &d[8..12] == b"AIFC") { return aiff(d).map(Some) }
    if d.starts_with(b"RIFF") && (&d[8..12] == b"WAVE" || &d[8..12] == b"CDDA") { return wav(d).map(Some) }
    if d.starts_with(b".snd") { return sun(d).map(Some) }
    if d.starts_with(b"NIST_1A") { return nist(d).map(Some) }
    Ok(None)
}
/// Melder_readAudioToFloat
pub fn lee(archivo: &str, a: &Audio, d: &[u8], z: &mut MAT) {
    let n = a.codigo.bytes(); let nc = a.canales as usize; let nm = a.muestras as usize;
    let d = d.get(a.inicio..).unwrap_or(&[]);
    // Con más canales de los que caben en un número de 8 bytes, Praat pasa los enteros por 32 bits; el resultado es el mismo.
    let sitio = |i: usize| { let b = &d[i * n..(i + 1) * n]; match a.codigo {
        Con8 => b[0] as i8 as f64 * (1.0 / 128.0), Sin8 => fma(b[0] as f64, 1.0 / 128.0, -1.0), MuLaw => ULAW[b[0] as usize] as f64 * (1.0 / 32768.0), ALaw => ALAW[b[0] as usize] as f64 * (1.0 / 32768.0),
        Entero(k, le) => { let mut q = [0u8; 4]; for j in 0..k { q[j] = if le { b[k - 1 - j] } else { b[j] } } i32::from_be_bytes(q) as f64 * (1.0 / 32768.0 / 65536.0) }
        Real32(true) => f32::from_le_bytes(b.try_into().unwrap()) as f64, Real32(false) => f32::from_be_bytes(b.try_into().unwrap()) as f64,
        Real64(true) => f64::from_le_bytes(b.try_into().unwrap()), Real64(false) => f64::from_be_bytes(b.try_into().unwrap()), Shorten | Polyphone => unreachable!() } };
    let hay = (d.len() / n).min(nc * nm);
    for i in 0..hay { z[(i % nc + 1, i / nc + 1)] = sitio(i) }
    // Praat lee de un golpe los enteros de 16 a 32 bits: si el archivo se corta a mitad de una muestra, cuenta con los bytes que hay.
    if let Entero(k, le) = a.codigo { if hay < nc * nm && d.len() > hay * k {
        let mut b = [0u8; 4]; b[..d.len() - hay * k].copy_from_slice(&d[hay * k..]);
        let mut q = [0u8; 4]; for j in 0..k { q[j] = if le { b[k - 1 - j] } else { b[j] } }
        z[(hay % nc + 1, hay / nc + 1)] = i32::from_be_bytes(q) as f64 * (1.0 / 32768.0 / 65536.0);
    } }
    if hay < nc * nm {
        let tipo = match a.codigo { Con8 => "8-bit signed", Sin8 => "8-bit unsigned", Real32(_) => "32-bit floating point", Real64(_) => "64-bit floating point", MuLaw => "8-bit μ-law", ALaw => "8-bit A-law", Shorten | Polyphone => unreachable!(),
            Entero(k, _) => { Melder_warning(&format!("File too small ({nc}-channel {}-bit).\nMissing samples were set to zero.", k * 8)); return } };
        Melder_warning(&format!("File “{archivo}” too small ({nc}-channel {tipo}).\nMissing samples were set to zero."));
    }
}
fn de_canales(z: &[Vec<f64>], frecuencia: f64) -> R<Sound> {
    let mut me = Sound_createSimple(z.len() as i64, z[0].len() as f64 / frecuencia, frecuencia)?;
    for (i, x) in z.iter().enumerate() { me.z.row_mut(i + 1).copy_from_slice(x) }
    Ok(me)
}
/// oggFileRecognizer (dwtools/praat_David_init.cpp) y Sound_readFromOgg...File (dwtools/Sound_extensions.cpp), David Weenink.
pub fn oggFileRecognizer(_: &mut crate::contexto::Ctx, f: &str, d: &[u8]) -> R<Option<Box<dyn Data>>> {
    use praat_algoritmos::fon::{Sound_create, Sound_resample};
    let crea = |z: &[Vec<f64>], hz: f64| { let (n, dx) = (z[0].len(), 1.0 / hz); let mut me = Sound_create(z.len() as i64, 0.0, n as f64 * dx, n as i64, dx, 0.5 * dx); for (i, x) in z.iter().enumerate() { me.z.row_mut(i + 1).copy_from_slice(x) } me };
    Ok(match praat_audio::recognize_ogg(d) {
        None => None,
        Some(praat_audio::OggCodec::Opus) => Some(Box::new((|| {
            let (a, z) = praat_audio::read_opus_48000(d)?;
            let (me, hz) = (crea(&z, 48000.0), a.sound_dimensions().2);
            if hz == 48000 { Ok(me) } else { Sound_resample(&me, hz as f64, 50) }
        })().context(|| format!("Sound not read from Ogg Opus file “{f}”."))?)),
        Some(praat_audio::OggCodec::Vorbis) => Some(Box::new((|| { let (i, z) = praat_audio::read_vorbis_file(d, |x| eprintln!("{x}"))?; Ok(crea(&z, i.rate as f64)) })().context(|| format!("Sound not read from Ogg Vorbis file “{f}”."))?)),
    })
}
pub fn Sound_readFromSoundFile(p_: &Praat, archivo: &str, d: &[u8]) -> R<Sound> {
    (|| {
        if d.len() >= 16 && d.starts_with(b"fLaC") {
            let a = praat_audio::read_flac_file(d, |x| p_.Melder_warning(&x))?;
            return de_canales(&a.channels, a.info.rate as f64);
        }
        if mp3(d) { let (i, z) = praat_audio::read_mp3_file(d)?; return de_canales(&z, i.frequency as f64) }
        let Some(a) = comprueba(d)? else { return throw("Not an audio file.") };
        if a.muestras < 1 { return throw("Audio file contains 0 samples.") }
        let mut me = Sound_createSimple(a.canales, a.muestras as f64 / a.frecuencia, a.frecuencia)?;
        if a.codigo == Shorten { return throw("Cannot unshorten. Write to paul.boersma@uva.nl for more information.") }
        if a.codigo == Polyphone {
            let x = praat_audio::read_polyphone_file(d.get(a.inicio..).unwrap_or(&[]), a.canales as usize, a.muestras as usize)?;
            for (z, x) in me.z.cells.iter_mut().zip(x) { *z = x }
            return Ok(me)
        }
        lee(archivo, &a, d, &mut me.z);
        Ok(me)
    })().context(|| format!("Sound not read from sound file “{archivo}”."))
}
pub static ULAW: [i16; 256] = [-32124, -31100, -30076, -29052, -28028, -27004, -25980, -24956, -23932, -22908, -21884, -20860, -19836, -18812, -17788, -16764, -15996, -15484, -14972, -14460, -13948, -13436, -12924, -12412, -11900, -11388, -10876, -10364, -9852, -9340, -8828, -8316, -7932, -7676, -7420, -7164, -6908, -6652, -6396, -6140, -5884, -5628, -5372, -5116, -4860, -4604, -4348, -4092, -3900, -3772, -3644, -3516, -3388, -3260, -3132, -3004, -2876, -2748, -2620, -2492, -2364, -2236, -2108, -1980, -1884, -1820, -1756, -1692, -1628, -1564, -1500, -1436, -1372, -1308, -1244, -1180, -1116, -1052, -988, -924, -876, -844, -812, -780, -748, -716, -684, -652, -620, -588, -556, -524, -492, -460, -428, -396, -372, -356, -340, -324, -308, -292, -276, -260, -244, -228, -212, -196, -180, -164, -148, -132, -120, -112, -104, -96, -88, -80, -72, -64, -56, -48, -40, -32, -24, -16, -8, 0, 32124, 31100, 30076, 29052, 28028, 27004, 25980, 24956, 23932, 22908, 21884, 20860, 19836, 18812, 17788, 16764, 15996, 15484, 14972, 14460, 13948, 13436, 12924, 12412, 11900, 11388, 10876, 10364, 9852, 9340, 8828, 8316, 7932, 7676, 7420, 7164, 6908, 6652, 6396, 6140, 5884, 5628, 5372, 5116, 4860, 4604, 4348, 4092, 3900, 3772, 3644, 3516, 3388, 3260, 3132, 3004, 2876, 2748, 2620, 2492, 2364, 2236, 2108, 1980, 1884, 1820, 1756, 1692, 1628, 1564, 1500, 1436, 1372, 1308, 1244, 1180, 1116, 1052, 988, 924, 876, 844, 812, 780, 748, 716, 684, 652, 620, 588, 556, 524, 492, 460, 428, 396, 372, 356, 340, 324, 308, 292, 276, 260, 244, 228, 212, 196, 180, 164, 148, 132, 120, 112, 104, 96, 88, 80, 72, 64, 56, 48, 40, 32, 24, 16, 8, 0];
pub static ALAW: [i16; 256] = [-5504, -5248, -6016, -5760, -4480, -4224, -4992, -4736, -7552, -7296, -8064, -7808, -6528, -6272, -7040, -6784, -2752, -2624, -3008, -2880, -2240, -2112, -2496, -2368, -3776, -3648, -4032, -3904, -3264, -3136, -3520, -3392, -22016, -20992, -24064, -23040, -17920, -16896, -19968, -18944, -30208, -29184, -32256, -31232, -26112, -25088, -28160, -27136, -11008, -10496, -12032, -11520, -8960, -8448, -9984, -9472, -15104, -14592, -16128, -15616, -13056, -12544, -14080, -13568, -344, -328, -376, -360, -280, -264, -312, -296, -472, -456, -504, -488, -408, -392, -440, -424, -88, -72, -120, -104, -24, -8, -56, -40, -216, -200, -248, -232, -152, -136, -184, -168, -1376, -1312, -1504, -1440, -1120, -1056, -1248, -1184, -1888, -1824, -2016, -1952, -1632, -1568, -1760, -1696, -688, -656, -752, -720, -560, -528, -624, -592, -944, -912, -1008, -976, -816, -784, -880, -848, 5504, 5248, 6016, 5760, 4480, 4224, 4992, 4736, 7552, 7296, 8064, 7808, 6528, 6272, 7040, 6784, 2752, 2624, 3008, 2880, 2240, 2112, 2496, 2368, 3776, 3648, 4032, 3904, 3264, 3136, 3520, 3392, 22016, 20992, 24064, 23040, 17920, 16896, 19968, 18944, 30208, 29184, 32256, 31232, 26112, 25088, 28160, 27136, 11008, 10496, 12032, 11520, 8960, 8448, 9984, 9472, 15104, 14592, 16128, 15616, 13056, 12544, 14080, 13568, 344, 328, 376, 360, 280, 264, 312, 296, 472, 456, 504, 488, 408, 392, 440, 424, 88, 72, 120, 104, 24, 8, 56, 40, 216, 200, 248, 232, 152, 136, 184, 168, 1376, 1312, 1504, 1440, 1120, 1056, 1248, 1184, 1888, 1824, 2016, 1952, 1632, 1568, 1760, 1696, 688, 656, 752, 720, 560, 528, 624, 592, 944, 912, 1008, 976, 816, 784, 880, 848];
/// fon/Matrix.cpp, Paul Boersma. Los registros AP van por columnas.
pub fn Matrix_readAP(data: &[u8]) -> R<Matrix> {
    let mut r = Cur { d: data, i: 0 };
    let mut h = [0; 256];
    for x in &mut h { *x = r.i16le()?; }
    let (nx, ny, fs) = (h[34], h[35], h[100]);
    Melder_casual(&format!("Sampling frequency {fs}"));
    if nx < 0 || ny < 1 { return throw("Invalid AP matrix dimensions.") }
    let mut m = Matrix_create(0.0, nx as f64, nx, 1.0, 0.5, 0.0, ny as f64, ny, 1.0, 0.5)?;
    Melder_casual(&format!("... Loading {nx} frames of {ny} words each ..."));
    for i in 1..=nx as usize {
        for j in 1..=ny as usize { m.z[(j, i)] = r.i16le()? as f64; }
        if m.z[(1, i)] != 0.0 { m.z[(1, i)] = -(fs as f64) / m.z[(1, i)]; }
    }
    Ok(m)
}

/// fon/praat_Sound.cpp (sesamFileRecognizer, bellLabsFileRecognizer, kayFileRecognizer), Paul Boersma y David Weenink.
pub fn especial(_: &mut crate::contexto::Ctx, f: &str, data: &[u8]) -> R<Option<Box<dyn Data>>> {
    let da = |x: R<Sound>, tipo: &str| -> R<Option<Box<dyn Data>>> { Ok(Some(Box::new(x.context(|| format!("Sound not read from {tipo} file \u{201c}{f}\u{201d}."))?))) };
    // Melder_endsWith_caseAware no distingue mayúsculas.
    if data.len() >= 512 && f.to_lowercase().ends_with(".sdf") { return da(Sound_readFromSesamFile(data), "Sesam") }
    if data.len() >= 16 && data.starts_with(b"SIG\n") { return da(Sound_readFromBellLabsFile(data), "Bell Labs sound") }
    if data.len() > 12 && data.starts_with(b"FORMDS16") { return Sound_readFromAnyKayFile(data, f).map(Some) }
    Ok(None)
}
/// fon/Sound_files.cpp
const readError: &str = "Error reading bytes from file.";
/// Sound_readFromAnyKayFile: HEDR o HDR8 dan un Sound y NHDR (nasalidad), una Collection.
fn Sound_readFromAnyKayFile(data: &[u8], f: &str) -> R<Box<dyn Data>> {
    (|| -> R<Box<dyn Data>> {
        let mut r = Cur { d: data, i: 0 };
        if r.pide(8, readError)? != b"FORMDS16" { return throw("Not a KAY DS-16 file.") }
        r.pide(4, readError)?;
        match r.pide(4, readError)? {
            b"HEDR" | b"HDR8" => Ok(Box::new(Sound_readFromKayFile(data)?) as Box<dyn Data>),
            b"NHDR" => Ok(Box::new(Sounds_readFromKayNasalityFile(data)?) as Box<dyn Data>),
            _ => throw("Missing HEDR or HDR8 or NHDR chunk. Please report to paul.boersma@uva.nl."),
        }
    })().context(|| format!("Sound not read from Kay file \u{201c}{f}\u{201d}."))
}
fn Sounds_readFromKayNasalityFile(data: &[u8]) -> R<praat_objetos::thing::Collection> {
    const REPORT: &str = "Please report to paul.boersma@uva.nl.";
    let mut r = Cur { d: data, i: 16 };
    let size = (r.u32le()? + 1) & !1;
    if size != 100 { return throw(format!("Unknown chunk size {size}. {REPORT}")) }
    r.pide(20, readError)?;
    let (a, b) = (r.i16le()?, r.i16le()?);
    let mut nc: i64 = if a == -1 || b == -1 { 1 } else { 2 };
    for _ in 3..=8 { if r.i16le()? != -1 { nc += 1 } }
    if nc < 2 { return throw(format!("Expecting at least two channels (nasal and oral) instead of {nc}. {REPORT}")) }
    if nc > 3 { return throw(format!("Expecting at most three channels (nasal, oral and nasalance) instead of {nc}. {REPORT}")) }
    let mut fs = [0.0; 9];
    for x in &mut fs[1..] { *x = r.u32le()? as f64 }
    if fs[2] != fs[1] { return throw(format!("Expecting equal sampling frequencies for channels 1 (nasal) and 2 (oral), but found differing sampling frequencies ({} and {} Hz, respectively). {REPORT}", d(fs[1]), d(fs[2]))) }
    for c in nc as usize + 1..=8 { if fs[c] != 0.0 { return throw(format!("Sampling frequency of non-existent channel {c} should be 0 but is {} Hz. {REPORT}", d(fs[c]))) } }
    let mut n = [0i64; 9];
    for x in &mut n[1..] { *x = r.u32le()? }
    if n[2] != n[1] { return throw(format!("Expecting equal numbers of samples in channels 1 (nasal) and 2 (oral), but found differing numbers of samples ({} and {}, respectively). {REPORT}", n[1], n[2])) }
    for c in nc as usize + 1..=8 { if n[c] != 0 { return throw(format!("Sample count of non-existent channel {c} should be 0 but is {}. {REPORT}", n[c])) } }
    let mut me = praat_objetos::thing::Collection::default();
    for c in 1..=nc as usize {
        Kay_buscaSD(&mut r)?;
        r.u32le()?;
        let mut you = Sound_createSimple(1, n[c] as f64 / fs[c], fs[c])?;
        // Los canales que no tienen las muestras del primero (la nasalancia) van en centésimas.
        let divisor = if n[c] == n[1] { 32768.0 } else { 100.0 };
        for i in 1..=n[c] as usize { you.z[(1, i)] = r.i16le()? as f64 / divisor }
        you.thing_mut().name = Some(match c { 1 => "_nasal", 2 => "_oral", _ => "_nasalance" }.into());
        me.items.push(Box::new(you));
    }
    Ok(me)
}
/// Los trozos que hay delante de un «SD», que se saltan.
fn Kay_buscaSD(r: &mut Cur) -> R<()> {
    loop {
        let id = r.pide(4, readError)?;
        if id.starts_with(b"SD") { return Ok(()) }
        let k = (r.u32le()? + 1) & !1;
        Melder_casual(&format!("Chunk {} {} {} {} {k}", id[0] as i8, id[1] as i8, id[2] as i8, id[3] as i8));
        // fseek más allá del final: el error sale en la lectura siguiente.
        r.i = r.i.saturating_add(k as usize).min(r.d.len());
    }
}
fn Sound_readFromSesamFile(data: &[u8]) -> R<Sound> {
    let mut r = Cur { d: data, i: 0 };
    let mut h = [0; 129];
    for x in &mut h[1..] { *x = r.i32le()?; }
    let (mut fs, mut n) = (h[126], h[127]);
    if fs == 0 || n == 0 {
        fs = h[62];
        n = ((h[6] as i32) << 8).wrapping_sub(h[68] as i32) as i64;
    }
    if !(1..=1000000000).contains(&n) || !(10..=100000000).contains(&fs) { return throw("Not a correct SESAM or LVS file.") }
    if n > ((data.len() - r.i) / 2) as i64 { r.i = data.len(); r.i16le()?; }
    let mut m = Sound_createSimple(1, n as f64 / fs as f64, fs as f64)?;
    for x in &mut m.z.cells { *x = r.i16le()? as f64 / 2048.0; }
    Ok(m)
}
fn Sound_readFromBellLabsFile(data: &[u8]) -> R<Sound> {
    let Some(fin) = data[4..16].iter().position(|&x| x == b'\n') else { return throw("Second line missing or too long.") };
    let atol = |s: &str| {
        let s = s.trim_start();
        let n = s.trim_start_matches(['+', '-']).bytes().take_while(u8::is_ascii_digit).count();
        s[..n + usize::from(s.starts_with(['+', '-']))].parse::<i64>().unwrap_or(0)
    };
    let len = atol(&String::from_utf8_lossy(&data[4..4 + fin]));
    if len <= 0 { return throw("Wrong header-length info.") }
    let mut r = Cur { d: data, i: fin + 5 };
    let h = String::from_utf8_lossy(r.pide(len as usize, "Header too short.")?);
    let h = h.split('\0').next().unwrap();
    let mut n = h.rsplit_once("samples ").map_or(0, |(_, s)| atol(s));
    if n < 1 { n = ((data.len() - r.i) / 2) as i64; }
    if n < 1 { return throw("No samples found.") }
    let mut fs = h.rsplit_once("frequency ").and_then(|(_, s)| s.split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(0.0);
    if fs <= 0.0 { fs = 16000.0; }
    if n > ((data.len() - r.i) / 2) as i64 { r.i = data.len(); r.i16be()?; }
    let mut m = Sound_createSimple(1, n as f64 / fs, fs)?;
    for x in &mut m.z.cells { *x = r.i16be()? as f64 / 32768.0; }
    Ok(m)
}
fn Sound_readFromKayFile(data: &[u8]) -> R<Sound> {
    let mut r = Cur { d: data, i: 16 };
    let size = (r.u32le()? + 1) & !1;
    if size != 32 && size != 44 { return throw(format!("Unknown chunk size {size}. Please report to paul.boersma@uva.nl.")) }
    r.pide(20, readError)?;
    let (fs, n) = (r.u32le()? as f64, r.u32le()?);
    if fs <= 0.0 || fs > 1e7 || n >= 1000000000 { return throw("Not a correct Kay file.") }
    let (a, b) = (r.i16le()?, r.i16le()?);
    let mut nc = if a == -1 || b == -1 { 1 } else { 2 };
    if size == 44 { for _ in 3..=8 { if r.i16le()? != -1 { nc += 1; } } }
    let mut m = Sound_createSimple(nc, n as f64 / fs, fs)?;
    for c in 1..=nc as usize {
        Kay_buscaSD(&mut r)?;
        let size = r.u32le()?;
        let residual = size - n * 2;
        if residual == -2 || residual == 2 {
            let local = n + residual / 2;
            if c == 1 { m = Sound_extractPart(&m, 0.0, local as f64 / fs, kSound_windowShape::RECTANGULAR, 1.0, true)?; }
            else if m.nx != local { return throw("Not all channels have the same numbers of samples.") }
        } else if residual != 0 {
            return throw(format!("Incomplete SD chunk: attested size {size} bytes, announced size {} bytes. Please report to paul.boersma@uva.nl.", n * 2))
        }
        if size / 2 > m.nx { return throw("Not all channels have the same numbers of samples.") }
        for i in 1..=(size / 2) as usize { m.z[(c, i)] = r.i16le()? as f64 / 32768.0; }
    }
    Ok(m)
}

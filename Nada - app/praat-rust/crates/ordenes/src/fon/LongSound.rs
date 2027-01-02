// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/LongSound.cpp (Paul Boersma, David Weenink, Erez Volk) y dwtools/LongSound_extensions.cpp (David Weenink). Falta LongSound_playPart, que espera a MelderAudio.
//! El archivo se proyecta en memoria en vez de leerlo a trozos: no ocupa RAM y los lectores de crate::audio valen tal cual.
use super::*;
use crate::{audio::{self, numero_de_codigo, Codigo}, guarda::{cabecera, cierre, Escritor, Tipo}};
use praat_audio::{flac, mp3};
use praat_objetos::longsound::LongSound;
use std::{cell::Cell, fs::File, rc::Rc};

/// LongSound::v1_copy abre otra vez el archivo, así que avisa otra vez.
pub fn aviso_de_copia(me: &LongSound) { if me.audioFileType == Tipo::MP3 { avisa_de_mp3() } }
fn avisa_de_mp3() { Melder_warning("Time measurements in MP3 files can be off by several tens of milliseconds. Please convert to WAV file if you need time precision or annotation.") }

const minimumBufferDuration: i64 = 10;   // seconds
const defaultBufferDuration: i64 = 600;   // seconds
const maximumBufferDuration: i64 = 10000;   // seconds
thread_local! { static prefs_bufferLength: Cell<i64> = const { Cell::new(defaultBufferDuration) }; }
pub fn LongSound_getBufferSizePref_seconds() -> i64 { prefs_bufferLength.get() }
pub fn LongSound_setBufferSizePref_seconds(size: i64) { prefs_bufferLength.set(size.clamp(minimumBufferDuration, maximumBufferDuration)) }

/// Un archivo abierto solo para leer y visto como memoria.
struct Mapa { #[cfg(windows)] p: *const u8, #[cfg(windows)] n: usize, #[cfg(windows)] _f: File, #[cfg(not(windows))] d: Vec<u8> }
#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn CreateFileMappingW(f: *mut core::ffi::c_void, a: *const core::ffi::c_void, p: u32, alto: u32, bajo: u32, n: *const u16) -> *mut core::ffi::c_void;
    fn MapViewOfFile(m: *mut core::ffi::c_void, a: u32, alto: u32, bajo: u32, n: usize) -> *const u8;
    fn UnmapViewOfFile(p: *const u8) -> i32;
    fn CloseHandle(h: *mut core::ffi::c_void) -> i32;
}
impl Mapa {
    #[cfg(windows)]
    fn abre(f: &str) -> std::io::Result<Mapa> {
        use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
        let a = std::fs::OpenOptions::new().read(true).share_mode(3).open(praat_interprete::anfitrion::en_disco(f))?;   // como fopen: se puede leer y escribir, no borrar
        let n = a.metadata()?.len() as usize;
        if n == 0 { return Ok(Mapa { p: std::ptr::null(), n, _f: a }) }
        // SAFETY: el archivo sigue abierto mientras vive la vista, y Windows no deja acortar un archivo proyectado.
        unsafe {
            let m = CreateFileMappingW(a.as_raw_handle() as _, std::ptr::null(), 2, 0, 0, std::ptr::null());   // PAGE_READONLY
            if m.is_null() { return Err(std::io::Error::last_os_error()) }
            let p = MapViewOfFile(m, 4, 0, 0, 0);   // FILE_MAP_READ
            let e = std::io::Error::last_os_error();
            CloseHandle(m);
            if p.is_null() { Err(e) } else { Ok(Mapa { p, n, _f: a }) }
        }
    }
    #[cfg(not(windows))]
    fn abre(f: &str) -> std::io::Result<Mapa> { Ok(Mapa { d: std::fs::read(praat_interprete::anfitrion::en_disco(f))? }) }
    #[cfg(windows)]
    // SAFETY: p apunta a n bytes proyectados hasta que se suelta el Mapa.
    fn bytes(&self) -> &[u8] { if self.n == 0 { &[] } else { unsafe { std::slice::from_raw_parts(self.p, self.n) } } }
    #[cfg(not(windows))]
    fn bytes(&self) -> &[u8] { &self.d }
}
#[cfg(windows)]
impl Drop for Mapa { fn drop(&mut self) { if self.n > 0 { unsafe { UnmapViewOfFile(self.p); } } } }
enum Que { Crudo(Codigo), Flac(Vec<(u64, usize)>), Mp3(mp3::Mp3File) }
/// f, flacDecoder y mp3f.
struct Archivo { mapa: Mapa, que: Que }
fn archivo(me: &LongSound) -> Rc<Archivo> { me.f.clone().and_then(|f| f.downcast().ok()).expect("LongSound sin archivo") }

pub fn info_LongSound(me: &LongSound) {
    info_Daata(me);
    const encodingStrings: [&str; 1 + 22] = ["none", "linear 8 bit signed", "linear 8 bit unsigned", "linear 16 bit big-endian", "linear 16 bit little-endian", "linear 24 bit big-endian", "linear 24 bit little-endian",
        "linear 32 bit big-endian", "linear 32 bit little-endian", "mu-law", "A-law", "shorten", "polyphone", "IEEE float 32 bit big-endian", "IEEE float 32 bit little-endian",
        "IEEE float 64 bit big-endian", "IEEE float 64 bit little-endian", "FLAC", "FLAC", "FLAC", "MP3", "MP3", "MP3"];
    for l in [format!("Duration: {} seconds", d(me.xmax - me.xmin)), format!("File name: {}", me.file), format!("File type: {}", Tipo::NOMBRES[me.audioFileType as usize]), format!("Number of channels: {}", me.numberOfChannels),
        format!("Encoding: {}", if me.encoding > 20 { "unknown" } else { encodingStrings[me.encoding as usize] }), format!("Sampling frequency: {} Hz", d(me.sampleRate)), format!("Size: {} samples", me.nx),
        format!("Start of sample data: {} bytes from the start of the file", me.startOfData)] { MelderInfo_writeLine(&l) }
}
fn LongSound_init(me: &mut LongSound, file: &str) -> R<()> {
    me.file = file.into();
    let mapa = Mapa::abre(file).or_else(|e| throw(praat_interprete::anfitrion::no_abre("open", file, &e)))?;
    let d = mapa.bytes();
    let que;
    if d.len() >= 16 && d.starts_with(b"fLaC") {
        let f = praat_audio::check_flac_file(d)?;
        (me.audioFileType, me.encoding) = (Tipo::Flac as i32, 17);
        (me.numberOfChannels, me.sampleRate, me.startOfData, me.nx) = (f.info.channels as i64, f.info.rate as f64, 0, f.info.samples as i64);
        que = Que::Flac(f.index());
    } else if d.len() >= 16 && mp3::recognize(d) {
        let f = praat_audio::check_mp3_file(d)?;
        (me.audioFileType, me.encoding) = (Tipo::MP3, 20);
        (me.numberOfChannels, me.sampleRate, me.startOfData, me.nx) = (f.channels as i64, f.frequency as f64, 0, f.samples() as i64);
        que = Que::Mp3(f);
    } else {
        let Some(a) = audio::comprueba(d)? else { return throw("File not recognized (LongSound only supports AIFF, AIFC, WAV, NeXT/Sun, NIST and FLAC).") };
        if matches!(a.codigo, Codigo::Shorten | Codigo::Polyphone) { return throw("LongSound does not support sound files compressed with \"shorten\".") }
        me.audioFileType = match &d[..4] { b"FORM" => if &d[8..12] == b"AIFF" { Tipo::Aiff } else { Tipo::Aifc }, b"RIFF" => Tipo::Wav, b".snd" => Tipo::NextSun, _ => Tipo::Nist } as i32;
        me.encoding = numero_de_codigo(a.codigo);
        (me.numberOfChannels, me.sampleRate, me.startOfData, me.nx) = (a.canales, a.frecuencia, a.inicio as i64, a.muestras);
        que = Que::Crudo(a.codigo);
    }
    if me.nx < 1 { return throw("Audio file contains 0 samples.") }
    me.xmin = 0.0;
    me.dx = 1.0 / me.sampleRate;
    me.xmax = me.nx as f64 * me.dx;
    me.x1 = 0.5 * me.dx;
    me.ymin = 1.0;
    me.ymax = me.numberOfChannels as f64;
    me.ny = me.numberOfChannels;
    me.dy = 1.0;
    me.y1 = 1.0;
    me.numberOfBytesPerSamplePoint = match que { Que::Crudo(c) => c.bytes() as i64, _ => 1 };   // Melder_bytesPerSamplePoint
    me.bufferLength = LongSound_getBufferSizePref_seconds() as f64;
    loop {
        me.nmax = (me.bufferLength * me.sampleRate * (1.0 + 3.0 * MARGIN)) as i64;
        let n = (me.nmax * me.numberOfChannels + 1) as usize;
        if Vec::<i16>::new().try_reserve_exact(n).is_ok() { me.buffer = vec![0; n]; break }
        me.bufferLength *= 0.5;   // try 30, 15, or 7.5 seconds
        if me.bufferLength < 5.0 { return throw("Out of memory.") }   // too short to be good
    }
    me.invalidateBuffer();
    if matches!(que, Que::Mp3(_)) { avisa_de_mp3() }
    me.f = Some(Rc::new(Archivo { mapa, que }));
    Ok(())
}
pub fn LongSound_open(file: &str) -> R<LongSound> {
    let mut me = LongSound::default();
    LongSound_init(&mut me, file).context(|| "LongSound not created.".into())?;
    Ok(me)
}

/// _LongSound_FLAC_process con _LongSound_FLAC_write. La primera muestra se cuenta desde 1 y libFLAC la toma desde 0: en Praat el FLAC sale una muestra tarde. Se deja igual.
fn _LongSound_FLAC_process(me: &LongSound, a: &Archivo, ind: &[(u64, usize)], firstSample: i64, numberOfSamples: i64, mut write: impl FnMut(usize, &[&[i64]], usize, usize)) -> R<()> {
    let mut compressedSamplesLeft = numberOfSamples - 1;
    let mut hechas = 0;
    let dec = flac::StreamDecoder::new(a.mapa.bytes()).map_err(|_| MelderError("Invalid FLAC file".into()))?;
    let r = dec.seek_and_process(ind, firstSample as u64, |h, x| {
        let n = (h.block as i64).min(compressedSamplesLeft);
        if n > 0 { write(hechas, x, h.bps, n as usize); hechas += n as usize; compressedSamplesLeft -= n; }
        compressedSamplesLeft > 0
    });
    match r { None => throw(format!("Cannot seek in FLAC file “{}”.", me.file)), Some(false) if compressedSamplesLeft > 0 => throw(format!("FLAC file “{}” too short.", me.file)), _ => Ok(()) }
}
/// _LongSound_MP3_process con _LongSound_MP3_convert.
fn _LongSound_MP3_process(me: &LongSound, a: &Archivo, f: &mp3::Mp3File, firstSample: i64, numberOfSamples: i64, mut write: impl FnMut(usize, usize, &[i32])) -> R<()> {
    if f.seek(firstSample as usize).is_none() { return throw(format!("Cannot seek in MP3 file “{}”.", me.file)) }
    let mut hechas = [0usize; 2];
    let r = f.read(a.mapa.bytes(), firstSample as usize, numberOfSamples as usize, |ch, x| {
        let n = x.len().min(numberOfSamples as usize - hechas[ch]);
        write(ch, hechas[ch], &x[..n]);
        hechas[ch] += n;
    });
    if r.is_none() { return throw(format!("Error decoding MP3 file “{}”.", me.file)) }
    Ok(())
}
pub fn LongSound_readAudioToFloat(me: &LongSound, buffer: &mut MAT, firstSample: i64) -> R<()> {
    debug_assert!(buffer.nrow as i64 == me.numberOfChannels);
    let a = archivo(me);
    let ncol = buffer.ncol as i64;
    match &a.que {
        // compressedFloats solo tiene dos canales; los demás se quedan a cero.
        Que::Flac(ind) => _LongSound_FLAC_process(me, &a, ind, firstSample, ncol, |k, x, bps, n| {
            let multiplier = match bps { 8 => 1.0 / 128.0, 16 => 1.0 / 32768.0, 24 => 1.0 / 8388608.0, 32 => 1.0 / 32768.0 / 65536.0, _ => 0.0 };
            for (c, x) in x.iter().take(2).enumerate() { for j in 0..n { buffer[(c + 1, k + j + 1)] = x[j] as i32 as f64 * multiplier } }
        }),
        Que::Mp3(f) => _LongSound_MP3_process(me, &a, f, firstSample, ncol, |c, k, x| for (j, v) in x.iter().enumerate() { buffer[(c + 1, k + j + 1)] = (*v as f32 / (1u32 << 28) as f32) as f64 }),
        Que::Crudo(codigo) => {
            let inicio = me.startOfData as usize + (firstSample - 1) as usize * (me.numberOfChannels * me.numberOfBytesPerSamplePoint) as usize;
            audio::lee(&me.file, &audio::Audio { canales: me.numberOfChannels, codigo: *codigo, frecuencia: me.sampleRate, inicio, muestras: ncol }, a.mapa.bytes(), buffer);
            Ok(())
        }
    }
}
/// Melder_readAudioToShort: lo que no está en el archivo se queda como estaba.
fn Melder_readAudioToShort(file: &str, numberOfChannels: i64, codigo: Codigo, d: &[u8], buffer: &mut [i16], numberOfSamples: i64) {
    let n = (numberOfSamples * numberOfChannels) as usize;
    let k = codigo.bytes();
    let hay = (d.len() / k).min(n);
    // La conversión de C a short: por int, y fuera de él, cero.
    let corta = |x: f64| if x > -2147483649.0 && x < 2147483648.0 { x as i32 as i16 } else { 0 };
    for (i, b) in d.chunks_exact(k).take(hay).enumerate() {
        buffer[i] = match codigo {
            Codigo::Con8 => b[0] as i8 as i16 * 256,
            Codigo::Sin8 => (b[0] as i32 * 256 - 32768) as i16,
            Codigo::MuLaw => audio::ULAW[b[0] as usize],
            Codigo::ALaw => audio::ALAW[b[0] as usize],
            Codigo::Entero(_, le) => {
                let mut q = [0u8; 4]; for j in 0..k { q[j] = if le { b[k - 1 - j] } else { b[j] } }
                let v = i32::from_be_bytes(q) >> (8 * (4 - k));
                if k == 2 { v as i16 } else { (v / if k == 3 { 256 } else { 65536 }) as i16 }   // BUG: truncation; not ideal
            }
            Codigo::Real32(le) => { let b: [u8; 4] = b.try_into().unwrap(); corta(if le { f32::from_le_bytes(b) } else { f32::from_be_bytes(b) } as f64 * 32768.0) }
            Codigo::Real64(le) => { let b: [u8; 8] = b.try_into().unwrap(); corta(if le { f64::from_le_bytes(b) } else { f64::from_be_bytes(b) } * 32768.0) }
            Codigo::Shorten | Codigo::Polyphone => unreachable!(),
        };
    }
    if hay < n {
        if let (Codigo::Entero(2, _), Some(&b)) = (codigo, d.get(hay * 2)) { buffer[hay] = i16::from_le_bytes([b, buffer[hay].to_le_bytes()[1]]) }   // media muestra
        match codigo {
            Codigo::Entero(2, true) => {}
            Codigo::Entero(2, false) => for x in &mut buffer[hay..n] { *x = x.swap_bytes() },   // fread no avisa y el bucle da la vuelta a todo
            _ => Melder_warning(&format!("Audio file “{file}” too short. Missing samples were set to zero.")),
        }
    }
}
/// `desde`: la posición del búfer que en C es el puntero.
fn LongSound_readAudioToShort(me: &mut LongSound, desde: usize, firstSample: i64, numberOfSamples: i64) -> R<()> {
    let a = archivo(me);
    let nc = me.numberOfChannels as usize;
    let mut buffer = std::mem::take(&mut me.buffer);
    let r = match &a.que {
        // buffer + 1, aunque el búfer se cuente desde 0: en Praat los canales de un FLAC o un MP3 estéreo salen corridos un sitio. Se deja igual.
        Que::Flac(ind) => _LongSound_FLAC_process(me, &a, ind, firstSample, numberOfSamples, |k, x, bps, n| {
            for (c, x) in x.iter().enumerate() { for j in 0..n {
                let s = x[j] as i32;
                buffer[desde + 1 + c + (k + j) * nc] = match bps { 8 => s * 256, 16 => s, 24 => s / 256, 32 => s / 65536, _ => 0 } as i16;
            } }
        }),
        Que::Mp3(f) => _LongSound_MP3_process(me, &a, f, firstSample, numberOfSamples - 1, |c, k, x| for (j, v) in x.iter().enumerate() { buffer[desde + 1 + c + (k + j) * nc] = mp3::sample_to_short(*v) }),
        Que::Crudo(codigo) => {
            let inicio = me.startOfData as usize + (firstSample - 1) as usize * nc * me.numberOfBytesPerSamplePoint as usize;
            Melder_readAudioToShort(&me.file, me.numberOfChannels, *codigo, a.mapa.bytes().get(inicio..).unwrap_or(&[]), &mut buffer[desde..], numberOfSamples);
            Ok(())
        }
    };
    me.buffer = buffer;
    r
}
pub fn LongSound_extractPart(me: &LongSound, mut tmin: f64, mut tmax: f64, preserveTimes: bool) -> R<Sound> {
    (|| {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        if tmin < me.xmin { tmin = me.xmin }
        if tmax > me.xmax { tmax = me.xmax }
        let (mut firstSample, mut lastSample) = (0, 0);
        let numberOfSamples = Sampled_getWindowSamples(me, tmin, tmax, &mut firstSample, &mut lastSample);
        if numberOfSamples < 1 { return throw("Less than 1 sample in window.") }
        let mut thee = Sound_create(me.numberOfChannels, tmin, tmax, numberOfSamples, me.dx, Sampled_indexToX(me, firstSample))?;
        if !preserveTimes {
            thee.xmin = 0.0;
            thee.xmax -= tmin;
            thee.x1 -= tmin;
        }
        LongSound_readAudioToFloat(me, &mut thee.z, firstSample)?;
        Ok(thee)
    })().context(|| format!("{}: Sound not extracted.", messageName(me)))
}
fn _LongSound_readSamples(me: &mut LongSound, desde: i64, imin: i64, imax: i64) -> R<()> { LongSound_readAudioToShort(me, desde as usize, imin, imax - imin + 1) }

fn writePartToOpenFile(me: &mut LongSound, imin: i64, n: i64, file: &mut Escritor, numberOfChannels_override: i64) -> R<()> {
    let numberOfBuffers = (n - 1) / me.nmax + 1;
    let numberOfSamplesInLastBuffer = (n - 1) % me.nmax + 1;
    let mut offset = imin;
    for ibuffer in 1..=numberOfBuffers {
        let numberOfSamplesToCopy = if ibuffer < numberOfBuffers { me.nmax } else { numberOfSamplesInLastBuffer };
        me.invalidateBuffer();
        LongSound_readAudioToShort(me, 0, offset, numberOfSamplesToCopy)?;
        offset += numberOfSamplesToCopy;
        file.escribe_cortos(if numberOfChannels_override != 0 { numberOfChannels_override } else { me.numberOfChannels }, &me.buffer, numberOfSamplesToCopy)?;
    }
    Ok(())
}
pub fn LongSound_savePartAsAudioFile(me: &mut LongSound, audioFileType: i64, mut tmin: f64, mut tmax: f64, file: &str, bits: i64) -> R<Vec<u8>> {
    let nombre = messageName(me);
    (|| {
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        Melder_clipLeft(me.xmin, &mut tmin);
        Melder_clipRight(&mut tmax, me.xmax);
        let (mut imin, mut imax) = (0, 0);
        let n = Sampled_getWindowSamples(me, tmin, tmax, &mut imin, &mut imax);
        if n < 1 { return throw("Less than 1 sample selected.") }
        let Some(t) = Tipo::de_numero(audioFileType) else { return throw(format!("16-bit audio file header not written.\nUnknown audio file type {audioFileType}.")) };
        let mut o = Escritor::nuevo(t, me.sampleRate as i64, n, me.numberOfChannels, bits)?;
        writePartToOpenFile(me, imin, n, &mut o, 0)?;
        o.acaba(n, me.numberOfChannels, bits)
    })().context(|| format!("{nombre}: not written to sound file “{file}”."))
}
pub fn LongSound_saveChannelAsAudioFile(me: &mut LongSound, t: Tipo, channel: i64, file: &str) -> R<Vec<u8>> {
    let nombre = messageName(me);
    (|| {
        if me.numberOfChannels != 2 { return throw(format!("This audio file is not a stereo file. It does not have a {} channel.", if channel == 0 { "left" } else { "right" })) }
        let bits = 8 * me.numberOfBytesPerSamplePoint;
        let nx = me.nx;
        let mut o = Escritor::nuevo(t, me.sampleRate as i64, nx, 1, bits)?;
        writePartToOpenFile(me, 1, nx, &mut o, if channel == 0 { -1 } else { -2 })?;
        o.acaba(nx, 1, bits)
    })().context(|| format!("Channel {channel} of {nombre}: not written to sound file “{file}”."))
}

fn _LongSound_haveSamples(me: &mut LongSound, mut imin: i64, mut imax: i64) -> R<()> {
    let n = imax - imin + 1;
    debug_assert!(n <= me.nmax);
    let nc = me.numberOfChannels;
    if imin >= me.imin && imax <= me.imax { return Ok(()) }   // Included?
    if imin >= me.imin && imax - me.imin + 1 <= me.nmax {   // Extendable?
        _LongSound_readSamples(me, (me.imax - me.imin + 1) * nc, me.imax + 1, imax)?;
        me.imax = imax;
        return Ok(())
    }
    // Determine the loadable imin..imax. Add margins on both sides.
    imin = (imin as f64 - MARGIN * n as f64) as i64;
    if imin < 1 { imin = 1 }
    let ancho = floor((1.0 + 2.0 * MARGIN) * n as f64) as i64;
    imax = imin + ancho;
    if imax > me.nx { imax = me.nx }
    imin = imax - ancho;
    if imin < 1 { imin = 1 }
    debug_assert!(imax - imin + 1 <= me.nmax);
    // Overlap?
    if imax < me.imin || imin > me.imax {
        _LongSound_readSamples(me, 0, imin, imax)?;   // No overlap.
    } else if imin < me.imin {   // Left overlap.
        let shift = (me.imin - imin) * nc;
        let solo_izquierda = imax <= me.imax;   // Only left overlap (e.g. scrolling up); si no, left and right overlap (e.g. zooming out).
        let nshift = (if solo_izquierda { imax } else { me.imax } - me.imin + 1) * nc;
        me.buffer.copy_within(0..nshift as usize, shift as usize);
        _LongSound_readSamples(me, 0, imin, me.imin - 1)?;
        if !solo_izquierda { _LongSound_readSamples(me, (me.imax - imin + 1) * nc, me.imax + 1, imax)? }
    } else {   // Only right overlap (e.g. scrolling down).
        let (nshift, shift) = ((me.imax - imin + 1) * nc, (imin - me.imin) * nc);
        me.buffer.copy_within(shift as usize..(shift + nshift) as usize, 0);
        _LongSound_readSamples(me, (me.imax - imin + 1) * nc, me.imax + 1, imax)?;
    }
    me.imin = imin;
    me.imax = imax;
    Ok(())
}
pub fn LongSound_haveWindow(me: &mut LongSound, tmin: f64, tmax: f64) -> R<bool> {
    let (mut imin, mut imax) = (0, 0);
    let n = Sampled_getWindowSamples(me, tmin, tmax, &mut imin, &mut imax);
    if (1.0 + 2.0 * MARGIN) * n as f64 + 1.0 > me.nmax as f64 { return Ok(false) }
    _LongSound_haveSamples(me, imin, imax)?;
    Ok(true)
}
/// (minimum, maximum)
pub fn LongSound_getWindowExtrema(me: &mut LongSound, tmin: f64, tmax: f64, channel: i64) -> (f64, f64) {
    let (mut imin, mut imax) = (0, 0);
    Sampled_getWindowSamples(me, tmin, tmax, &mut imin, &mut imax);
    if LongSound_haveWindow(me, tmin, tmax).is_err() { return (1.0, -1.0) }
    let (mut minimum_int, mut maximum_int) = (32767i64, -32768i64);
    for i in imin..=imax {
        // Praat lee aunque la ventana no quepa en el búfer; aquí, solo lo que hay.
        let Some(value) = me.buffer.get(((i - me.imin) * me.numberOfChannels + channel - 1) as usize).map(|x| *x as i64) else { break };
        minimum_int = minimum_int.min(value);
        maximum_int = maximum_int.max(value);
    }
    (minimum_int as f64 / 32768.0, maximum_int as f64 / 32768.0)
}

/// Un elemento de SoundAndLongSoundList.
pub enum SoundOLongSound { S(Sound), L(LongSound) }
use SoundOLongSound::*;
pub fn LongSound_concatenate(me: &mut [SoundOLongSound], file: &str, t: Tipo, bits: i64) -> R<Vec<u8>> {
    (|| {
        if me.is_empty() { return throw("No Sound or LongSound objects to concatenate.") }
        // The sampling frequencies and numbers of channels must be equal for all (long)sounds.
        let (sampleRate, numberOfChannels, mut n) = match &me[0] { S(s) => (Melder_iround(1.0 / s.dx)?, s.ny, s.nx), L(l) => (l.sampleRate as i64, l.numberOfChannels, l.nx) };
        for x in &me[1..] {
            let (igual, canales, nx) = match x { S(s) => (Melder_iround(1.0 / s.dx)? == sampleRate, s.ny, s.nx), L(l) => (l.sampleRate == sampleRate as f64, l.numberOfChannels, l.nx) };
            n += nx;
            if !igual { return throw("Sampling frequencies are not equal.") }
            if canales != numberOfChannels { return throw("Cannot mix stereo and mono.") }
        }
        let mut o = Escritor::nuevo(t, sampleRate, n, numberOfChannels, bits)?;
        for x in me { match x { S(s) => o.escribe_reales(file, &s.z)?, L(l) => { let nx = l.nx; writePartToOpenFile(l, 1, nx, &mut o, 0)? } } }
        o.acaba(n, numberOfChannels, bits)
    })().context(|| format!("Sounds not concatenated and not saved to “{file}”."))
}

/// _LongSound_to_multichannel_buffer: `my buffer [i]` se cuenta desde 1.
fn _LongSound_to_multichannel_buffer(me: &mut LongSound, buffer: &mut [i16], nbuf: i64, nchannels: i64, ichannel: i64, ibuf: i64) -> R<()> {
    let numberOfReads = (me.nx - 1) / nbuf + 1;
    let mut n_to_read = 0;
    if ibuf <= numberOfReads {
        n_to_read = if ibuf == numberOfReads { (me.nx - 1) % nbuf + 1 } else { nbuf };
        me.invalidateBuffer();
        LongSound_readAudioToShort(me, 0, (ibuf - 1) * nbuf + 1, n_to_read)?;
        for i in 1..=n_to_read { buffer[(nchannels * (i - 1) + ichannel - 1) as usize] = me.buffer[u(i)] }
    }
    if ibuf >= numberOfReads { for i in n_to_read + 1..=nbuf { buffer[(nchannels * (i - 1) + ichannel - 1) as usize] = 0 } }
    Ok(())
}
pub fn LongSounds_writeToStereoAudioFile16(me: &mut LongSound, thee: &mut LongSound, t: Tipo) -> R<Vec<u8>> {
    let nombre = messageName(me);
    (|| {
        let nbuf = me.nmax.min(thee.nmax);
        let nx = me.nx.max(thee.nx);
        let numberOfReads = (nx - 1) / nbuf + 1;
        if thee.numberOfChannels != me.numberOfChannels || me.numberOfChannels != 1 { return throw("The two LongSounds should be mono.") }
        if me.sampleRate != thee.sampleRate { return throw("The two sampling frequencies should be equal.") }
        let mut buffer = vec![0i16; 2 * nbuf as usize];
        let mut o = Escritor::nuevo(t, floor(me.sampleRate) as i64, nx, 2, 16)?;
        for i in 1..=numberOfReads {
            let n_to_write = if i == numberOfReads { (nx - 1) % nbuf + 1 } else { nbuf };
            _LongSound_to_multichannel_buffer(me, &mut buffer, nbuf, 2, 1, i)?;
            _LongSound_to_multichannel_buffer(thee, &mut buffer, nbuf, 2, 2, i)?;
            o.escribe_cortos(2, &buffer, n_to_write)?;
        }
        o.acaba(nx, 2, 16)
    })().context(|| format!("{nombre}: no stereo audio file created."))
}
/// Recibe el archivo que ya existe y devuelve cómo queda. Las muestras añadidas van siempre en 16 bits, sea cual sea la codificación del archivo; se deja igual.
pub fn LongSounds_appendToExistingSoundFile(me: &mut [SoundOLongSound], file: &str, viejo: &[u8]) -> R<Vec<u8>> {
    let (muestras, cabecera) = prepara_anexo(me, file, viejo)?;
    let mut salida = viejo.to_vec();
    salida.extend_from_slice(&muestras);
    if salida.len() < cabecera.len() { salida.resize(cabecera.len(), 0); }
    salida[..cabecera.len()].copy_from_slice(&cabecera);
    Ok(salida)
}

fn prepara_anexo(me: &mut [SoundOLongSound], file: &str, viejo: &[u8]) -> R<(Vec<u8>, Vec<u8>)> {
    if me.is_empty() { return throw("No Sound or LongSound objects to append.") }
    let (t, numberOfChannels, sampleRate_d, mut numberOfSamples) = if viejo.len() >= 16 && viejo.starts_with(b"fLaC") {
        let f = praat_audio::check_flac_file(viejo)?; (Some(Tipo::Flac), f.info.channels as i64, f.info.rate as f64, f.info.samples as i64)
    } else if viejo.len() >= 16 && mp3::recognize(viejo) {
        let f = praat_audio::check_mp3_file(viejo)?; (None, f.channels as i64, f.frequency as f64, f.samples() as i64)
    } else {
        let Some(a) = audio::comprueba(viejo)? else { return throw("Not a sound file.") };
        (Some(match &viejo[..4] { b"FORM" => if &viejo[8..12] == b"AIFF" { Tipo::Aiff } else { Tipo::Aifc }, b"RIFF" => Tipo::Wav, b".snd" => Tipo::NextSun, _ => Tipo::Nist }), a.canales, a.frecuencia, a.muestras)
    };
    // Check whether all the sampling frequencies and channels match.
    let sampleRate = floor(sampleRate_d) as i64;
    for x in me.iter() {
        let (igual, canales, nx) = match x { S(s) => (Melder_iround(1.0 / s.dx)? == sampleRate, s.ny, s.nx), L(l) => (l.sampleRate == sampleRate as f64, l.numberOfChannels, l.nx) };
        numberOfSamples += nx;
        if !igual { return throw("Sampling frequencies should match.") }
        if canales != numberOfChannels { return throw("The number of channels should match.") }
    }
    // Los destinos comprimidos fallan al intentar escribir el primer bloque.
    let t = match t {
        Some(Tipo::Flac) | None => {
            let motivo = match &mut me[0] {
                S(_) => if t.is_some() { "FLAC encoder not initialized." } else { "Unknown format." },
                L(l) => {
                    let n = l.nx.min(l.nmax);
                    l.invalidateBuffer();
                    LongSound_readAudioToShort(l, 0, 1, n)?;
                    if t.is_some() { "FLAC encoder not initialized." } else { "Unknown encoding 20." }
                }
            };
            return throw(format!("{motivo}\nSamples not written to audio file."));
        }
        Some(t) => t,
    };
    let mut o = Escritor::sigue(t, Vec::new(), 16);
    for x in me { match x { S(s) => o.escribe_reales(file, &s.z)?, L(l) => { let nx = l.nx; writePartToOpenFile(l, 1, nx, &mut o, 0)? } } }
    // Update header
    let mut c = vec![];
    cabecera(&mut c, t, sampleRate, numberOfSamples, numberOfChannels, 16)?;
    cierre(&mut c, t, numberOfSamples, numberOfChannels, 16);
    Ok((o.o, c))
}

pub fn apunta(t: &mut crate::Tabla) {
    use crate::{contexto::{cambia, ver, Ctx}, guarda::escribe, *};
    use praat_interprete::{anfitrion::Anfitrion, interprete::ReturnType};
    convierte!(t, "NEW_LongSound_extractPart", LongSound, |me, a, m| (LongSound_extractPart(me, a.r("fromTime"), a.r("toTime"), a.b("preserveTimes"))?, m.to_string()));
    t.insert("REAL_LongSound_getIndexFromTime", |c| {
        let (o, time) = (c.uno::<LongSound>().0, c.a.r("time"));
        let result = Sampled_xToIndex(&ver::<LongSound>(&o), time);
        c.real(result, &format!(" (index at {} seconds)", d(time)));
        Ok(())
    });
    real!(t, "REAL_LongSound_getSamplePeriod", LongSound, |me, a| me.dx, " seconds");
    real!(t, "REAL_LongSound_getSampleRate", LongSound, |me, a| 1.0 / me.dx, " Hz");
    real!(t, "REAL_LongSound_getTimeFromIndex", LongSound, |me, a| Sampled_indexToX(me, a.i("sampleIndex")), " seconds");
    real!(t, "INTEGER_LongSound_getNumberOfSamples", LongSound, |me, a| me.nx as f64, " samples");
    convierte!(t, "NEW_LongSound_to_TextGrid", LongSound, |me, a, m| (TextGrid_create(me.xmin, me.xmax, a.s("tierNames"), a.s("pointTiers"))?, m.to_string()));
    t.insert("MODIFY_TextGrid_LongSound_scaleTimes", |c| {
        let (me, you) = (c.uno::<TextGrid>().0, c.uno::<LongSound>().0);
        let (a, b) = { let y = ver::<LongSound>(&you); (y.xmin, y.xmax) };
        Function_scaleXTo(&mut *cambia::<TextGrid>(&me), a, b);
        crate::a_mano::avisa_cambio(c, &me);
        Ok(())
    });
    t.insert("READ_ONE__LongSound_open", |c| {
        let f = c.a.s("file").to_string();
        let x = LongSound_open(&f)?;
        c.h.nuevo(Box::new(x), Some(&f), f.rsplit(['\\', '/']).next().unwrap_or(""))?;
        c.devuelve(ReturnType::OBJECT_);
        Ok(())
    });
    t.insert("SAVE_ONE__LongSound_savePartAsAudioFile", |c| {
        let (nombre, tipo, a, b) = (c.a.s("audioFileName").to_string(), c.a.i("type"), c.a.r("fromTime"), c.a.r("toTime"));
        let f = c.p.relativePathToFile(&nombre)?;
        c.p.Melder_checkTrust(&format!("{nombre}save part of the selected LongSound object to the audio file\n“{f}”"))?;
        let o = c.uno::<LongSound>().0;
        let x = LongSound_savePartAsAudioFile(&mut cambia::<LongSound>(&o), tipo, a, b, &f, 16)?;
        c.h.escribe_bytes(&f, &x)
    });
    fn lista(c: &Ctx) -> Vec<SoundOLongSound> {
        c.h.seleccion().into_iter().filter_map(|x| { let y = x.1.borrow(); y.as_any().downcast_ref::<LongSound>().map(|l| L(l.clone())).or_else(|| y.as_any().downcast_ref::<Sound>().map(|s| S(s.clone()))) }).collect()
    }
    macro_rules! juntos { ($($n:literal $m:literal $que:literal $t:ident)*) => { $(
        t.insert($n, |c| escribe(c, concat!("LongSound object(s) to the ", $que, " file"), |c, f| LongSound_concatenate(&mut lista(c), f, Tipo::$t, 16)));
        t.insert($m, |c| escribe(c, concat!("(Long)Sound object(s) to the ", $que, " file"), |c, f| LongSound_concatenate(&mut lista(c), f, Tipo::$t, 16)));
    )* } }
    juntos! {
        "SAVE_ALL__LongSound_saveAsAifcFile" "SAVE_ALL__LongSound_Sound_saveAsAifcFile" "AIFC" Aifc
        "SAVE_ALL__LongSound_saveAsAiffFile" "SAVE_ALL__LongSound_Sound_saveAsAiffFile" "AIFF" Aiff
        "SAVE_ALL__LongSound_saveAsNextSunFile" "SAVE_ALL__LongSound_Sound_saveAsNextSunFile" "NeXT/Sun" NextSun
        "SAVE_ALL__LongSound_saveAsNistFile" "SAVE_ALL__LongSound_Sound_saveAsNistFile" "NIST" Nist
        "SAVE_ALL__LongSound_saveAsFlacFile" "SAVE_ALL__LongSound_Sound_saveAsFlacFile" "FLAC" Flac
        "SAVE_ALL__LongSound_saveAsWavFile" "SAVE_ALL__LongSound_Sound_saveAsWavFile" "WAV" Wav
    }
    macro_rules! canal { ($($n:literal $m:literal $que:literal $t:ident)*) => { $(
        t.insert($n, |c| escribe(c, concat!("left channel of the selected LongSound object to the ", $que, " file"), |c, f| LongSound_saveChannelAsAudioFile(&mut cambia::<LongSound>(&c.uno::<LongSound>().0), Tipo::$t, 0, f)));
        t.insert($m, |c| escribe(c, concat!("right channel of the selected LongSound object to the ", $que, " file"), |c, f| LongSound_saveChannelAsAudioFile(&mut cambia::<LongSound>(&c.uno::<LongSound>().0), Tipo::$t, 1, f)));
    )* } }
    canal! {
        "SAVE_ONE__LongSound_saveLeftChannelAsAifcFile" "SAVE_ONE__LongSound_saveRightChannelAsAifcFile" "AIFC" Aifc
        "SAVE_ONE__LongSound_saveLeftChannelAsAiffFile" "SAVE_ONE__LongSound_saveRightChannelAsAiffFile" "AIFF" Aiff
        "SAVE_ONE__LongSound_saveLeftChannelAsNextSunFile" "SAVE_ONE__LongSound_saveRightChannelAsNextSunFile" "NeXT/Sun" NextSun
        "SAVE_ONE__LongSound_saveLeftChannelAsNistFile" "SAVE_ONE__LongSound_saveRightChannelAsNistFile" "NIST" Nist
        "SAVE_ONE__LongSound_saveLeftChannelAsFlacFile" "SAVE_ONE__LongSound_saveRightChannelAsFlacFile" "FLAC" Flac
        "SAVE_ONE__LongSound_saveLeftChannelAsWavFile" "SAVE_ONE__LongSound_saveRightChannelAsWavFile" "WAV" Wav
    }
    macro_rules! dos { ($($n:literal $que:literal $t:ident)*) => { $(t.insert($n, |c| escribe(c, concat!("LongSound objects to the ", $que, " file"), |c, _| {
        let ((a, _), (b, _)) = c.dos::<LongSound>();
        let r = LongSounds_writeToStereoAudioFile16(&mut cambia::<LongSound>(&a), &mut cambia::<LongSound>(&b), Tipo::$t); r
    }));)* } }
    dos!("SAVE_TWO__LongSounds_saveAsStereoAiffFile" "AIFF" Aiff "SAVE_TWO__LongSounds_saveAsStereoAifcFile" "AIFC" Aifc "SAVE_TWO__LongSounds_saveAsStereoWavFile" "WAV" Wav
        "SAVE_TWO__LongSounds_saveAsStereoNextSunFile" "NeXT/Sun" NextSun "SAVE_TWO__LongSounds_saveAsStereoNistFile" "NIST" Nist);
    t.insert("APPEND_ALL__LongSounds_appendToExistingSoundFile", |c| {
        let f = c.a.s("file").to_string();
        c.p.Melder_checkTrust(&format!("append the selected LongSound object(s) to the existing sound file\n“{f}”"))?;
        let viejo = c.h.lee_archivo(&f)?;
        let (muestras, cabecera) = prepara_anexo(&mut lista(c), &f, &viejo)?;
        c.h.anexa_audio(&f, &viejo, &muestras, &cabecera)
    });
    t.insert("SAVE__Sound_saveAsHighestQualityMP3File", |c| escribe(c, "Sound object to the highest-quality MP3 file", |c, _| {
        let o = c.uno::<Sound>().0; let me = ver::<Sound>(&o);
        praat_audio::mp3_guarda::Sound_saveAsMP3File_VBR(me.dx, &(1..=me.z.nrow).map(|i| me.z.row(i)).collect::<Vec<_>>(), 0.0)
    }));
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Las órdenes «Save as…»: melder/melder_audiofiles.cpp (escribir), fon/Sound_files.cpp, fon/LongSound.cpp (LongSound_concatenate), fon/TextGrid_files.cpp, fon/Matrix.cpp, fon/PitchTier.cpp,
//! fon/Manipulation.cpp, stat/Table.cpp, stat/TableOfReal.cpp, sys/Strings.cpp y sys/Data.cpp (Paul Boersma, David Weenink).
//! Cada función devuelve los bytes del archivo; el anfitrión los escribe solo si el guion es de confianza. Las imágenes las escribe GDI+, como en Praat para Windows.
use crate::{comun::*, contexto::*, fon::*, Tabla};
use praat_interprete::anfitrion::Anfitrion;
use praat_melder::writefile::{OutputEncoding, TextOut};
use praat_objetos::{clases::*, data::{write_to_binary, write_to_text}, thing::{Collection, Data}};
use std::cell::Cell;

// melder/melder_enums.h y melder/melder_textencoding.cpp.
const CODIFICACIONES: [(&str, OutputEncoding); 4] = [
    ("UTF-8", OutputEncoding::Utf8),
    ("UTF-16", OutputEncoding::Utf16),
    ("try ASCII, then UTF-16", OutputEncoding::AsciiThenUtf16),
    ("try ISO Latin-1, then UTF-16", OutputEncoding::IsoLatin1ThenUtf16),
];
thread_local! {
    static CODIFICACION_TEXTO: Cell<usize> = const { Cell::new(0) };
}
pub fn codificacion_texto() -> &'static str {
    CODIFICACION_TEXTO.with(|i| CODIFICACIONES[i.get()].0)
}
pub fn fija_codificacion_texto(nombre: &str) -> R<()> {
    let i = CODIFICACIONES.iter().position(|&(n, _)| n == nombre)
        .ok_or_else(|| MelderError(format!("Unknown output encoding “{nombre}”.")))?;
    CODIFICACION_TEXTO.with(|c| c.set(i));
    Ok(())
}
pub(crate) fn fija_codificacion_texto_por_indice(valor: i64) -> R<()> {
    if !(1..=CODIFICACIONES.len() as i64).contains(&valor) {
        return throw("Unknown output encoding.");
    }
    fija_codificacion_texto(CODIFICACIONES[valor as usize - 1].0)
}
fn codificacion() -> OutputEncoding {
    CODIFICACION_TEXTO.with(|i| CODIFICACIONES[i.get()].1)
}
#[derive(Clone, Copy, PartialEq)]
pub enum Tipo { Aiff = 1, Aifc, Wav, NextSun, Nist, Flac }
impl Tipo {
    pub const MP3: i32 = 7;
    /// Melder_audioFileTypeString
    pub const NOMBRES: [&'static str; 8] = ["none", "AIFF", "AIFC", "WAV", "NeXT/Sun", "NIST", "FLAC", "MP3"];
    /// MP3 no se sabe escribir.
    pub fn de_numero(n: i64) -> Option<Tipo> { [Tipo::Aiff, Tipo::Aifc, Tipo::Wav, Tipo::NextSun, Tipo::Nist, Tipo::Flac].into_iter().find(|t| *t as i64 == n) }
}
/// Entero de 8 a 32 bits (signo en el ancho: negativo, sin signo), y si es de bytes altos primero.
pub type Codigo = (i32, bool);
/// Melder_iround_tieDown, sin el error de los números enormes.
fn redondo(x: f64) -> i64 { (x - 0.5).ceil() as i64 }
fn i16be(o: &mut Vec<u8>, x: i64) { o.extend((x as i16).to_be_bytes()) }
fn i32be(o: &mut Vec<u8>, x: i64) { o.extend((x as i32).to_be_bytes()) }
fn i16le(o: &mut Vec<u8>, x: i64) { o.extend((x as i16).to_le_bytes()) }
fn i32le(o: &mut Vec<u8>, x: i64) { o.extend((x as i32).to_le_bytes()) }
/// binputr80 para una frecuencia de muestreo entera (positiva, finita).
fn r80(o: &mut Vec<u8>, x: i64) {
    if x <= 0 { return o.extend([0; 10]) }
    let e = 63 - (x as u64).leading_zeros(); o.extend(((e + 16383) as u16).to_be_bytes()); o.extend(((x as u64) << (63 - e)).to_be_bytes());
}
/// MelderFile_writeAudioFileHeader
pub fn cabecera(o: &mut Vec<u8>, t: Tipo, sampleRate: i64, n: i64, canales: i64, bits: i64) -> R<()> {
    let nb = (bits + 7) / 8; let dataSize = n * nb * canales;
    (|| -> R<()> { match t {
        Tipo::Aiff | Tipo::Aifc => {
            let comm = if t == Tipo::Aiff { 18 } else { 24 };
            o.extend(b"FORM"); i32be(o, 4 + (8 + 4) + (8 + comm) + (8 + 8 + dataSize)); o.extend(if t == Tipo::Aiff { b"AIFF" } else { b"AIFC" });
            o.extend(b"FVER"); i32be(o, 4); o.extend(0xA2805140u32.to_be_bytes());
            o.extend(b"COMM"); i32be(o, comm); i16be(o, canales); i32be(o, n); i16be(o, bits); r80(o, sampleRate);
            if t == Tipo::Aifc { o.extend(b"NONE"); i16be(o, 0) }
            o.extend(b"SSND"); i32be(o, 8 + dataSize); i32be(o, 0); i32be(o, 0);
        }
        Tipo::Wav => {
            let ext = bits > 16 || canales > 2 || bits != nb * 8; let formato = if ext { 40 } else { 16 };
            (|| {
                let riff = 4 + (12 + formato) + (4 + dataSize);
                if riff > u32::MAX as i64 { return throw(format!("Cannot save a WAV file with more than {} bytes.", u32::MAX)) }
                o.extend(b"RIFF"); o.extend((riff as u32).to_le_bytes()); o.extend(b"WAVEfmt "); i32le(o, formato); i16le(o, if ext { -2 } else { 1 }); i16le(o, canales); i32le(o, sampleRate); i32le(o, sampleRate * nb * canales); i16le(o, nb * canales); i16le(o, nb * 8);
                if ext { i16le(o, 22); i16le(o, bits); i32le(o, 0); i16le(o, 1); o.extend(b"\x00\x00\x00\x00\x10\x00\x80\x00\x00\xAA\x00\x38\x9B\x71") }
                o.extend(b"data"); i32le(o, dataSize); Ok(())
            })().context(|| "WAV header not written.".into())?
        }
        Tipo::NextSun => { o.extend(b".snd"); for x in [32, n * 2 * canales, 3, sampleRate, canales, 0, 0] { i32be(o, x) } }
        Tipo::Nist => {
            let mut h = format!("NIST_1A\n   1024\nchannel_count -i {canales}\nsample_count -i {n}\nsample_n_bytes -i {nb}\nsample_byte_format -s2 01\nsample_coding -s3 pcm\nsample_rate -i {sampleRate}\nsample_min -i -32768\nsample_max -i 32767\nend_head\n").into_bytes();
            h.resize(1024, 0); o.extend(h)
        }
        Tipo::Flac => unreachable!(),
    } Ok(()) })().context(|| "16-bit audio file header not written.".into())
}
fn codigo(t: Tipo, bits: i64) -> Codigo { (bits as i32, matches!(t, Tipo::Aiff | Tipo::Aifc | Tipo::NextSun)) }
/// MelderFile_writeFloatToAudio
fn muestras(o: &mut Vec<u8>, f: &str, z: &MAT, filas: std::ops::Range<usize>, (bits, alto): Codigo) {
    let mut nclipped = 0;
    for i in 0..z.ncol { for c in filas.clone() {
        let x = z[(c + 1, i + 1)];
        let (mut v, min, max) = if bits == -8 { (floor((x + 1.0) * 128.0), 0.0, 255.0) } else { let m = 2f64.powi(bits - 1); ((x * m).round(), -m, m - 1.0) };
        if v < min { v = min; nclipped += 1 } if v > max { v = max; nclipped += 1 }
        let v = v as i64; let b = v.to_le_bytes(); let k = (bits.unsigned_abs() / 8) as usize;
        if alto { o.extend(b[..k].iter().rev()) } else { o.extend(&b[..k]) }
    } }
    if nclipped > 0 { Melder_warning(&format!("Writing samples to audio file “{f}”: {nclipped} out of {} samples have been clipped.\nAdvice: you could scale the amplitudes or write to a binary file.", z.ncol)) }
}
/// MelderFile_writeAudioFileTrailer
pub fn cierre(o: &mut Vec<u8>, t: Tipo, n: i64, canales: i64, bits: i64) { if t == Tipo::Wav && (n & 1) != 0 && (canales & 1) != 0 && ((bits + 7) / 8 & 1) != 0 { o.push(0) } }
/// Un archivo de sonido a medio escribir: el MelderFile con su flacEncoder.
pub struct Escritor { pub o: Vec<u8>, t: Tipo, bits: i64, flac: Option<praat_audio::flac::StreamEncoder> }
impl Escritor {
    /// MelderFile_create y MelderFile_writeAudioFileHeader
    pub fn nuevo(t: Tipo, sampleRate: i64, n: i64, canales: i64, bits: i64) -> R<Escritor> {
        let mut e = Self::sigue(t, vec![], bits);
        if t == Tipo::Flac { e.flac = Some(praat_audio::flac_encoder(canales as usize, sampleRate as u32, bits as usize)?) } else { cabecera(&mut e.o, t, sampleRate, n, canales, bits)? }
        Ok(e)
    }
    pub fn sigue(t: Tipo, o: Vec<u8>, bits: i64) -> Escritor { Escritor { o, t, bits, flac: None } }
    /// Melder_defaultAudioFileEncoding: lo que no es 16 ni 24 va en 32.
    fn codigo(&self) -> Codigo { codigo(self.t, if matches!(self.bits, 16 | 24) { self.bits } else { 32 }) }
    /// MelderFile_writeShortToAudio. Con -1 y -2 canales escribe el izquierdo o el derecho de un sonido estéreo.
    pub fn escribe_cortos(&mut self, canales: i64, buffer: &[i16], numberOfSamples: i64) -> R<()> {
        let (n, desde, paso) = match canales { -1 => (numberOfSamples * 2, 0, 2), -2 => (numberOfSamples * 2, 1, 2), c => (numberOfSamples * c, 0, 1) };
        let x = buffer[..n as usize].iter().skip(desde).step_by(paso);
        let Some(e) = &mut self.flac else {
            let (bits, alto) = self.codigo(); let k = (bits / 8) as usize;
            for x in x { let b = ((*x as i32) << (bits - 16)).to_le_bytes(); if alto { self.o.extend(b[..k].iter().rev()) } else { self.o.extend(&b[..k]) } }
            return Ok(())
        };
        let x: Vec<i32> = x.map(|x| *x as i32).collect();
        for x in x.chunks(canales.max(1) as usize) { if !e.process_interleaved(x) { return throw("Error encoding FLAC stream.\nSamples not written to audio file.") } }
        Ok(())
    }
    /// MelderFile_writeFloatToAudio. En FLAC escala siempre a 16 bits.
    pub fn escribe_reales(&mut self, f: &str, z: &MAT) -> R<()> {
        let c = if self.flac.is_some() { (16, false) } else { self.codigo() };
        let Some(e) = &mut self.flac else { muestras(&mut self.o, f, z, 0..z.nrow, c); return Ok(()) };
        let mut b = vec![]; muestras(&mut b, f, z, 0..z.nrow, c);
        for x in b.chunks_exact(2 * z.nrow) {
            let x: Vec<i32> = x.chunks_exact(2).map(|x| i16::from_le_bytes([x[0], x[1]]) as i32).collect();
            if !e.process_interleaved(&x) { return throw("Error encoding FLAC stream.\nSamples not written to audio file.") }
        }
        Ok(())
    }
    /// MelderFile_writeAudioFileTrailer y MelderFile_close
    pub fn acaba(mut self, n: i64, canales: i64, bits: i64) -> R<Vec<u8>> {
        match self.flac { Some(e) => e.finish().ok_or_else(|| MelderError("Error encoding FLAC stream.\nSamples not written to audio file.".into())), None => { cierre(&mut self.o, self.t, n, canales, bits); Ok(self.o) } }
    }
}
/// LongSound_concatenate, solo con Sound.
pub fn concatena(me: &[&Sound], f: &str, t: Tipo, bits: i64) -> R<Vec<u8>> { LongSound_concatenate(&mut me.iter().map(|x| SoundOLongSound::S((*x).clone())).collect::<Vec<_>>(), f, t, bits) }
pub fn Sound_saveAsAudioFile(me: &Sound, f: &str, t: Tipo, bits: i64) -> R<Vec<u8>> {
    (|| {
        let mut o = Escritor::nuevo(t, redondo(1.0 / me.dx), me.nx, me.ny, bits)?;
        o.escribe_reales(f, &me.z)?;
        o.acaba(me.nx, me.ny, bits)
    })().context(|| format!("{}: not written to 16-bit sound file “{f}”.", messageName(me)))
}
pub fn Sound_saveAsRawSoundFile(me: &Sound, f: &str, k: Codigo) -> R<Vec<u8>> { let mut o = vec![]; muestras(&mut o, f, &me.z, 0..me.z.nrow, k); Ok(o) }
pub fn Sound_saveAsSesamFile(me: &Sound, _f: &str) -> R<Vec<u8>> {
    let mut h = [0i64; 129]; let r = redondo(1.0 / me.dx);
    h[6] = ((me.nx - 1) >> 8) + 1; h[64] = 32149; h[62] = r; h[63] = -32000; h[66] = 2047; h[67] = 2047; h[68] = me.nx % 256; h[69] = 1; h[126] = r; h[127] = me.nx;
    let mut o = vec![]; for x in &h[1..] { i32le(&mut o, *x) }
    for i in 0..me.nx as usize { i16le(&mut o, redondo(me.z[(1, i + 1)] * 2048.0)) }
    let k = 256 - me.nx % 256; if k != 256 { for _ in 0..k { i16le(&mut o, 0) } }
    Ok(o)
}
/// La fecha va en los primeros bytes, como en Praat.
pub fn Sound_saveAsKayFile(me: &Sound, f: &str) -> R<Vec<u8>> {
    (|| {
        if me.ny > 8 { return throw("Cannot write more than 8 channels into a Kay sound file.") }
        let tope = (i32::MAX as i64 - 48) / 2; if me.nx > tope { return throw(format!("Cannot write more than {tope} samples into a Kay sound file.")) }
        let mut o = vec![]; let varios = me.ny > 2; o.extend(b"FORMDS16"); i32le(&mut o, 48 + me.nx * 2); o.extend(if varios { b"HDR8" } else { b"HEDR" }); i32le(&mut o, if varios { 44 } else { 32 });
        let mut fecha = praat_numeros::date_STR().into_bytes(); fecha.resize(24, 0); o.extend(&fecha[4..24]);
        i32le(&mut o, redondo(1.0 / me.dx)); i32le(&mut o, me.nx);
        let maximo = |c: usize| (0..me.nx as usize).map(|i| redondo(me.z[(c + 1, i + 1)] * 32768.0).abs()).max().unwrap_or(0);
        i16le(&mut o, maximo(0)); if me.ny == 1 { i16le(&mut o, -1) } else { for c in 1..me.ny as usize { i16le(&mut o, maximo(c)) } if varios { for _ in me.ny..8 { i16le(&mut o, -1) } } }
        for c in 0..me.ny as usize { o.extend(match c { 0 => "SDA_".into(), 1 => "SD_B".into(), _ => format!("SD_{}", c + 1) }.as_bytes()); i32le(&mut o, me.nx * 2); muestras(&mut o, f, &me.z, c..c + 1, (16, false)) }
        Ok(o)
    })().context(|| format!("{}: not written to Kay sound file “{f}”.", messageName(me)))
}
/// Los archivos de texto llevan fin de línea de Windows, como en Praat para Windows.
fn texto(s: String, codificacion: OutputEncoding) -> Vec<u8> {
    let mut t = TextOut::new(false);
    t.write(&s);
    t.into_bytes(codificacion, cfg!(windows))
}
fn o_interrogante(s: &Option<impl AsRef<str>>) -> &str { s.as_ref().map(|x| x.as_ref()).filter(|x| !x.is_empty()).unwrap_or("?") }
pub fn Table_separada(me: &Table, sep: char, comillas: bool) -> R<Vec<u8>> {
    let mut b = me.columnHeaders.iter().take(me.numberOfColumns as usize).map(|h| o_interrogante(&h.label)).collect::<Vec<_>>().join(&sep.to_string()) + "\n";
    for (i, f) in me.rows.at.iter().enumerate() {
        for c in 0..me.numberOfColumns as usize {
            if c > 0 { b.push(sep) }
            let s = f.cells[c].string.as_deref().unwrap_or("");
            if s.is_empty() { if sep == '\t' { b.push('?') } }
            else if s.contains(sep) {
                if !comillas { return throw(format!("Row {} contains {} inside a cell without providing the possiblity of quoting.", i + 1, match sep { '\t' => "a separating tab", ',' => "a separating comma", ';' => "a separating semicolon", _ => "a separator symbol" })) }
                b += &format!("\"{s}\"")
            } else { b += s }
        }
        b.push('\n');
    }
    Ok(texto(b, codificacion()))
}
pub fn TableOfReal_writeToHeaderlessSpreadsheetFile(me: &TableOfReal) -> Vec<u8> {
    let mut b = String::from("rowLabel"); for s in &me.columnLabels { b.push('\t'); b += o_interrogante(s) } b.push('\n');
    for (i, s) in me.rowLabels.iter().enumerate() { b += o_interrogante(s); for j in 0..me.numberOfColumns as usize { b.push('\t'); b += &d(me.data[(i + 1, j + 1)]) } b.push('\n') }
    texto(b, codificacion())
}
pub fn Matrix_writeToMatrixTextFile(me: &Matrix) -> Vec<u8> {
    let mut b = format!("\"ooTextFile\"\n\"Matrix\"\n{} {} {} {} {}\n{} {} {} {} {}\n", d(me.xmin), d(me.xmax), me.nx, d(me.dx), d(me.x1), d(me.ymin), d(me.ymax), me.ny, d(me.dy), d(me.y1));
    for i in 0..me.z.nrow { b += &(0..me.z.ncol).map(|j| d(me.z[(i + 1, j + 1)])).collect::<Vec<_>>().join(" "); b.push('\n') }
    texto(b, OutputEncoding::Utf8)
}
pub fn Matrix_writeToHeaderlessSpreadsheetFile(me: &Matrix) -> Vec<u8> { texto((0..me.z.nrow).map(|i| (0..me.z.ncol).map(|j| ftoa::single(me.z[(i + 1, j + 1)])).collect::<Vec<_>>().join("\t") + "\n").collect(), OutputEncoding::Utf8) }
/// «%.17g»: 17 cifras siempre, al contrario que Melder_double.
pub fn PitchTier_hoja(me: &PitchTier, cabeza: bool) -> Vec<u8> {
    let g = |x: f64| praat_melder::ftoa::percent_g(x, 17);
    let mut b = if cabeza { format!("\"ooTextFile\"\n\"PitchTier\"\n{} {} {}\n", d(me.xmin), d(me.xmax), me.points.at.len()) } else { String::new() };
    for q in &me.points.at { b += &format!("{}\t{}\n", g(q.number), g(q.value)) }
    texto(b, OutputEncoding::Utf8)
}
pub fn IntervalTier_writeToXwaves(me: &IntervalTier) -> Vec<u8> { let mut b = String::from("separator ;\nnfields 1\n#\n"); for i in &me.intervals.at { b += &format!("\t{:.6} 26\t{}\n", i.xmax, i.text.as_deref().unwrap_or("")) } texto(b, OutputEncoding::Utf8) }
pub fn Strings_writeToRawTextFile(me: &Strings) -> Vec<u8> { texto(me.strings.iter().take(me.numberOfStrings as usize).map(|s| s.as_deref().unwrap_or("").to_string() + "\n").collect(), codificacion()) }
/// Los intervalos y puntos, ordenados por tiempo y después por grada.
pub fn TextGrid_writeToChronologicalTextFile(me: &TextGrid) -> Vec<u8> {
    let q = |s: Option<&str>| format!("\"{}\"", s.unwrap_or("").replace('"', "\"\""));
    let mut b = format!("\"Praat chronological TextGrid text file\"\n{} {}   ! Time domain.\n{}   ! Number of tiers.", d(me.xmin), d(me.xmax), me.intervalTiers().len());
    let mut e: Vec<(f64, usize, String)> = vec![];
    for (i, t) in me.intervalTiers().into_iter().enumerate() {
        let f = Function::de_(t); b += &format!("\n{} {} {} {}", q(Some(t.class_info().name)), q(t.thing().name.as_deref()), d(f.0), d(f.1));
        let titulo = t.thing().name.as_ref().map_or(String::new(), |n| format!("\n\n! {n}:"));
        if let Some(t) = t.as_any().downcast_ref::<IntervalTier>() { for x in &t.intervals.at { e.push((x.xmin, i, format!("{titulo}\n{} {} {} {}", i + 1, d(x.xmin), d(x.xmax), q(x.text.as_deref())))) } }
        else if let Some(t) = t.as_any().downcast_ref::<TextTier>() { for x in &t.points.at { e.push((x.number, i, format!("{titulo}\n{} {}  {}", i + 1, d(x.number), q(x.mark.as_deref())))) } }
    }
    // Praat escribe uno solo si dos empiezan a la vez en la misma grada.
    let (mut t, mut g) = (-1e308, usize::MAX);
    while let Some(x) = e.iter().filter(|x| x.0 > t || x.0 == t && (g == usize::MAX || x.1 > g)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))) { b += &x.2; t = x.0; g = x.1 }
    texto(b, codificacion())
}
/// gram/OTGrammar.cpp
pub fn OTGrammar_writeToHeaderlessSpreadsheetFile(me: &OTGrammar) -> Vec<u8> {
    use praat_algoritmos::gram::OTGrammar::*;
    let mut me = me.clone();
    let orden: Vec<usize> = me.index.iter().map(|i| *i as usize - 1).collect();
    let nombres = {
        let v: Vec<&str> = orden.iter().map(|i| me.constraints[*i].name.as_deref().unwrap_or("")).collect();
        let mut s: String = v.iter().map(|x| format!("\t{}", x.split('\n').next().unwrap())).collect(); s.push('\n');
        if v.iter().any(|x| x.contains('\n')) { s.push('\t'); for x in &v { s.push('\t'); s += x.split_once('\n').map_or("", |x| x.1) } s.push('\n') }
        s
    };
    let mut b = format!("CONSTRAINTS\t{nombres}rankings\t");
    for i in &orden { b += &format!("\t{}", d(me.constraints[*i].ranking)) }
    b += "\ndisharmonies\t";
    for i in &orden { b += &format!("\t{}", d(me.constraints[*i].disharmony)) }
    b.push('\n');
    for t in 1..=me.numberOfTableaus {
        let gana = OTGrammar_getWinner(&mut me, t);
        b += &"\t".repeat(orden.len() + 1);
        let q = &me.tableaus[t as usize - 1];
        b += &format!("\nINPUT\t{}{nombres}", q.input.as_deref().unwrap_or(""));
        let buenos = (1..=q.numberOfCandidates).filter(|c| OTGrammar_compareCandidates(&me, t, *c, t, gana) == 0).count() as i64;
        for c in 1..=q.numberOfCandidates {
            let x = &q.candidates[c as usize - 1];
            let bueno = OTGrammar_compareCandidates(&me, t, c, t, gana) == 0;
            let crucial = OTGrammar_crucialCell(&me, t, c, gana, buenos);
            b += &format!("{}\t{}", if !bueno { "loser" } else if buenos > 1 { "co-winner" } else { "winner" }, x.output.as_deref().unwrap_or(""));
            for (k, i) in orden.iter().enumerate() {
                let r = &me.constraints[*i]; let (atada, marcas) = (r.tiedToTheLeft || r.tiedToTheRight, x.marks[*i] as usize);
                b.push('\t');
                if k as i64 + 1 == crucial && !bueno && !atada {
                    let g = q.candidates[gana as usize - 1].marks[*i] as usize;
                    b += &format!("{}!{}", "*".repeat(g + 1), "*".repeat(marcas.saturating_sub(g + 1)));
                } else {
                    if !bueno && atada && crucial >= 1 && r.disharmony == me.constraints[orden[crucial as usize - 1]].disharmony { b.push('=') }
                    b += &"*".repeat(marcas);
                }
            }
            b.push('\n');
        }
    }
    texto(b, codificacion())
}
/// fon/Photo.cpp, _win_saveAsImageFile: el archivo lo hace GDI+, así que sale el mismo que en Praat. Se escribe a un lado y se devuelven los bytes.
#[cfg(windows)]
pub fn Photo_guarda(me: &Photo, mime: &str) -> R<Vec<u8>> {
    use std::ffi::c_void;
    type P = *mut c_void;
    #[repr(C)] struct Entrada { version: u32, aviso: P, fondo: i32, codecs: i32 }
    #[repr(C)] #[derive(Clone, Copy)] struct Guid(u32, u16, u16, [u8; 8]);
    #[repr(C)] #[derive(Clone, Copy)] struct Codec { clsid: Guid, formato: Guid, textos: [*const u16; 5], numeros: [u32; 4], firmas: [*const u8; 2] }
    #[repr(C)] struct Parametros { cuantos: u32, guid: Guid, numero: u32, tipo: u32, valor: *const u32 }
    #[link(name = "gdiplus", kind = "raw-dylib")]
    extern "system" {
        fn GdiplusStartup(t: *mut usize, e: *const Entrada, s: P) -> i32;
        fn GdiplusShutdown(t: usize);
        fn GdipCreateBitmapFromScan0(w: i32, h: i32, paso: i32, formato: i32, d: *const u8, b: *mut P) -> i32;
        fn GdipBitmapSetPixel(b: P, x: i32, y: i32, c: u32) -> i32;
        fn GdipGetImageEncodersSize(n: *mut u32, t: *mut u32) -> i32;
        fn GdipGetImageEncoders(n: u32, t: u32, c: *mut Codec) -> i32;
        fn GdipSaveImageToFile(b: P, f: *const u16, c: *const Guid, p: *const Parametros) -> i32;
        fn GdipDisposeImage(b: P) -> i32;
    }
    let r = |m: &Option<Box<Matrix>>| m.as_ref().unwrap().z.clone();
    let (rojo, verde, azul, transparente) = (r(&me.d_red), r(&me.d_green), r(&me.d_blue), r(&me.d_transparency));
    let n = |x: f64| ((x * 255.0 + 0.5).floor() as i64 & 255) as u32;
    // SAFETY: las estructuras son las de la interfaz plana de GDI+ y todo sigue vivo durante cada llamada.
    unsafe {
        let mut token = 0;
        GdiplusStartup(&mut token, &Entrada { version: 1, aviso: std::ptr::null_mut(), fondo: 0, codecs: 0 }, std::ptr::null_mut());
        let mut b: P = std::ptr::null_mut();
        GdipCreateBitmapFromScan0(me.nx as i32, me.ny as i32, 0, 0x26200A, std::ptr::null(), &mut b);
        for i in 1..=me.ny as usize { for j in 1..=me.nx as usize {
            let c = ((255 - n(transparente[(i, j)]) as i32) as u32 & 255) << 24 | n(rojo[(i, j)]) << 16 | n(verde[(i, j)]) << 8 | n(azul[(i, j)]);
            GdipBitmapSetPixel(b, j as i32 - 1, (me.ny as usize - i) as i32, c);
        } }
        let (mut k, mut tamano) = (0, 0); GdipGetImageEncodersSize(&mut k, &mut tamano);
        let mut v = vec![std::mem::zeroed::<Codec>(); tamano as usize / std::mem::size_of::<Codec>() + 1];
        GdipGetImageEncoders(k, tamano, v.as_mut_ptr());
        let nombre = |p: *const u16| { let mut l = 0; while *p.add(l) != 0 { l += 1 } String::from_utf16_lossy(std::slice::from_raw_parts(p, l)) };
        let res = match v[..k as usize].iter().find(|c| nombre(c.textos[4]) == mime) {
            None => throw(format!("Unknown MIME type {mime}.")),
            Some(c) => {
                let f = std::env::temp_dir().join(format!("praat-rust-{}.imagen", std::process::id()));
                let w: Vec<u16> = f.to_string_lossy().encode_utf16().chain([0]).collect();
                let calidad = 100;
                let p = Parametros { cuantos: 1, guid: Guid(0x1D5BE4B5, 0xFA4A, 0x452D, [0x9C, 0xDD, 0x5D, 0xB3, 0x51, 0x05, 0xE7, 0xEB]), numero: 1, tipo: 4, valor: &calidad };
                GdipSaveImageToFile(b, w.as_ptr(), &c.clsid, if mime == "image/jpeg" { &p } else { std::ptr::null() });
                let r = std::fs::read(&f).or_else(|_| throw("GDI+ no ha escrito la imagen."));
                let _ = std::fs::remove_file(&f); r
            }
        };
        GdipDisposeImage(b); GdiplusShutdown(token);
        res
    }
}
#[cfg(not(windows))]
pub fn Photo_guarda(_: &Photo, _: &str) -> R<Vec<u8>> { throw("Las imágenes solo se guardan en Windows.") }
trait DeFuncion { fn de_(t: &dyn Data) -> (f64, f64); }
impl DeFuncion for Function { fn de_(t: &dyn Data) -> (f64, f64) { let f = <Function as crate::clases::Clase>::de(t).unwrap(); (f.xmin, f.xmax) } }
trait Gradas { fn intervalTiers(&self) -> Vec<&dyn Data>; }
impl Gradas for TextGrid { fn intervalTiers(&self) -> Vec<&dyn Data> { self.tiers.as_ref().map_or(vec![], |t| t.items.iter().map(|x| &**x).collect()) } }
#[derive(Clone, Copy)]
pub enum Forma { Texto, Corto, Binario }
pub fn Data_guarda(me: &dyn Data, f: &str, forma: Forma) -> R<Vec<u8>> {
    match forma { Forma::Binario => write_to_binary(me), Forma::Texto | Forma::Corto => write_to_text(me, matches!(forma, Forma::Texto), codificacion(), cfg!(windows)) }
        .context(|| format!("{}: not written to {} file “{f}”.", messageName(me), match forma { Forma::Binario => "binary", Forma::Texto => "text", Forma::Corto => "short text" }))
}
pub fn escribe(c: &mut Ctx, que: &str, hace: impl FnOnce(&mut Ctx, &str) -> R<Vec<u8>>) -> R<()> { escribe_en(c, &format!("save the selected {que}"), hace) }
/// Escribe el archivo pedido, y solo ese, si el guion es de confianza.
pub fn escribe_en(c: &mut Ctx, que: &str, hace: impl FnOnce(&mut Ctx, &str) -> R<Vec<u8>>) -> R<()> {
    let f = c.a.s("file").to_string(); c.p.Melder_checkTrust(&format!("{que}\n“{f}”"))?;
    let b = hace(c, &f)?; c.h.escribe_bytes(&f, &b)
}
pub fn apunta(t: &mut Tabla) {
    fn sonidos(c: &Ctx) -> Vec<Sound> { c.todos::<Sound>().iter().map(|x| ver::<Sound>(&x.0).clone()).collect() }
    macro_rules! juntos { ($($n:literal $que:literal $t:ident $b:literal)*) => { $(t.insert($n, |c| escribe(c, concat!("Sound object(s) to the ", $que, " file"), |c, f| { let v = sonidos(c); concatena(&v.iter().collect::<Vec<_>>(), f, Tipo::$t, $b) }));)* } }
    juntos!("SAVE_ALL__Sound_saveAs24BitWavFile" "24-bit WAV" Wav 24 "SAVE_ALL__Sound_saveAs32BitWavFile" "32-bit WAV" Wav 32 "SAVE_ALL__Sound_saveAsAifcFile" "AIFC" Aifc 16 "SAVE_ALL__Sound_saveAsAiffFile" "AIFF" Aiff 16 "SAVE_ALL__Sound_saveAsFlacFile" "FLAC" Flac 16
        "SAVE_ALL__Sound_saveAsNextSunFile" "NeXT/Sun" NextSun 16 "SAVE_ALL__Sound_saveAsNistFile" "NIST" Nist 16 "SAVE_ALL__Sound_saveAsSunAudioFile" "NeXT/Sun" NextSun 16 "SAVE_ALL__Sound_saveAsWavFile" "WAV" Wav 16);
    macro_rules! estereo { ($($n:literal $que:literal $t:ident)*) => { $(t.insert($n, |c| escribe(c, concat!("Sound objects to the stereo ", $que, " file"), |c, f| { let v = sonidos(c); Sound_saveAsAudioFile(&Sounds_combineToStereo(&v.iter().collect::<Vec<_>>())?, f, Tipo::$t, 16) }));)* } }
    estereo!("SAVE_ALL__Sound_saveAsStereoAifcFile" "AIFC" Aifc "SAVE_ALL__Sound_saveAsStereoAiffFile" "AIFF" Aiff "SAVE_ALL__Sound_saveAsStereoFlacFile" "FLAC" Flac "SAVE_ALL__Sound_saveAsStereoNextSunFile" "NeXT/Sun" NextSun "SAVE_ALL__Sound_saveAsStereoNistFile" "NIST" Nist "SAVE_ALL__Sound_saveAsStereoWavFile" "WAV" Wav);
    macro_rules! crudo { ($($n:literal $que:literal $b:literal $a:literal)*) => { $(t.insert($n, |c| escribe(c, concat!("Sound object to the raw ", $que, " sound file"), |c, f| Sound_saveAsRawSoundFile(&ver::<Sound>(&c.uno::<Sound>().0), f, ($b, $a))));)* } }
    crudo!("SAVE_ONE__Sound_saveAsRaw8bitSignedFile" "8-bit signed" 8 false "SAVE_ONE__Sound_saveAsRaw8bitUnsignedFile" "8-bit unsigned" -8 false "SAVE_ONE__Sound_saveAsRaw16bitBigEndianFile" "16-bit big-endian" 16 true "SAVE_ONE__Sound_saveAsRaw16bitLittleEndianFile" "16-bit little-endian" 16 false
        "SAVE_ONE__Sound_saveAsRaw24bitBigEndianFile" "24-bit big-endian" 24 true "SAVE_ONE__Sound_saveAsRaw24bitLittleEndianFile" "24-bit little-endian" 24 false "SAVE_ONE__Sound_saveAsRaw32bitBigEndianFile" "32-bit big-endian" 32 true "SAVE_ONE__Sound_saveAsRaw32bitLittleEndianFile" "32-bit little-endian" 32 false);
    macro_rules! uno { ($($n:literal $c:ident $que:literal |$me:ident, $f:ident| $e:expr;)*) => { $(t.insert($n, |c| escribe(c, $que, |c, $f| { let o_ = c.uno::<$c>().0; let $me = &*ver::<$c>(&o_); $e }));)* } }
    uno! {
        "SAVE_ONE__Sound_saveAsSesamFile" Sound "Sound object to the Sesam file" |me, f| Sound_saveAsSesamFile(me, f);
        "SAVE_ONE__Sound_saveAsKayFile" Sound "Sound object to the Kay sound file" |me, f| Sound_saveAsKayFile(me, f);
        "SAVE_ONE__Table_writeToTabSeparatedFile" Table "Table object to the tab-separated file" |me, f| Table_separada(me, '\t', false).context(|| format!("{}: not written to tab-separated file.", messageName(me)));
        "SAVE_ONE__Table_writeToCommaSeparatedFile" Table "Table object to the comma-separated file" |me, f| Table_separada(me, ',', true);
        "SAVE_ONE__Table_writeToSemicolonSeparatedFile" Table "Table object to the semicolon-separated file" |me, f| Table_separada(me, ';', true);
        "SAVE_TableOfReal_writeToHeaderlessSpreadsheetFile" TableOfReal "TableOfReal object to the headerless spreadsheet file" |me, f| Ok(TableOfReal_writeToHeaderlessSpreadsheetFile(me));
        "SAVE_ONE__OTGrammar_writeToHeaderlessSpreadsheetFile" OTGrammar "OTGrammar object to the spreadsheet file" |me, f| Ok(OTGrammar_writeToHeaderlessSpreadsheetFile(me));
        "SAVE_Photo_saveAsAppleIconFile" Photo "Photo object to the Apple icon file" |me, f| Photo_guarda(me, "image/ICNS");
        "SAVE_Photo_saveAsGIF" Photo "Photo object to the GIF file" |me, f| Photo_guarda(me, "image/gif");
        "SAVE_Photo_saveAsJPEG" Photo "Photo object to the JPEG file" |me, f| Photo_guarda(me, "image/jpeg");
        "SAVE_Photo_saveAsJPEG2000" Photo "Photo object to the JPEG-2000 file" |me, f| Photo_guarda(me, "image/jpeg2000");
        "SAVE_Photo_saveAsPNG" Photo "Photo object to the PNG file" |me, f| Photo_guarda(me, "image/png");
        "SAVE_Photo_saveAsTIFF" Photo "Photo object to the TIFF file" |me, f| Photo_guarda(me, "image/tiff");
        "SAVE_Photo_saveAsWindowsBitmapFile" Photo "Photo object to the Windows bitmap file" |me, f| Photo_guarda(me, "image/bmp");
        "SAVE_Photo_saveAsWindowsIconFile" Photo "Photo object to the Windows icon file" |me, f| Photo_guarda(me, "image/icon");
        "SAVE_Matrix_writeToMatrixTextFile" Matrix "Matrix object to the matrix text file" |me, f| Ok(Matrix_writeToMatrixTextFile(me));
        "SAVE_Matrix_writeToHeaderlessSpreadsheetFile" Matrix "Matrix object to the headerless spreadsheet file" |me, f| Ok(Matrix_writeToHeaderlessSpreadsheetFile(me));
        "SAVE_PitchTier_writeToPitchTierSpreadsheetFile" PitchTier "PitchTier object to the spreadsheet file" |me, f| Ok(PitchTier_hoja(me, true));
        "SAVE_PitchTier_writeToHeaderlessSpreadsheetFile" PitchTier "PitchTier object to the headerless spreadsheet file" |me, f| Ok(PitchTier_hoja(me, false));
        "SAVE_IntervalTier_writeToXwaves" IntervalTier "IntervalTier object to the Xwaves label file" |me, f| Ok(IntervalTier_writeToXwaves(me));
        "SAVE_TextGrid_writeToChronologicalTextFile" TextGrid "TextGrid object to the chronological text file" |me, f| Ok(TextGrid_writeToChronologicalTextFile(me));
        "SAVE_Strings_writeToRawTextFile" Strings "Strings object to the raw text file" |me, f| Ok(Strings_writeToRawTextFile(me));
        "SAVE_Manipulation_writeToBinaryFileWithoutSound" Manipulation "Manipulation object to the sound-less binary file" |me, f| { let mut m = me.clone(); m.sound = None; Data_guarda(&m, f, Forma::Binario).context(|| format!("{}: not saved to binary file.", messageName(me))) };
        "SAVE_Manipulation_writeToTextFileWithoutSound" Manipulation "Manipulation object to the sound-less text file" |me, f| { let mut m = me.clone(); m.sound = None; Data_guarda(&m, f, Forma::Texto).context(|| format!("{}: not saved to text file.", messageName(me))) };
    }
    // Praat escribe estos tres sin pedir confianza; aquí se pide.
    macro_rules! datos { ($($n:literal $que:literal $f:ident)*) => { $(t.insert($n, |c| escribe(c, concat!("object(s) to the ", $que, " file"), |c, f| {
        let v = c.h.seleccion(); if v.len() == 1 { return Data_guarda(&**v[0].1.borrow(), f, Forma::$f) }
        let mut m = Collection::default(); for x in &v { let mut y = x.1.borrow().data_copy(); y.thing_mut().name = Some(x.2.clone()); m.items.push(y) } Data_guarda(&m, f, Forma::$f)
    }));)* } }
    datos!("SAVE_Data_writeToTextFile" "text" Texto "SAVE_Data_writeToShortTextFile" "short text" Corto "SAVE_Data_writeToBinaryFile" "binary" Binario);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anfitrion::Ventana;
    use praat_interprete::Praat;
    use std::rc::Rc;

    fn utf16(s: &str) -> Vec<u8> {
        [0xfe, 0xff].into_iter().chain(s.encode_utf16().flat_map(u16::to_be_bytes)).collect()
    }

    #[test]
    fn ajustes_de_escritura_controlan_bytes_de_strings_y_objetos() {
        let mut p = Praat::new(Rc::new(Ventana::new()));
        let cadenas = Strings_createFromTexts(&["café".into()]).unwrap();
        let salto = if cfg!(windows) { "\r\n" } else { "\n" };
        let linea = format!("café{salto}");
        fija_codificacion_texto("UTF-8").unwrap();
        assert_eq!(Strings_writeToRawTextFile(&cadenas), linea.as_bytes());
        let binario = Data_guarda(&cadenas, "cadenas.bin", Forma::Binario).unwrap();
        let texto_largo = Data_guarda(&cadenas, "cadenas.txt", Forma::Texto).unwrap();
        let texto_corto = Data_guarda(&cadenas, "cadenas.txt", Forma::Corto).unwrap();
        for ajuste in ["UTF-16", "try ASCII, then UTF-16"] {
            p.praat_executeScriptFromText(&format!("Text writing settings: \"{ajuste}\"\n")).unwrap();
            assert_eq!(codificacion_texto(), ajuste);
            assert_eq!(Strings_writeToRawTextFile(&cadenas), utf16(&linea));
            for (forma, original) in [(Forma::Texto, &texto_largo), (Forma::Corto, &texto_corto)] {
                let esperado = utf16(std::str::from_utf8(original).unwrap());
                assert_eq!(Data_guarda(&cadenas, "cadenas.txt", forma).unwrap(), esperado);
            }
        }
        p.praat_executeScriptFromText("Text writing settings: \"try ISO Latin-1, then UTF-16\"\n").unwrap();
        assert_eq!(Strings_writeToRawTextFile(&cadenas), [&b"caf\xe9"[..], salto.as_bytes()].concat());
        let fuera_de_latin1 = Strings_createFromTexts(&["ā".into()]).unwrap();
        assert_eq!(Strings_writeToRawTextFile(&fuera_de_latin1), utf16(&format!("ā{salto}")));
        assert_eq!(Data_guarda(&cadenas, "cadenas.bin", Forma::Binario).unwrap(), binario);
        fija_codificacion_texto("UTF-8").unwrap();
    }

    #[test]
    fn formatos_escritos_con_fprintf_conservan_sus_bytes() {
        let matriz = Matrix_createSimple(1, 1).unwrap();
        fija_codificacion_texto("UTF-8").unwrap();
        let archivo = Matrix_writeToMatrixTextFile(&matriz);
        let hoja = Matrix_writeToHeaderlessSpreadsheetFile(&matriz);
        fija_codificacion_texto("UTF-16").unwrap();
        assert_eq!(Matrix_writeToMatrixTextFile(&matriz), archivo);
        assert_eq!(Matrix_writeToHeaderlessSpreadsheetFile(&matriz), hoja);
        fija_codificacion_texto("UTF-8").unwrap();
    }
}

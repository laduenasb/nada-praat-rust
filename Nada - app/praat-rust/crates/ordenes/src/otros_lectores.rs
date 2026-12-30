// SPDX-License-Identifier: GPL-3.0-or-later
//! Reconocedores de otros formatos: EEG/EEG.cpp (Paul Boersma: BDF y EDF), dwtools/Sound_extensions.cpp (CMU), LPC/Formant_extensions.cpp (HTK),
//! dwtools/Matrix_extensions.cpp (IDX) y sensors (Carstens), de David Weenink.
use crate::{contexto::Ctx, dw::*, fon::*, comun::*};
use praat_melder::{ftoa::atof, throw, Context, R};
use praat_objetos::{clases::*, thing::Data};

type Leido = R<Option<Box<dyn Data>>>;
fn si<T: Data>(x: R<T>) -> Leido { x.map(|x| Some(Box::new(x) as Box<dyn Data>)) }
const FIN: &str = "Reached end of file while trying to read a signed 16-bit integer.";
fn trozo<const N: usize>(d: &[u8], p: usize) -> R<[u8; N]> { match d.get(p..p + N) { Some(x) => Ok(x.try_into().unwrap()), None => throw(FIN) } }
fn a32(d: &[u8], p: usize) -> i64 { i32::from_be_bytes(d[p..p + 4].try_into().unwrap()) as i64 }
fn a16(d: &[u8], p: usize) -> i64 { i16::from_be_bytes(d[p..p + 2].try_into().unwrap()) as i64 }

pub fn IDXFormattedMatrixFileRecognizer(_: &mut Ctx, f: &str, d: &[u8]) -> Leido {
    use praat_algoritmos::dwtools::Matrix_extensions as m;
    if m::IDXFormattedMatrixFileRecognizer(d) { si(m::Matrix_readFromIDXFormatFile(d, &format!("“{f}”"))) } else { Ok(None) }
}
pub fn cmuAudioFileRecognizer(_: &mut Ctx, f: &str, d: &[u8]) -> Leido {
    if d.len() < 12 || d[0] != 6 || d[1] != 0 { return Ok(None) }
    si((|| {
        let n2 = |p: usize| i16::from_le_bytes([d[p], d[p + 1]]);
        if n2(4) != 1 { return throw("Incorrect number of channels.") }
        if n2(6) <= 0 { return throw("Incorrect sampling frequency.") }
        let n = i32::from_le_bytes(d[8..12].try_into().unwrap());
        if n <= 0 { return throw("Incorrect number of samples.") }
        let mut me = Sound_createSimple(1, n as f64 / 16000.0, 16000.0)?;
        // i2read: 32768 valores por unidad
        for i in 1..=me.nx { me.z[(1, i as usize)] = i16::from_le_bytes(trozo(d, 10 + 2 * i as usize).context(|| "Signed integer not read from 2 bytes in binary file.".into())?) as f64 / 32768.0 }
        Ok(me)
    })().context(|| format!("Sound not read from CMU audio file “{f}”.")))
}
pub fn xlsxFileRecognizer(_: &mut Ctx, f: &str, d: &[u8]) -> Leido { if d.len() >= 5 && d.starts_with(b"PK\x03\x04") { si(crate::xlsx::Table_readFromXLSXFile(f, d)) } else { Ok(None) } }
fn carstens(d: &[u8]) -> Option<bool> {
    let h = &d[..d.len().min(512)]; let h = &h[..h.iter().position(|b| *b == 0).unwrap_or(h.len())];
    let hay = |x: &[u8]| h.windows(x.len()).any(|w| w == x);
    if d.len() > 69 && h.starts_with(b"AG50xDATA_V00") && hay(b"NumberOfChannels=") && hay(b"SamplingFrequencyHz=") { Some(hay(b"Calf_Channel_0")) } else { None }
}
pub fn CarstensEMA50xV3PosFileRecognizer(_: &mut Ctx, _: &str, d: &[u8]) -> Leido { if carstens(d) == Some(false) { si(praat_algoritmos::sensors::EMA::EMA_readFromCarstensEMA50xPosFile(d)) } else { Ok(None) } }
pub fn CarstensEMA50xV3AmpFileRecognizer(_: &mut Ctx, _: &str, d: &[u8]) -> Leido { if carstens(d) == Some(true) { si(praat_algoritmos::sensors::EMArawData::EMArawData_readFromCarstensEMA50xAmpFile(d)) } else { Ok(None) } }
pub fn HTKParameterFileRecognizer(_: &mut Ctx, f: &str, d: &[u8]) -> Leido {
    if d.len() < 12 { return Ok(None) }
    let (marcos, periodo, largo) = (a32(d, 0), a32(d, 4), a16(d, 8));
    if marcos <= 0 || periodo <= 0 || largo <= 0 || largo % 2 != 0 || d.len() as i64 != marcos * largo + 12 || !f.to_lowercase().ends_with(".fb") || a16(d, 10) != 9 || largo % 8 != 0 { return Ok(None) }
    let n = largo / 8;
    si((|| {
        let mut me = Formant_create(0.0, marcos as f64 * 0.01, marcos, 0.01, 0.01, n)?;
        let mut p = 12;
        for m in &mut me.frames {
            let mut r = || { let x = f32::from_be_bytes(d[p..p + 4].try_into().unwrap()) as f64 * 1000.0; p += 4; x };
            m.numberOfFormants = n; m.formant = vec![Default::default(); n as usize];
            for x in &mut m.formant { x.frequency = r() }
            for x in &mut m.formant { x.bandwidth = r() }
        }
        Ok(me)
    })().context(|| format!("Formant not read from HTK parameter file “{f}”.")))
}
pub fn bdfFileRecognizer(_: &mut Ctx, f: &str, d: &[u8]) -> Leido {
    let g = f.to_lowercase();
    if d.len() < 512 || !g.ends_with(".bdf") && !g.ends_with(".edf") { return Ok(None) }
    si(EEG_readFromBdfFile(d).context(|| "BDF file not read.".into()))
}
const CON32: &str = "Fp1 AF3 F7 F3 FC1 FC5 T7 C3 CP1 CP5 P7 P3 Pz PO3 O1 Oz O2 PO4 P4 P8 CP6 CP2 C4 T8 FC6 FC2 F4 F8 AF4 Fp2 Fz Cz";
const CON64: &str = "Fp1 AF7 AF3 F1 F3 F5 F7 FT7 FC5 FC3 FC1 C1 C3 C5 T7 TP7 CP5 CP3 CP1 P1 P3 P5 P7 P9 PO7 PO3 O1 Iz Oz POz Pz CPz Fpz Fp2 AF8 AF4 AFz Fz F2 F4 F6 F8 FT8 FC6 FC4 FC2 FCz Cz C2 C4 C6 T8 TP8 CP6 CP4 CP2 P2 P4 P6 P8 P10 PO8 PO4 O2";
fn EEG_readFromBdfFile(d: &[u8]) -> R<EEG> {
    let mut p = 0;
    // fread: si falta archivo, queda lo que hubiera en el búfer; aquí, ceros.
    let mut lee = |n: usize| -> Vec<u8> { let x = d.get(p..).unwrap_or(&[]); let mut r = x[..x.len().min(n)].to_vec(); r.resize(n, 0); p += n; r };
    let texto = |x: &[u8]| x.iter().take_while(|b| **b != 0).map(|b| *b as char).collect::<String>();
    let atol = |x: &[u8]| -> i64 { let t = texto(x); let t = t.trim_start(); let (s, t) = if let Some(y) = t.strip_prefix('-') { (-1, y) } else { (1, t.strip_prefix('+').unwrap_or(t)) }; s * t.chars().take_while(|c| c.is_ascii_digit()).fold(0i64, |n, c| n.saturating_mul(10).saturating_add(c as i64 - '0' as i64)) };
    let is24bit = lee(8)[0] == 255;
    lee(176);
    let cabecera = atol(&lee(8)); lee(44);
    let marcos = atol(&lee(8)); let dura = atof(&texto(&lee(8))); let n = atol(&lee(4));
    if cabecera != (n + 1) * 256 { return throw(format!("Number of bytes in header record ({cabecera}) doesn't match number of channels ({n}).")) }
    if n < 1 { return throw("No channels.") }   // aquí Praat lee fuera de los datos
    let mut nombres = Vec::new();
    for _ in 0..n {
        let mut x = lee(16); while x.last() == Some(&b' ') { x.pop(); }
        let x = &x[..x.iter().position(|b| *b == 0).unwrap_or(x.len())];
        match std::str::from_utf8(x) { Ok(t) => nombres.push(Some(t.to_string())), Err(_) => return throw("Text is not valid UTF-8; please try a different text input encoding.") }
    }
    let letras = nombres.last().unwrap().as_deref() == Some("EDF Annotations");
    for _ in 0..n { lee(80); }
    for _ in 0..n { lee(8); }
    let mut v = || (0..n).map(|_| atof(&texto(&lee(8)))).collect::<Vec<f64>>();
    let fisico = v(); v(); let digital = v(); v();
    for _ in 0..n { lee(80); }
    let (mut muestras, mut fs) = (0, f64::NAN);
    for canal in 1..=n {
        let k = atol(&lee(8));
        if fs.is_nan() { muestras = k; fs = k as f64 / dura }
        if k as f64 / dura != fs { return throw(format!("Number of samples per data record in channel {canal} ({k}) doesn't match sampling frequency of channel 1 ({}).", praat_melder::ftoa::double(fs))) }
    }
    for _ in 0..n { lee(32); }
    let dura = marcos as f64 * dura;
    let mut him = EEG_create(0.0, dura)?;
    him.numberOfChannels = n;
    let mut me = Sound_createSimple(n, dura, fs)?;
    if me.nx != muestras * marcos { return throw("Assertion failed: my nx == numberOfSamplesPerDataRecord * numberOfDataRecords") }
    let ancho = if is24bit { 3 } else { 2 };
    let mut b = vec![0u8; 3 * muestras as usize];
    for m in 0..marcos { for canal in 1..=n {
        let mut factor = if canal == n { 1.0 } else { fisico[u(canal)] / digital[u(canal)] };
        if canal < n - EEG_getNumberOfExtraSensors(&him) { factor /= 1000000.0 }
        // Al final del archivo queda lo del bloque anterior, como en Praat.
        let x = d.get(p..).unwrap_or(&[]); let k = x.len().min(ancho * muestras as usize); b[..k].copy_from_slice(&x[..k]); p += k;
        for i in 0..muestras as usize {
            let y = &b[ancho * i..ancho * (i + 1)];
            let e = if is24bit { i32::from_le_bytes([0, y[0], y[1], y[2]]) >> 8 } else { i16::from_le_bytes([y[0], y[1]]) as i32 };
            me.z[(canal as usize, (m * muestras) as usize + i + 1)] = e as f64 * factor;
        }
    } }
    let estado: Vec<u32> = (1..=me.nx as usize).map(|i| me.z[(n as usize, i)] as i32 as u32).collect();
    let bits = if estado.iter().any(|v| v & 0xff00 != 0) { 16 } else { 8 };
    let thee;
    if letras {
        let mut g = TextGrid_create(0.0, dura, "Mark Trigger", "Mark Trigger")?;
        let (mut l, mut t) = (String::new(), f64::NAN);
        for (i, v) in estado.iter().enumerate() { for byte in 0..bits / 8 {
            let k = if byte == 0 { v & 0xff } else { (v & 0xff00) >> 8 };
            if k != 0 && k != 20 { l.push(char::from_u32(k).unwrap()); continue }
            if l.is_empty() { continue }
            if let Some(resto) = l.strip_prefix('+') {
                if !t.is_nan() { TextGrid_insertPoint(&mut g, 1, t, "").context(|| format!("Did not insert empty mark ({l}) on Mark tier."))? }
                t = Melder_atof(resto);
            } else {
                if t.is_nan() { return throw(format!("Undefined time for label at sample {}.", i + 1)) }
                // Aquí Praat borra los errores de los disparos repetidos.
                if let Some(x) = l.strip_prefix("Trigger-") { let _ = TextGrid_insertPoint(&mut g, 2, t, x); }
                else { TextGrid_insertPoint(&mut g, 1, t, &l).context(|| format!("Did not insert mark ({l}) on Trigger tier."))? }
                t = f64::NAN;
            }
            l.clear();
        } }
        if !t.is_nan() { TextGrid_insertPoint(&mut g, 1, t, "")? }
        thee = g;
    } else {
        let s: Vec<String> = (1..=bits).map(|i| format!("S{i}")).collect();
        let mut g = TextGrid_create(0.0, dura, &s.join(" "), "")?;
        for bit in 1..=bits {
            let k = 1u32 << (bit - 1); let mut antes = 0; let mut tramos = 1;
            for (i, v) in estado.iter().enumerate() {
                if (v ^ antes) & k != 0 {
                    let t = if i == 0 { 0.0 } else { fma(i as f64 + 1.0 - 1.5, me.dx, me.x1) };
                    if t != 0.0 { TextGrid_insertBoundary(&mut g, bit, t)?; tramos += 1 }
                    if v & k != 0 { TextGrid_setIntervalText(&mut g, bit, tramos, "1")? }
                }
                antes = *v;
            }
        }
        thee = g;
    }
    him.channelNames = nombres; him.sound = Some(Box::new(me)); him.textgrid = Some(Box::new(thee));
    let l = match EEG_getNumberOfCapElectrodes(&him) { 32 => CON32, 64 => CON64, _ => "" };
    for (i, x) in l.split_whitespace().enumerate() { EEG_setChannelName(&mut him, i as i64 + 1, x) }
    Ok(him)
}

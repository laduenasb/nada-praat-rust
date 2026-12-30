// SPDX-License-Identifier: GPL-3.0-or-later
//! sensors/EMA.cpp (David Weenink 2020): archivos .pos de Carstens AG50x. Los archivos llegan ya leídos.
use crate::comun::*;
use crate::fon::Sampled_init;
use praat_numeros::*;
use praat_objetos::clases::{EMA_Frame, EMAsensor_Frame, EMA};

pub struct Cabecera { pub headerSizeBytes: usize, pub numberOfSensors: integer, pub samplingFrequencyHz: integer, pub numberOfBytesInLines1234: usize }
/// atoi: los dígitos del principio.
pub(super) fn atoi(s: &[u8]) -> integer {
    let s = s.trim_ascii_start();
    let (signo, s) = match s.first() { Some(b'-') => (-1, &s[1..]), Some(b'+') => (1, &s[1..]), _ => (1, s) };
    signo * s.iter().take_while(|c| c.is_ascii_digit()).fold(0, |n, c| n * 10 + (c - b'0') as integer)
}
pub(super) fn f32LE(b: &[u8], p: usize) -> f64 { f32::from_le_bytes(b[p..p + 4].try_into().unwrap()) as f64 }
pub fn CarstensEMA_processHeader(archivo: &[u8]) -> R<Cabecera> {
    (|| {
        let mut it = archivo.split(|&c| c == b'\n');
        let mut linea = || it.next().unwrap_or(b"");
        let (l1, l2, l3, l4) = (linea(), linea(), linea(), linea());
        require(l1.len() == 14, || format!("Line 1 should have 14 characters and not {}.", l1.len()))?;
        require(l1.starts_with(b"AG50xDATA_V00"), || "Not a Carstens AG50x file.".into())?;
        let version = l1[13] as integer - b'0' as integer;
        require(version > 0 && version < 4, || "Unknown version number.".into())?;
        require(l2.len() == 8, || format!("Line 2 should have 8 characters and not {}.", l2.len()))?;
        require(17 < l3.len(), || format!("Line 3 should at least have 17 characters and not {}.", l3.len()))?;
        require(l3.starts_with(b"NumberOfChannels="), || "We expected 'NumberOfChannels='.".into())?;
        let numberOfSensors = atoi(&l3[17..]);
        require(numberOfSensors <= 24, || format!("The number of sensors ({numberOfSensors}) should not exceed 24."))?;
        require(20 < l4.len(), || format!("Line 4 should at least have 20 characters and not {}.", l4.len()))?;
        require(l4.starts_with(b"SamplingFrequencyHz="), || "We expected 'SamplingFrequencyHz='.".into())?;
        let c = Cabecera { headerSizeBytes: atoi(l2).max(0) as usize, numberOfSensors, samplingFrequencyHz: atoi(&l4[20..]), numberOfBytesInLines1234: 14 + 8 + l3.len() + l4.len() + 4 };
        // Praat no lo comprueba
        require(numberOfSensors > 0 && c.samplingFrequencyHz > 0 && c.headerSizeBytes <= archivo.len(), || "Invalid header.".into())?;
        Ok(c)
    })().context(|| "Cannot read the common header part.".into())
}
pub fn EMA_readFromCarstensEMA50xPosFile(archivo: &[u8]) -> R<EMA> {
    let c = CarstensEMA_processHeader(archivo).context(|| "Carstens EMA50x pos file not read.".into())?;
    let datos = &archivo[c.headerSizeBytes..];
    let marco = c.numberOfSensors as usize * 7 * 4;
    let n = datos.len() / marco;
    let dt = 1.0 / c.samplingFrequencyHz as f64;
    let mut me = EMA_create(0.0, n as f64 * dt, c.numberOfSensors, n as integer, dt, 0.5 * dt);
    for (b, f) in datos.chunks_exact(marco).zip(&mut me.emaFrames) {
        f.numberOfSensors = c.numberOfSensors;
        f.sensorFrames = b.chunks_exact(28).map(|s| EMAsensor_Frame { x: f32LE(s, 0), y: f32LE(s, 4), z: f32LE(s, 8), phi: f32LE(s, 12), theta: f32LE(s, 16) }).collect();
    }
    Ok(me)
}
pub fn EMA_create(tmin: f64, tmax: f64, numberOfSensors: integer, numberOfFrames: integer, dt: f64, t1: f64) -> EMA {
    let mut me = EMA::default();
    Sampled_init(&mut me, tmin, tmax, numberOfFrames, dt, t1);
    me.numberOfSensors = numberOfSensors;
    // Praat deja los nombres sin crear y se detiene al copiar o guardar el EMA; aquí quedan vacíos.
    me.sensorNames = vec![None; numberOfSensors as usize];
    me.emaFrames = vec![EMA_Frame::default(); numberOfFrames as usize];
    me
}

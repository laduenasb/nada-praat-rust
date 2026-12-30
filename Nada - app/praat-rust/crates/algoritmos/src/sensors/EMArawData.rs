// SPDX-License-Identifier: GPL-3.0-or-later
//! sensors/EMArawData.cpp (David Weenink 2020): archivos .amp de Carstens AG50x.
use super::EMA::{atoi, f32LE, CarstensEMA_processHeader};
use crate::comun::*;
use crate::fon::Sampled_init;
use praat_numeros::*;
use praat_objetos::clases::{EMATransmitter_Frame, EMArawData, EMArawData_Frame};

pub fn EMArawData_readFromCarstensEMA50xAmpFile(archivo: &[u8]) -> R<EMArawData> {
    (|| {
        const T: usize = 9;
        const MARCA: &[u8] = b"Calf_Channel_";
        let c = CarstensEMA_processHeader(archivo)?;
        let (h, datos) = archivo.split_at(c.headerSizeBytes);
        let h = &h[..h.len().saturating_sub(1)];   // Praat pone un 0 en el último
        let mut p = h[c.numberOfBytesInLines1234.min(h.len())..].windows(MARCA.len()).position(|w| w == MARCA).map(|p| p + c.numberOfBytesInLines1234)
            .ok_or_else(|| praat_melder::MelderError("The calibration part is missing.".into()))?;
        let marco = c.numberOfSensors as usize * T * 4;
        let n = datos.len() / marco;
        let dt = 1.0 / c.samplingFrequencyHz as f64;
        let mut me = EMArawData_create(0.0, n as f64 * dt, c.numberOfSensors, T as integer, n as integer, dt, 0.5 * dt);
        let hasta = |p: usize, x: u8| h[p.min(h.len())..].iter().position(|&c| c == x).map_or(h.len(), |q| p + q);
        let trozo = |p: usize, q: usize| &h[p.min(h.len())..q.min(h.len()).max(p.min(h.len()))];
        for isensor in 1..=c.numberOfSensors {
            require(trozo(p, p + MARCA.len()) == MARCA, || "We expected 'Calf_Channel_'.".into())?;
            p += MARCA.len();
            let q = hasta(p, b'=');
            let f = atoi(trozo(p, q));
            require(f == isensor - 1, || format!("Wrong sensor number {f})."))?;
            p = q + 3;   // «=[ »
            for t in 1..=T {
                let q = hasta(p, b' ');
                me.sensorCalibrations[(isensor as usize, t)] = praat_melder::ftoa::atof(&String::from_utf8_lossy(trozo(p, q)));
                p = q + 1;
            }
            p += 2;   // «]\n»
        }
        for (b, f) in datos.chunks_exact(marco).zip(&mut me.emaRawDataFrames) {
            f.numberOfSensors = c.numberOfSensors;
            f.transmitterFrames = b.chunks_exact(4 * T).map(|s| EMATransmitter_Frame { numberOfTransmitters: T as integer, amplitudes: (0..T).map(|i| f32LE(s, 4 * i)).collect() }).collect();
        }
        Ok(me)
    })().context(|| "Carstens EMArawData50x amp file not read.".into())
}
pub fn EMArawData_create(tmin: f64, tmax: f64, numberOfSensors: integer, numberOfTransmitters: integer, numberOfFrames: integer, dt: f64, t1: f64) -> EMArawData {
    let mut me = EMArawData::default();
    Sampled_init(&mut me, tmin, tmax, numberOfFrames, dt, t1);
    me.numberOfSensors = numberOfSensors;
    me.numberOfTransmitters = numberOfTransmitters;
    me.emaRawDataFrames = vec![EMArawData_Frame::default(); numberOfFrames as usize];
    me.sensorCalibrations = MAT::zero(numberOfSensors as usize, numberOfTransmitters as usize);
    me
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/Art_Speaker_Delta.cpp. Copyright (C) 1992-2005,2009,2011,2016-2019,2021 Paul Boersma
use super::*;
use praat_objetos::clases::{Speaker};
pub fn Art_Speaker_intoDelta(art: &Art, speaker: &Speaker, T: &mut [Delta_Tube]) {
    let f = speaker.relativeSize * 1e-3;
    let mut xe: Vec<f64> = vec![Default::default(); (30) as usize];
    let mut ye: Vec<f64> = vec![Default::default(); (30) as usize];
    let mut xi: Vec<f64> = vec![Default::default(); (30) as usize];
    let mut yi: Vec<f64> = vec![Default::default(); (30) as usize];
    let mut xmm: Vec<f64> = vec![Default::default(); (30) as usize];
    let mut ymm: Vec<f64> = vec![Default::default(); (30) as usize];
    for itube in 7..=18 {
        T[(itube) as usize].Dyeq = 120.0 * f * (1.0 + art.art[kArt_muscle::LUNGS.0 as usize]);
    }
    {
        let t = 36;
        T[t].Dyeq = f * fma(-3.0, art.art[kArt_muscle::LATERAL_CRICOARYTENOID.0 as usize], fma(3.0, art.art[kArt_muscle::POSTERIOR_CRICOARYTENOID.0 as usize], fma(-10.0, art.art[kArt_muscle::INTERARYTENOID.0 as usize], 5.0)));
        T[t].k1 = speaker.lowerCord.k1 * (1.0 + art.art[kArt_muscle::CRICOTHYROID.0 as usize]);
        T[t].k3 = T[t].k1 * (20.0 / T[t].Dz) * (20.0 / T[t].Dz);
    }
    if speaker.cord.numberOfMasses as i64 >= 2 {
        let t = 37;
        T[t].Dyeq = T[(36) as usize].Dyeq;
        T[t].k1 = speaker.upperCord.k1 * (1.0 + art.art[kArt_muscle::CRICOTHYROID.0 as usize]);
        T[t].k3 = T[t].k1 * (20.0 / T[t].Dz) * (20.0 / T[t].Dz);
    }
    if speaker.cord.numberOfMasses as i64 >= 10 {
        T[(84) as usize].Dyeq = fma(0.75 * 1.0, f, 0.25 * T[(36) as usize].Dyeq);
        T[(85) as usize].Dyeq = fma(0.50 * 1.0, f, 0.50 * T[(36) as usize].Dyeq);
        T[(86) as usize].Dyeq = fma(0.25 * 1.0, f, 0.75 * T[(36) as usize].Dyeq);
        T[(84) as usize].k1 = fma(0.75, 160.0, 0.25 * T[(36) as usize].k1);
        T[(85) as usize].k1 = fma(0.50, 160.0, 0.50 * T[(36) as usize].k1);
        T[(86) as usize].k1 = fma(0.25, 160.0, 0.75 * T[(36) as usize].k1);
        for itube in 84..=86 {
            T[(itube) as usize].k3 = T[(itube) as usize].k1 * (20.0 / T[(itube) as usize].Dz) * (20.0 / T[(itube) as usize].Dz);
        }
    }
    let mut closed: Vec<bool> = vec![Default::default(); (40) as usize];
    Art_Speaker_meshVocalTract(art, speaker, &mut xi, &mut yi, &mut xe, &mut ye, &mut xmm, &mut ymm, &mut closed);
    for itube in 38..=64 {
        let t = (itube) as usize;
        let i = itube - 37;
        let mut dx = xmm[u(i)] - xmm[u(i + 1)];
        let mut dy = ymm[u(i)] - ymm[u(i + 1)];
        T[t].Dxeq = hypot(dx, dy);
        dx = xe[u(i)] - xi[u(i)];
        dy = ye[u(i)] - yi[u(i)];
        T[t].Dyeq = hypot(dx, dy);
        if closed[u(i)] {
            T[t].Dyeq = -T[t].Dyeq;
        }
    }
    T[(51) as usize].Dxeq = T[(50) as usize].Dxeq;
    T[(65) as usize].Dxeq = T[(51) as usize].Dxeq;
    T[(65) as usize].Dyeq = f * fma(-25.0, art.art[kArt_muscle::LEVATOR_PALATINI.0 as usize], 18.0);
    for itube in 1..=89 {
        let t = (itube) as usize;
        T[t].s1 = 5e6 * T[t].Dxeq * T[t].Dzeq;
        T[t].s3 = T[t].s1 / (0.9e-3 * 0.9e-3);
    }
}

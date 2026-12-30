// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/Speaker_to_Delta.cpp. Copyright (C) 1992-2005,2006,2011,2015-2019,2021 Paul Boersma
use super::*;
use praat_objetos::clases::{Speaker};
pub fn Speaker_to_Delta(me: &Speaker) -> Vec<Delta_Tube> {
    let f = me.relativeSize * 1e-3;
    let mut xe: Vec<f64> = vec![Default::default(); (30) as usize];
    let mut ye: Vec<f64> = vec![Default::default(); (30) as usize];
    let mut xi: Vec<f64> = vec![Default::default(); (30) as usize];
    let mut yi: Vec<f64> = vec![Default::default(); (30) as usize];
    let mut xmm: Vec<f64> = vec![Default::default(); (30) as usize];
    let mut ymm: Vec<f64> = vec![Default::default(); (30) as usize];
    let mut dx = 0.0;
    let mut dy = 0.0;
    let mut T = Delta_create(89);
    for itube in 1..=23 {
        let t = (itube) as usize;
        T[t].Dxeq = 10.0 * f;
        T[t].Dx = T[t].Dxeq;
        T[t].Dyeq = 100.0 * f;
        T[t].Dy = T[t].Dyeq;
        T[t].Dzeq = 230.0 * f;
        T[t].Dz = T[t].Dzeq;
        T[t].mass = 10.0 * me.relativeSize * T[t].Dx * T[t].Dz;
        T[t].k1 = 200.0;
        T[t].k3 = 0.0;
        T[t].Brel = 0.8;
        T[t].parallel = 1000.0;
    }
    for itube in 24..=29 {
        let t = (itube) as usize;
        T[t].Dxeq = 10.0 * f;
        T[t].Dx = T[t].Dxeq;
        T[t].Dyeq = 15.0 * f;
        T[t].Dy = T[t].Dyeq;
        T[t].Dzeq = 30.0 * f;
        T[t].Dz = T[t].Dzeq;
        T[t].mass = 10.0 * f;
        T[t].k1 = 40.0;
        T[t].k3 = 0.0;
        T[t].Brel = 0.8;
    }
    for itube in 30..=35 {
        let t = (itube) as usize;
        T[t].Dxeq = 10.0 * f;
        T[t].Dx = T[t].Dxeq;
        T[t].Dyeq = 15.0 * f;
        T[t].Dy = T[t].Dyeq;
        T[t].Dzeq = 16.0 * f;
        T[t].Dz = T[t].Dzeq;
        T[t].mass = 5.0 * f;
        T[t].k1 = 160.0;
        T[t].k3 = 0.0;
        T[t].Brel = 0.8;
    }
    {
        for (itube, Dy, Dz, parallel) in [(7, 120.0, 240.0, 5000.0), (8, 120.0, 240.0, 5000.0), (9, 120.0, 240.0, 5000.0), (10, 120.0, 240.0, 5000.0), (11, 120.0, 240.0, 5000.0), (12, 120.0, 240.0, 5000.0), (13, 120.0, 240.0, 2500.0), (14, 120.0, 240.0, 1250.0), (15, 120.0, 240.0, 640.0), (16, 120.0, 240.0, 320.0), (17, 120.0, 240.0, 160.0), (18, 120.0, 140.0, 80.0), (19, 70.0, 70.0, 40.0), (20, 35.0, 35.0, 20.0), (21, 18.0, 18.0, 10.0), (22, 12.0, 12.0, 5.0), (23, 12.0, 12.0, 3.0), (24, 18.0, 9.0, 2.0), (25, 18.0, 19.0, 2.0)] {
            let t: usize = itube;
            T[t].Dyeq = Dy * f; T[t].Dy = T[t].Dyeq; T[t].Dzeq = Dz * f; T[t].Dz = T[t].Dzeq; T[t].parallel = parallel;
        }
        for itube in 26..=35 {
            let t = (itube) as usize;
            T[t].Dyeq = 11.0 * f;
            T[t].Dy = T[t].Dyeq;
            T[t].Dzeq = 14.0 * f;
            T[t].Dz = T[t].Dzeq;
            T[t].parallel = 1.0;
        }
        for itube in FIRST_TUBE..=18 {
            let t = (itube) as usize;
            T[t].Dxeq = 10.0 * f;
            T[t].Dx = T[t].Dxeq;
            T[t].mass = 10.0 * me.relativeSize * T[t].Dx * T[t].Dz;
            T[t].k1 = 1e5 * T[t].Dx * T[t].Dz;
            T[t].k3 = 0.0;
            T[t].Brel = 1.0;
        }
        for itube in 19..=35 {
            let t = (itube) as usize;
            T[t].Dxeq = 10.0 * f;
            T[t].Dx = T[t].Dxeq;
            T[t].mass = 3.0 * me.relativeSize * T[t].Dx * T[t].Dz;
            T[t].k1 = 10e5 * T[t].Dx * T[t].Dz;
            T[t].k3 = 0.0;
            T[t].Brel = 1.0;
        }
    }
    {
        let t = 36;
        T[t].Dxeq = me.lowerCord.thickness;
        T[t].Dx = T[t].Dxeq;
        T[t].Dyeq = 0.0;
        T[t].Dy = T[t].Dyeq;
        T[t].Dzeq = me.cord.length;
        T[t].Dz = T[t].Dzeq;
        T[t].mass = me.lowerCord.mass;
        T[t].k1 = me.lowerCord.k1;
        T[t].k3 = T[t].k1 * (20.0 / T[t].Dz) * (20.0 / T[t].Dz);
        T[t].Brel = 0.2;
    }
    if me.cord.numberOfMasses as i64 >= 2 {
        let t = 37;
        T[t].Dxeq = me.upperCord.thickness;
        T[t].Dx = T[t].Dxeq;
        T[t].Dyeq = 0.0;
        T[t].Dy = T[t].Dyeq;
        T[t].Dzeq = me.cord.length;
        T[t].Dz = T[t].Dzeq;
        T[t].mass = me.upperCord.mass;
        T[t].k1 = me.upperCord.k1;
        T[t].k3 = T[t].k1 * (20.0 / T[t].Dz) * (20.0 / T[t].Dz);
        T[t].Brel = 0.2;
        T[(36) as usize].k1right1 = 1.0;
        T[t].k1left1 = T[(36) as usize].k1right1;
    }
    if me.cord.numberOfMasses as i64 == 10 {
        T[(79) as usize].Dxeq = 8.0 * f;
        T[(79) as usize].Dx = T[(79) as usize].Dxeq;
        T[(80) as usize].Dxeq = 7.0 * f;
        T[(80) as usize].Dx = T[(80) as usize].Dxeq;
        T[(81) as usize].Dxeq = 6.0 * f;
        T[(81) as usize].Dx = T[(81) as usize].Dxeq;
        T[(82) as usize].Dxeq = 5.0 * f;
        T[(82) as usize].Dx = T[(82) as usize].Dxeq;
        T[(83) as usize].Dxeq = 4.0 * f;
        T[(83) as usize].Dx = T[(83) as usize].Dxeq;
        T[(84) as usize].Dxeq = fma(0.75 * 4.0, f, 0.25 * me.lowerCord.thickness);
        T[(84) as usize].Dx = T[(84) as usize].Dxeq;
        T[(85) as usize].Dxeq = fma(0.50 * 4.0, f, 0.50 * me.lowerCord.thickness);
        T[(85) as usize].Dx = T[(85) as usize].Dxeq;
        T[(86) as usize].Dxeq = fma(0.25 * 4.0, f, 0.75 * me.lowerCord.thickness);
        T[(86) as usize].Dx = T[(86) as usize].Dxeq;
        T[(79) as usize].Dyeq = 11.0 * f;
        T[(79) as usize].Dy = T[(79) as usize].Dyeq;
        T[(80) as usize].Dyeq = 7.0 * f;
        T[(80) as usize].Dy = T[(80) as usize].Dyeq;
        T[(81) as usize].Dyeq = 4.0 * f;
        T[(81) as usize].Dy = T[(81) as usize].Dyeq;
        T[(82) as usize].Dyeq = 2.0 * f;
        T[(82) as usize].Dy = T[(82) as usize].Dyeq;
        T[(83) as usize].Dyeq = 1.0 * f;
        T[(83) as usize].Dy = T[(83) as usize].Dyeq;
        T[(84) as usize].Dyeq = 0.75 * f;
        T[(84) as usize].Dy = T[(84) as usize].Dyeq;
        T[(85) as usize].Dyeq = 0.50 * f;
        T[(85) as usize].Dy = T[(85) as usize].Dyeq;
        T[(86) as usize].Dyeq = 0.25 * f;
        T[(86) as usize].Dy = T[(86) as usize].Dyeq;
        T[(79) as usize].Dzeq = 16.0 * f;
        T[(79) as usize].Dz = T[(79) as usize].Dzeq;
        T[(80) as usize].Dzeq = 16.0 * f;
        T[(80) as usize].Dz = T[(80) as usize].Dzeq;
        T[(81) as usize].Dzeq = 16.0 * f;
        T[(81) as usize].Dz = T[(81) as usize].Dzeq;
        T[(82) as usize].Dzeq = 16.0 * f;
        T[(82) as usize].Dz = T[(82) as usize].Dzeq;
        T[(83) as usize].Dzeq = 16.0 * f;
        T[(83) as usize].Dz = T[(83) as usize].Dzeq;
        T[(84) as usize].Dzeq = fma(0.75 * 16.0, f, 0.25 * me.cord.length);
        T[(84) as usize].Dz = T[(84) as usize].Dzeq;
        T[(85) as usize].Dzeq = fma(0.50 * 16.0, f, 0.50 * me.cord.length);
        T[(85) as usize].Dz = T[(85) as usize].Dzeq;
        T[(86) as usize].Dzeq = fma(0.25 * 16.0, f, 0.75 * me.cord.length);
        T[(86) as usize].Dz = T[(86) as usize].Dzeq;
        T[(79) as usize].k1 = 160.0;
        T[(80) as usize].k1 = 160.0;
        T[(81) as usize].k1 = 160.0;
        T[(82) as usize].k1 = 160.0;
        T[(83) as usize].k1 = 160.0;
        T[(84) as usize].k1 = fma(0.75 * 160.0, f, 0.25 * me.lowerCord.k1);
        T[(85) as usize].k1 = fma(0.50 * 160.0, f, 0.50 * me.lowerCord.k1);
        T[(86) as usize].k1 = fma(0.25 * 160.0, f, 0.75 * me.lowerCord.k1);
        T[(79) as usize].Brel = 0.7;
        T[(80) as usize].Brel = 0.6;
        T[(81) as usize].Brel = 0.5;
        T[(82) as usize].Brel = 0.4;
        T[(83) as usize].Brel = 0.3;
        T[(84) as usize].Brel = 0.2;
        T[(85) as usize].Brel = 0.2;
        T[(86) as usize].Brel = 0.2;
        for itube in 79..=86 {
            let t = (itube) as usize;
            T[t].mass = T[t].Dx * T[t].Dz / (30.0 * f);
            T[t].k3 = T[t].k1 * (20.0 / T[t].Dz) * (20.0 / T[t].Dz);
            T[t].k1right1 = 1.0;
            T[t].k1left1 = T[t].k1right1;
        }
        T[(79) as usize].k1left1 = 0.0;
        T[(36) as usize].k1left1 = 1.0;
    }
    if me.shunt.Dx != 0.0 {
        for itube in 87..=89 {
            let t = (itube) as usize;
            T[t].Dxeq = me.shunt.Dx;
            T[t].Dx = T[t].Dxeq;
            T[t].Dyeq = me.shunt.Dy;
            T[t].Dy = T[t].Dyeq;
            T[t].Dzeq = me.shunt.Dz;
            T[t].Dz = T[t].Dzeq;
            T[t].mass = 3.0 * me.upperCord.mass;
            T[t].k1 = 3.0 * me.upperCord.k1;
            T[t].k3 = T[t].k1 * (20.0 / T[t].Dz) * (20.0 / T[t].Dz);
            T[t].Brel = 3.0;
        }
    }
    let mut closed: Vec<bool> = vec![Default::default(); (40) as usize];
    {
        let art = Art_create();
        Art_Speaker_meshVocalTract(&art, me, &mut xi, &mut yi, &mut xe, &mut ye, &mut xmm, &mut ymm, &mut closed);
    }
    for itube in 38..=64 {
        let t = (itube) as usize;
        let i = itube - 37;
        dx = xmm[u(i)] - xmm[u(i + 1)];
        dy = ymm[u(i)] - ymm[u(i + 1)];
        T[t].Dxeq = hypot(dx, dy);
        T[t].Dx = T[t].Dxeq;
        dx = xe[u(i)] - xi[u(i)];
        dy = ye[u(i)] - yi[u(i)];
        T[t].Dyeq = hypot(dx, dy);
        if closed[u(i)] {
            T[t].Dyeq = -T[t].Dyeq;
        }
        T[t].Dy = T[t].Dyeq;
        T[t].Dzeq = 0.015;
        T[t].Dz = T[t].Dzeq;
        T[t].mass = 0.006;
        T[t].k1 = 30.0;
        T[t].k3 = 0.0;
        T[t].Brel = 1.0;
    }
    for itube in 65..=78 {
        let t = (itube) as usize;
        T[t].Dxeq = me.nose.Dx;
        T[t].Dx = T[t].Dxeq;
        T[t].Dyeq = me.nose.weq[u(itube - 64)];
        T[t].Dy = T[t].Dyeq;
        T[t].Dzeq = me.nose.Dz;
        T[t].Dz = T[t].Dzeq;
        T[t].mass = 0.006;
        T[t].k1 = 100.0;
        T[t].k3 = 0.0;
        T[t].Brel = 1.0;
    }
    T[(65) as usize].Dyeq = 0.0;
    T[(65) as usize].Dy = T[(65) as usize].Dyeq;
    for itube in FIRST_TUBE..=89 {
        let t = (itube) as usize;
        T[t].s1 = 5e6 * T[t].Dx * T[t].Dz;
        T[t].s3 = T[t].s1 / (0.9e-3 * 0.9e-3);
        T[t].dy = 1e-5;
        T[t].left1 = t - 1;
        T[t].right1 = t + 1;
    }
    T[FIRST_TUBE as usize].left1 = 0;
    if me.cord.numberOfMasses as i64 == 1 {
        T[(36) as usize].right1 = (38) as usize;
        T[(38) as usize].left1 = (36) as usize;
        T[(37) as usize].right1 = 0;
        T[(37) as usize].left1 = T[(37) as usize].right1;
    }
    if me.cord.numberOfMasses as i64 == 10 {
        T[(31) as usize].right1 = (79) as usize;
        T[(79) as usize].left1 = (31) as usize;
        T[(86) as usize].right1 = (36) as usize;
        T[(36) as usize].left1 = (86) as usize;
        T[(32) as usize].right1 = 0;
        T[(32) as usize].left1 = T[(32) as usize].right1;
        T[(33) as usize].right1 = 0;
        T[(33) as usize].left1 = T[(33) as usize].right1;
        T[(34) as usize].right1 = 0;
        T[(34) as usize].left1 = T[(34) as usize].right1;
        T[(35) as usize].right1 = 0;
        T[(35) as usize].left1 = T[(35) as usize].right1;
    } else {
        for itube in 79..=86 {
            T[(itube) as usize].right1 = 0;
            T[(itube) as usize].left1 = T[(itube) as usize].right1;
        }
    }
    if me.shunt.Dx != 0.0 {
        let topOfTrachea: usize = (if me.cord.numberOfMasses as i64 == 10 { 86 } else { 35 });
        T[(topOfTrachea - 1) as usize].right2 = (87) as usize;
        T[(87) as usize].left1 = (topOfTrachea - 1) as usize;
        T[(topOfTrachea - 1) as usize].Dxeq = T[(topOfTrachea) as usize].Dxeq;
        T[(87) as usize].Dxeq = T[(topOfTrachea - 1) as usize].Dxeq;
        T[(topOfTrachea - 1) as usize].Dx = T[(topOfTrachea) as usize].Dx;
        T[(87) as usize].Dx = T[(topOfTrachea - 1) as usize].Dx;
        T[(89) as usize].right1 = (39) as usize;
        T[(39) as usize].left2 = (89) as usize;
        T[(39) as usize].Dxeq = T[(38) as usize].Dxeq;
        T[(89) as usize].Dxeq = T[(39) as usize].Dxeq;
        T[(39) as usize].Dx = T[(38) as usize].Dx;
        T[(89) as usize].Dx = T[(39) as usize].Dx;
    } else {
        for itube in 87..=89 {
            T[(itube) as usize].right1 = 0;
            T[(itube) as usize].left1 = T[(itube) as usize].right1;
        }
    }
    T[(50) as usize].right2 = (65) as usize;
    T[(65) as usize].left1 = (50) as usize;
    T[(51) as usize].Dxeq = T[(50) as usize].Dxeq;
    T[(65) as usize].Dxeq = T[(51) as usize].Dxeq;
    T[(51) as usize].Dx = T[(50) as usize].Dx;
    T[(65) as usize].Dx = T[(51) as usize].Dx;
    T[(64) as usize].right1 = 0;
    T[(78) as usize].right1 = 0;
    for itube in 1..=89 {
        let t = (itube) as usize;
    }
    T
}

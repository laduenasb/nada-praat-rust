// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/Art_Speaker.cpp. Copyright (C) 1992-2009,2011,2012,2014-2018,2021 Paul Boersma
use super::*;
use praat_objetos::clases::{Speaker};
pub fn Art_Speaker_toVocalTract(_art: &Art, speaker: &Speaker, intX: &mut [f64], intY: &mut [f64], extX: &mut [f64], extY: &mut [f64], out_bodyX: &mut f64, out_bodyY: &mut f64) {
    let art = &_art.art;
    let f = speaker.relativeSize * 1e-3;
    #[derive(Default)] struct V { x: f64, y: f64, da: f64, dx: f64, dy: f64, r: f64, radius: f64, a: f64 }
    let (mut jaw, mut hyoid, mut body, mut teeth, mut blade, mut tip, mut lowerLip, mut upperLip) = <(V, V, V, V, V, V, V, V)>::default();
    let mut HBody_x = 0.0;
    let mut HBody_y = 0.0;
    let mut HC = 0.0;
    let mut Sp = 0.0;
    let mut p = 0.0;
    let mut a = 0.0;
    let mut b = 0.0;
    hyoid.dx = -5.0 * f * art[kArt_muscle::SPHINCTER.0 as usize];
    hyoid.dy = 20.0 * f * (art[kArt_muscle::STYLOHYOID.0 as usize] - art[kArt_muscle::STERNOHYOID.0 as usize]);
    intX[u(1)] = fma(-14.0, f, 0.5 * hyoid.dx);
    intY[u(1)] = fma(-53.0, f, hyoid.dy);
    intX[u(2)] = fma(-20.0, f, hyoid.dx);
    intY[u(2)] = fma(-33.0, f, hyoid.dy);
    intX[u(3)] = fma(-20.0, f, hyoid.dx);
    intY[u(3)] = fma(-26.0, f, hyoid.dy);
    intX[u(4)] = fma(-16.0, f, hyoid.dx);
    intY[u(4)] = fma(-26.0, f, hyoid.dy);
    extX[u(1)] = fma(-22.0, f, hyoid.dx);
    extY[u(1)] = fma(-53.0, f, hyoid.dy);
    extX[u(2)] = fma(-26.0, f, hyoid.dx);
    extY[u(2)] = fma(-40.0, f, hyoid.dy);
    extX[u(3)] = fma(-34.0, f, art[kArt_muscle::SPHINCTER.0 as usize] * (5.0 * f));
    extY[u(3)] = extY[u(2)];
    extX[u(5)] = fma(-34.0, f, art[kArt_muscle::SPHINCTER.0 as usize] * (5.0 * f));
    extY[u(5)] = speaker.velum.y;
    extX[u(4)] = fma(-34.0, f, art[kArt_muscle::SPHINCTER.0 as usize] * (5.0 * f));
    extY[u(4)] = 0.5 * (extY[u(3)] + extY[u(5)]);
    jaw.x = -75.0 * f;
    jaw.y = 53.0 * f;
    jaw.da = fma(art[kArt_muscle::MASSETER.0 as usize], 0.15, -(art[kArt_muscle::MYLOHYOID.0 as usize] * 0.20));
    body.x = fma(art[kArt_muscle::GENIOGLOSSUS.0 as usize], 10.0 * f, fma(-art[kArt_muscle::STYLOGLOSSUS.0 as usize], 10.0 * f, fma(81.0 * f, cos(-0.60 + jaw.da), jaw.x)));
    body.y = fma(art[kArt_muscle::STYLOGLOSSUS.0 as usize], 5.0 * f, fma(-art[kArt_muscle::HYOGLOSSUS.0 as usize], 10.0 * f, fma(81.0 * f, sin(-0.60 + jaw.da), jaw.y)));
    *out_bodyX = body.x;
    *out_bodyY = body.y;
    body.r = hypot(jaw.x - body.x, jaw.y - body.y);
    body.radius = 20.0 * f;
    HBody_x = body.x - intX[u(4)];
    HBody_y = body.y - intY[u(4)];
    HC = hypot(HBody_x, HBody_y);
    if HC <= body.radius {
        HC = body.radius;
        Sp = 0.0;
    } else {
        Sp = sqrt(sqr(HC) - sqr(body.radius));
    }
    a = atan2(HBody_y, HBody_x);
    b = asin(body.radius / HC);
    p = 0.57 * fma(34.8, f, -Sp);
    intX[u(5)] = fma(-p, sin(a + b), fma(0.5 * Sp, cos(a + b), intX[u(4)]));
    intY[u(5)] = fma(p, cos(a + b), fma(0.5 * Sp, sin(a + b), intY[u(4)]));
    HBody_x = body.x - intX[u(5)];
    HBody_y = body.y - intY[u(5)];
    HC = hypot(HBody_x, HBody_y);
    if HC <= body.radius {
        HC = body.radius;
        Sp = 0.0;
    } else {
        Sp = sqrt(sqr(HC) - sqr(body.radius));
    }
    a = atan2(HBody_y, HBody_x);
    b = asin(body.radius / HC);
    intX[u(6)] = fma(Sp, cos(a + b), intX[u(5)]);
    intY[u(6)] = fma(Sp, sin(a + b), intY[u(5)]);
    teeth.a = speaker.lowerTeeth.a + jaw.da;
    intX[u(7)] = fma(body.radius, cos(1.73 + teeth.a), body.x);
    intY[u(7)] = fma(body.radius, sin(1.73 + teeth.a), body.y);
    tip.a = (art[kArt_muscle::UPPER_TONGUE.0 as usize] - art[kArt_muscle::LOWER_TONGUE.0 as usize]) * 1.0;
    blade.a = fma(0.004, (body.r - speaker.neutralBodyDistance), teeth.a) + tip.a;
    intX[u(8)] = fma(speaker.tip.length, cos(blade.a), intX[u(7)]);
    intY[u(8)] = fma(speaker.tip.length, sin(blade.a), intY[u(7)]);
    teeth.r = speaker.lowerTeeth.r;
    teeth.x = fma(teeth.r, cos(teeth.a), jaw.x);
    teeth.y = fma(teeth.r, sin(teeth.a), jaw.y);
    intX[u(9)] = teeth.x + speaker.teethCavity.dx1;
    intY[u(9)] = teeth.y + speaker.teethCavity.dy;
    intX[u(10)] = teeth.x + speaker.teethCavity.dx2;
    intY[u(10)] = intY[u(9)];
    intX[u(11)] = teeth.x;
    intY[u(11)] = teeth.y;
    lowerLip.dx = fma(art[kArt_muscle::ORBICULARIS_ORIS.0 as usize], 0.02, speaker.lowerLip.dx) - 5e-3;
    lowerLip.dy = fma(art[kArt_muscle::ORBICULARIS_ORIS.0 as usize], 0.01, speaker.lowerLip.dy);
    intX[u(12)] = teeth.x;
    intY[u(12)] = teeth.y + lowerLip.dy;
    intX[u(13)] = teeth.x + lowerLip.dx;
    intY[u(13)] = intY[u(12)];
    extX[u(6)] = speaker.velum.x;
    extY[u(6)] = speaker.velum.y;
    extX[u(7)] = speaker.alveoli.x;
    extY[u(7)] = speaker.alveoli.y;
    extX[u(8)] = speaker.upperTeeth.x;
    extY[u(8)] = speaker.upperTeeth.y;
    upperLip.dx = fma(art[kArt_muscle::ORBICULARIS_ORIS.0 as usize], 0.02, speaker.upperLip.dx) - 5e-3;
    upperLip.dy = fma(-art[kArt_muscle::ORBICULARIS_ORIS.0 as usize], 0.01, speaker.upperLip.dy);
    extX[u(9)] = extX[u(8)];
    extY[u(9)] = extY[u(8)] + upperLip.dy;
    extX[u(10)] = extX[u(9)] + upperLip.dx;
    extY[u(10)] = extY[u(9)];
    extX[u(11)] = extX[u(10)] + 5e-3;
    extY[u(11)] = extY[u(10)] + DLIP;
    intX[u(14)] = intX[u(13)] + 5e-3;
    intY[u(14)] = intY[u(13)] - DLIP;
    intX[u(15)] = intX[u(11)] + 0.5e-2;
    intY[u(15)] = intY[u(11)] - 3.0e-2;
    intX[u(16)] = intX[u(1)];
    intY[u(16)] = intY[u(1)];
}

pub fn arcLength(from: f64, to: f64) -> f64 {
    let mut result = to - from;
    while result > 0.0 {
        result = result - 2.0 * NUMpi;
    }
    while result < 0.0 {
        result = result + 2.0 * NUMpi;
    }
    result
}

pub fn toLine(x: f64, y: f64, intX: &[f64], intY: &[f64], i: i64, (bodyX, bodyY, bodyRadius): (f64, f64, f64)) -> f64 {
    let mut nearby = 0;
    if i == 6 {
        let a7 = atan2(intY[u(7)] - bodyY, intX[u(7)] - bodyX);
        let a6 = atan2(intY[u(6)] - bodyY, intX[u(6)] - bodyX);
        let a = atan2(y - bodyY, x - bodyX);
        let da6 = arcLength(a7, a6);
        let da = arcLength(a7, a);
        if da <= da6 {
            return fabs(hypot(bodyX - x, bodyY - y) - bodyRadius);
        } else {
            nearby = (if arcLength(fma(0.5, da6, a7), a) < NUMpi { 6 } else { 7 });
        }
    } else if fma((x - intX[u(i)]), (intX[u(i + 1)] - intX[u(i)]), (y - intY[u(i)]) * (intY[u(i + 1)] - intY[u(i)])) < 0.0 {
        nearby = i;
    } else if fma((x - intX[u(i + 1)]), (intX[u(i)] - intX[u(i + 1)]), (y - intY[u(i + 1)]) * (intY[u(i)] - intY[u(i + 1)])) < 0.0 {
        nearby = i + 1;
    } else {
        let boundaryDistance = hypot(intX[u(i + 1)] - intX[u(i)], intY[u(i + 1)] - intY[u(i)]);
        let outerProduct = fma((intX[u(i)] - x), (intY[u(i + 1)] - intY[u(i)]), -((intY[u(i)] - y) * (intX[u(i + 1)] - intX[u(i)])));
        return fabs(outerProduct) / boundaryDistance;
    }
    hypot(intX[u(nearby)] - x, intY[u(nearby)] - y)
}

pub fn inside(x: f64, y: f64, intX: &[f64], intY: &[f64], (bodyX, bodyY, bodyRadius): (f64, f64, f64)) -> i64 {
    let mut up = 0;
    for i in 1..=16 - 1 {
        if (y > intY[u(i)]) != (y > intY[u(i + 1)]) {
            let slope = (intX[u(i + 1)] - intX[u(i)]) / (intY[u(i + 1)] - intY[u(i)]);
            if x > fma((y - intY[u(i)]), slope, intX[u(i)]) {
                up += (if y > intY[u(i)] { 1 } else { -1 });
            }
        }
    }
    (up != 0 || bodyRadius * bodyRadius > sqr(x - bodyX) + sqr(y - bodyY)) as i64
}

pub fn Art_Speaker_meshVocalTract(art: &Art, speaker: &Speaker, xi: &mut [f64], yi: &mut [f64], xe: &mut [f64], ye: &mut [f64], xmm: &mut [f64], ymm: &mut [f64], closed: &mut [bool]) {
    let f = speaker.relativeSize * 1e-3;
    let mut intX: Vec<f64> = vec![Default::default(); (1 + 16) as usize];
    let mut intY: Vec<f64> = vec![Default::default(); (1 + 16) as usize];
    let mut extX: Vec<f64> = vec![Default::default(); (1 + 11) as usize];
    let mut extY: Vec<f64> = vec![Default::default(); (1 + 11) as usize];
    let (mut bodyX, mut bodyY) = (0.0, 0.0);
    let mut d_angle = 0.0;
    let mut xm: Vec<f64> = vec![Default::default(); (40) as usize];
    let mut ym: Vec<f64> = vec![Default::default(); (40) as usize];
    Art_Speaker_toVocalTract(art, speaker, &mut intX, &mut intY, &mut extX, &mut extY, &mut bodyX, &mut bodyY);
    let bodyRadius = 20.0 * f;
    xe[u(1)] = extX[u(1)];
    ye[u(1)] = extY[u(1)];
    xe[u(2)] = fma(0.2, extX[u(2)], 0.8 * extX[u(1)]);
    ye[u(2)] = fma(0.2, extY[u(2)], 0.8 * extY[u(1)]);
    xe[u(3)] = fma(0.6, extX[u(2)], 0.4 * extX[u(1)]);
    ye[u(3)] = fma(0.6, extY[u(2)], 0.4 * extY[u(1)]);
    xe[u(4)] = fma(0.9, extX[u(3)], 0.1 * extX[u(4)]);
    ye[u(4)] = fma(0.9, extY[u(3)], 0.1 * extY[u(4)]);
    xe[u(5)] = fma(0.7, extX[u(3)], 0.3 * extX[u(4)]);
    ye[u(5)] = fma(0.7, extY[u(3)], 0.3 * extY[u(4)]);
    xe[u(6)] = fma(0.5, extX[u(3)], 0.5 * extX[u(4)]);
    ye[u(6)] = fma(0.5, extY[u(3)], 0.5 * extY[u(4)]);
    xe[u(7)] = fma(0.3, extX[u(3)], 0.7 * extX[u(4)]);
    ye[u(7)] = fma(0.3, extY[u(3)], 0.7 * extY[u(4)]);
    xe[u(8)] = fma(0.1, extX[u(3)], 0.9 * extX[u(4)]);
    ye[u(8)] = fma(0.1, extY[u(3)], 0.9 * extY[u(4)]);
    xe[u(9)] = fma(0.9, extX[u(4)], 0.1 * extX[u(5)]);
    ye[u(9)] = fma(0.9, extY[u(4)], 0.1 * extY[u(5)]);
    xe[u(10)] = fma(0.7, extX[u(4)], 0.3 * extX[u(5)]);
    ye[u(10)] = fma(0.7, extY[u(4)], 0.3 * extY[u(5)]);
    xe[u(11)] = fma(0.5, extX[u(4)], 0.5 * extX[u(5)]);
    ye[u(11)] = fma(0.5, extY[u(4)], 0.5 * extY[u(5)]);
    xe[u(12)] = fma(0.3, extX[u(4)], 0.7 * extX[u(5)]);
    ye[u(12)] = fma(0.3, extY[u(4)], 0.7 * extY[u(5)]);
    xe[u(13)] = fma(0.1, extX[u(4)], 0.9 * extX[u(5)]);
    ye[u(13)] = fma(0.1, extY[u(4)], 0.9 * extY[u(5)]);
    d_angle = (atan2(ye[u(13)], xe[u(13)]) - 0.5 * NUMpi) / 6.0;
    for i in 14..=18 {
        let a = fma((19 - i) as f64, d_angle, 0.5 * NUMpi);
        xe[u(i)] = speaker.palate.radius * cos(a);
        ye[u(i)] = speaker.palate.radius * sin(a);
    }
    xe[u(19)] = 0.0;
    ye[u(19)] = speaker.palate.radius;
    xe[u(20)] = 0.25 * extX[u(7)];
    xe[u(21)] = 0.50 * extX[u(7)];
    xe[u(22)] = 0.75 * extX[u(7)];
    for i in 20..=22 {
        ye[u(i)] = speaker.palate.radius * sqrt(1.0 - xe[u(i)] * xe[u(i)] / (speaker.palate.radius * speaker.palate.radius));
    }
    xe[u(23)] = extX[u(7)];
    ye[u(23)] = extY[u(7)];
    xe[u(24)] = 0.5 * (extX[u(7)] + extX[u(8)]);
    ye[u(24)] = 0.5 * (extY[u(7)] + extY[u(8)]);
    xe[u(25)] = extX[u(8)];
    ye[u(25)] = extY[u(8)];
    xe[u(26)] = fma(0.25, extX[u(11)], 0.75 * extX[u(9)]);
    xe[u(27)] = fma(0.75, extX[u(11)], 0.25 * extX[u(9)]);
    ye[u(26)] = extY[u(10)];
    ye[u(27)] = 0.5 * (extY[u(10)] + extY[u(11)]);
    for i in 1..=27 {
        let mut minimum = 100000.0;
        for j in 1..=15 - 1 {
            let d = toLine(xe[u(i)], ye[u(i)], &intX, &intY, j, (bodyX, bodyY, bodyRadius));
            if d < minimum {
                minimum = d;
            }
        }
        if { closed[u(i)] = inside(xe[u(i)], ye[u(i)], &intX, &intY, (bodyX, bodyY, bodyRadius)) != 0; closed[u(i)] } {
            minimum = -minimum;
        }
        if xe[u(i)] >= 0.0 {
            xi[u(i)] = xe[u(i)];
            yi[u(i)] = ye[u(i)] - minimum;
        } else if ye[u(i)] <= 0.0 {
            xi[u(i)] = xe[u(i)] + minimum;
            yi[u(i)] = ye[u(i)];
        } else {
            let angle = atan2(ye[u(i)], xe[u(i)]);
            xi[u(i)] = fma(-minimum, cos(angle), xe[u(i)]);
            yi[u(i)] = fma(-minimum, sin(angle), ye[u(i)]);
        }
    }
    for i in 1..=27 {
        xm[u(i)] = 0.5 * (xe[u(i)] + xi[u(i)]);
        ym[u(i)] = 0.5 * (ye[u(i)] + yi[u(i)]);
    }
    for i in 2..=27 {
        xmm[u(i)] = 0.5 * (xm[u(i - 1)] + xm[u(i)]);
        ymm[u(i)] = 0.5 * (ym[u(i - 1)] + ym[u(i)]);
    }
    xmm[u(1)] = fma(2.0, xm[u(1)], -xmm[u(2)]);
    ymm[u(1)] = fma(2.0, ym[u(1)], -ymm[u(2)]);
    xmm[u(27 + 1)] = fma(2.0, xm[u(27)], -xmm[u(27)]);
    ymm[u(27 + 1)] = fma(2.0, ym[u(27)], -ymm[u(27)]);
}

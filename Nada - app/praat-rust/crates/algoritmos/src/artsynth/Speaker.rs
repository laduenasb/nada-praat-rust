// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/Speaker.cpp. Copyright (C) 1992-2005,2007,2011,2012,2015-2018,2020-2022 Paul Boersma
use super::*;
use praat_objetos::clases::{Speaker};
pub fn Speaker_create(kindOfSpeaker: &str, numberOfVocalCordMasses: i16) -> Speaker {
    let mut me = Speaker::default();
    let k = kindOfSpeaker;
    me.relativeSize = match k { "male" => 1.1, "child" => 0.7, _ => 1.0 };
    let scaling = me.relativeSize;
    // Laringe: Ishizaka y Flanagan.
    let (l, h, largo) = match k { "female" => ((1.4e-3, 0.02e-3, 10.0), (0.7e-3, 0.01e-3, 4.0), 10e-3), "male" => ((2.0e-3, 0.1e-3, 12.0), (1.0e-3, 0.05e-3, 4.0), 18e-3), _ => ((0.7e-3, 0.003e-3, 6.0), (0.3e-3, 0.002e-3, 2.0), 6e-3) };
    (me.lowerCord.thickness, me.lowerCord.mass, me.lowerCord.k1) = l;
    (me.upperCord.thickness, me.upperCord.mass, me.upperCord.k1) = h;
    me.cord.length = largo;
    me.cord.numberOfMasses = numberOfVocalCordMasses;
    if numberOfVocalCordMasses == 1 { me.lowerCord.thickness += me.upperCord.thickness; me.lowerCord.mass += me.upperCord.mass; me.lowerCord.k1 += me.upperCord.k1 }
    // Tracto: Mermelstein.
    me.velum.x = -0.031 * scaling; me.velum.y = 0.023 * scaling; me.velum.a = atan2(me.velum.y, me.velum.x);
    me.palate.radius = hypot(me.velum.x, me.velum.y); me.tip.length = 0.034 * scaling; me.neutralBodyDistance = 0.086 * scaling;
    me.alveoli.x = 0.024 * scaling; me.alveoli.y = 0.0302 * scaling; me.alveoli.a = atan2(me.alveoli.y, me.alveoli.x);
    me.teethCavity.dx1 = -0.009 * scaling; me.teethCavity.dx2 = -0.004 * scaling; me.teethCavity.dy = -0.011 * scaling;
    me.lowerTeeth.a = -0.30; me.lowerTeeth.r = 0.113 * scaling; me.upperTeeth.x = 0.036 * scaling; me.upperTeeth.y = 0.026 * scaling;
    me.lowerLip.dx = 0.010 * scaling; me.lowerLip.dy = -0.004 * scaling; me.upperLip.dx = 0.010 * scaling; me.upperLip.dy = 0.004 * scaling;
    me.nose.Dx = 0.007 * scaling; me.nose.Dz = 0.014 * scaling;
    me.nose.weq = [0.018, 0.016, 0.014, 0.020, 0.023, 0.020, 0.035, 0.035, 0.030, 0.022, 0.016, 0.010, 0.012, 0.013].iter().map(|x| x * scaling).collect();
    me
}

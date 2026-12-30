// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Resonator.cpp (David Weenink 2008-2017). `Tipo` hace de las cuatro subclases de Filter.
use crate::comun::fma;
use praat_numeros::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tipo { Resonator { normaliseAtDC: bool }, AntiResonator, ConstantGainResonator }
#[derive(Clone, Debug)]
pub struct Filter { pub tipo: Tipo, pub samplingPeriod: f64, pub a: f64, pub b: f64, pub c: f64, pub d: f64, p1: f64, p2: f64, p3: f64, p4: f64 }
fn crea(tipo: Tipo, samplingPeriod: f64) -> Filter { Filter { tipo, samplingPeriod, a: 1.0, b: 0.0, c: 0.0, d: 0.0, p1: 0.0, p2: 0.0, p3: 0.0, p4: 0.0 } }
pub fn Resonator_create(samplingPeriod: f64, normaliseAtDC: bool) -> Filter { crea(Tipo::Resonator { normaliseAtDC }, samplingPeriod) }
pub fn AntiResonator_create(samplingPeriod: f64) -> Filter { crea(Tipo::AntiResonator, samplingPeriod) }
pub fn ConstantGainResonator_create(samplingPeriod: f64) -> Filter { crea(Tipo::ConstantGainResonator, samplingPeriod) }
pub fn Filter_resetMemory(me: &mut Filter) { me.p1 = 0.0; me.p2 = 0.0; if me.tipo == Tipo::ConstantGainResonator { me.p3 = 0.0; me.p4 = 0.0 } }
pub fn Filter_setCoefficients(me: &mut Filter, frequency: f64, bandwidth: f64) {
    if me.tipo == Tipo::AntiResonator && frequency <= 0.0 && bandwidth <= 0.0 { (me.a, me.b, me.c) = (1.0, -2.0, 1.0); return }
    let r = exp(-NUMpi * me.samplingPeriod * bandwidth);
    me.c = -(r * r);
    me.b = 2.0 * r * cos(2.0 * NUMpi * frequency * me.samplingPeriod);
    me.a = 1.0 - me.b - me.c;
    match me.tipo {
        Tipo::Resonator { normaliseAtDC: false } => me.a = (1.0 + me.c) * sin(2.0 * NUMpi * frequency * me.samplingPeriod),
        Tipo::Resonator { .. } => {}
        Tipo::AntiResonator => me.a = 1.0 / (1.0 - me.b - me.c),
        Tipo::ConstantGainResonator => { me.a = 1.0 - r; me.d = -r }
    }
}
pub fn Filter_getOutput(me: &mut Filter, input: f64) -> f64 {
    let output = match me.tipo {
        Tipo::Resonator { .. } => fma(me.c, me.p2, fma(me.a, input, me.b * me.p1)),
        Tipo::AntiResonator => me.a * fma(-me.c, me.p2, fma(-me.b, me.p1, input)),
        Tipo::ConstantGainResonator => fma(me.c, me.p2, fma(me.a, fma(me.d, me.p4, input), me.b * me.p1)),
    };
    me.p2 = me.p1;
    me.p1 = if me.tipo == Tipo::AntiResonator { input } else { output };
    me.p4 = me.p3;
    me.p3 = input;
    output
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Lo de Function.h, Sampled.h, SampledXY.h, Matrix.h, AnyTier.h y los métodos virtuales de fon/ que piden los dibujos (Paul Boersma, David Weenink).
//! Copiado de ../ordenes/src/fon (mod.rs, virtuales.rs, constantes.rs).
#![allow(unused_mut, unused_parens, unused_assignments)]
use crate::comun::*;
pub const Vector_CHANNEL_AVERAGE: i64 = 0;
pub const Vector_CHANNEL_1: i64 = 1;
pub const Vector_CHANNEL_2: i64 = 2;
pub const Function_RECTANGULAR: i64 = 0;
pub const Function_TRIANGULAR: i64 = 1;
pub const Function_PARABOLIC: i64 = 2;
pub const Function_HANNING: i64 = 3;
pub const Function_HAMMING: i64 = 4;
pub const Function_POTTER: i64 = 5;
pub const Function_KAISER12: i64 = 6;
pub const Function_KAISER20: i64 = 7;
pub const Function_GAUSSIAN: i64 = 8;
pub const Pitch_LEVEL_FREQUENCY: i64 = 1;
pub const Pitch_LEVEL_STRENGTH: i64 = 2;
pub const Pitch_STRENGTH_UNIT_AUTOCORRELATION: i64 = 0;
pub const Pitch_STRENGTH_UNIT_NOISE_HARMONICS_RATIO: i64 = 1;
pub const Pitch_STRENGTH_UNIT_HARMONICS_NOISE_DB: i64 = 2;

/// El índice de las plantillas de Sampled.h y SampledXY.h: entero o real.
pub trait Indice { fn menos1(self) -> f64; }
impl Indice for i64 { #[inline] fn menos1(self) -> f64 { (self - 1) as f64 } }
impl Indice for f64 { #[inline] fn menos1(self) -> f64 { self - 1.0 } }
#[inline] pub fn Sampled_indexToX(me: &Sampled, index: impl Indice) -> f64 { fma(index.menos1(), me.dx, me.x1) }
#[inline] pub fn Sampled_xToIndex(me: &Sampled, x: f64) -> f64 { (x - me.x1) / me.dx + 1.0 }
#[inline] pub fn Sampled_xToLowIndex(me: &Sampled, x: f64) -> R<i64> { Melder_ifloor((x - me.x1) / me.dx + 1.0) }
#[inline] pub fn Sampled_xToHighIndex(me: &Sampled, x: f64) -> R<i64> { Melder_iceiling((x - me.x1) / me.dx + 1.0) }
#[inline] pub fn Sampled_xToNearestIndex(me: &Sampled, x: f64) -> R<i64> { Melder_iround((x - me.x1) / me.dx + 1.0) }
pub fn Sampled_listAllXValues(me: &Sampled) -> Vec<f64> { (1..=me.nx).map(|i| Sampled_indexToX(me, i)).collect() }
pub fn Sampleds_requireEqualSampling(me: &dyn Muestras, thee: &dyn Muestras) -> R<()> {
    if me.x1 == thee.x1 && me.nx == thee.nx && me.dx == thee.dx { Ok(()) } else { throw(format!("The sampling of {} and {} should be equal.", messageName(me), messageName(thee))) }
}
#[inline] pub fn SampledXY_indexToY(me: &SampledXY, index: impl Indice) -> f64 { fma(index.menos1(), me.dy, me.y1) }
#[inline] pub fn SampledXY_yToIndex(me: &SampledXY, y: f64) -> f64 { (y - me.y1) / me.dy + 1.0 }
#[inline] pub fn SampledXY_yToLowIndex(me: &SampledXY, y: f64) -> R<i64> { Melder_ifloor((y - me.y1) / me.dy + 1.0) }
#[inline] pub fn SampledXY_yToHighIndex(me: &SampledXY, y: f64) -> R<i64> { Melder_iceiling((y - me.y1) / me.dy + 1.0) }
#[inline] pub fn SampledXY_yToNearestIndex(me: &SampledXY, y: f64) -> R<i64> { Melder_iround((y - me.y1) / me.dy + 1.0) }
#[inline] pub fn Matrix_columnToX(me: &Matrix, column: impl Indice) -> f64 { Sampled_indexToX(me, column) }
#[inline] pub fn Matrix_rowToY(me: &Matrix, row: impl Indice) -> f64 { SampledXY_indexToY(me, row) }
#[inline] pub fn Matrix_xToColumn(me: &Matrix, x: f64) -> f64 { Sampled_xToIndex(me, x) }
#[inline] pub fn Matrix_yToRow(me: &Matrix, y: f64) -> f64 { SampledXY_yToIndex(me, y) }

/// Los métodos virtuales de structFunction y structSampled que dan valores y unidades. Conserva la clase verdadera del objeto.
pub trait Muestras: Data {
    fn sampled(&self) -> &Sampled;
    fn v_getValueAtSample(&self, _isamp: i64, _level: i64, _unit: i64) -> f64 { undefined }
    fn v_convertStandardToSpecialUnit(&self, value: f64, _level: i64, _unit: i64) -> f64 { value }
    fn v_convertSpecialToStandardUnit(&self, value: f64, _level: i64, _unit: i64) -> f64 { value }
    fn v_convertToNonlogarithmic(&self, value: f64, _level: i64, _unit: i64) -> f64 { value }
    fn v_isUnitLogarithmic(&self, _level: i64, _unit: i64) -> bool { false }
    fn v_getUnitText(&self, _level: i64, _unit: i64, _flags: i64) -> &'static str { "" }
    fn v_getMinimumUnit(&self, _level: i64) -> i64 { 0 }
    fn v_getMaximumUnit(&self, _level: i64) -> i64 { 0 }
}
impl<'a> std::ops::Deref for dyn Muestras + 'a { type Target = Sampled; fn deref(&self) -> &Sampled { self.sampled() } }

fn de_vector(me: &Vector, isamp: i64, ilevel: i64) -> f64 {
    if ilevel > Vector_CHANNEL_AVERAGE { return me.z[p(ilevel, isamp)]; }
    if me.ny == 1 { return me.z[p(1, isamp)]; }
    if me.ny == 2 { return 0.5 * (me.z[p(1, isamp)] + me.z[p(2, isamp)]); }
    let mut sum = Largo::from(0.0);
    for channel in 1..=me.ny { sum += Largo::from(me.z[p(channel, isamp)]); }
    (sum / Largo::entero(me.ny)).f64()
}
macro_rules! muestras {
    ($($k:ty => |$me:ident, $i:ident, $l:ident, $u:ident| $e:expr, {$($resto:item)*})*) => { $(impl Muestras for $k {
        fn sampled(&self) -> &Sampled { self }
        fn v_getValueAtSample(&self, $i: i64, $l: i64, $u: i64) -> f64 { let $me = self; $e }
        $($resto)*
    })* };
}
fn energia_o_sonios(value: f64, unit: i64) -> f64 { match unit { 1 => pow(10.0, 0.1 * value), 2 => pow(2.0, 0.1 * value), _ => value } }
fn a_dB(value: f64, unit: i64) -> f64 { match unit { 1 => 10.0 * log10(value), 2 => 10.0 * NUMlog2(value), _ => value } }
fn definido(me: &dyn Muestras, value: f64, l: i64, u: i64) -> f64 { if isdefined(value) { me.v_convertStandardToSpecialUnit(value, l, u) } else { undefined } }
muestras! {
    Vector => |me, i, l, u_| definido(me, de_vector(me, i, l), l, u_), {}
    Sound => |me, i, l, u_| definido(me, de_vector(me, i, l), l, u_), {}
    Harmonicity => |me, i, l, u_| definido(me, de_vector(me, i, l), l, u_), {}
    Excitation => |me, i, l, u_| definido(me, de_vector(me, i, l), l, u_), {}
    VocalTract => |me, i, l, u_| definido(me, de_vector(me, i, l), l, u_), {}
    Intensity => |me, i, l, u_| definido(me, de_vector(me, i, l), l, u_), {
        fn v_convertStandardToSpecialUnit(&self, value: f64, _l: i64, unit: i64) -> f64 { energia_o_sonios(value, unit) }
        fn v_convertSpecialToStandardUnit(&self, value: f64, _l: i64, unit: i64) -> f64 { a_dB(value, unit) } }
    Ltas => |me, i, l, u_| definido(me, de_vector(me, i, l), l, u_), {
        fn v_convertStandardToSpecialUnit(&self, value: f64, _l: i64, unit: i64) -> f64 { energia_o_sonios(value, unit) }
        fn v_convertSpecialToStandardUnit(&self, value: f64, _l: i64, unit: i64) -> f64 { a_dB(value, unit) } }
    Matrix => |me, i, l, u_| definido(me, me.z[p(l, i)], l, u_), {}
    CPP => |me, i, l, u_| definido(me, de_vector(me, i, l), l, u_), {}
    Cepstrum => |me, i, which, units| if which != 1 { undefined } else if units == 0 { me.z[p(1, i)] } else { 20.0 * log10(fabs(me.z[p(1, i)]) + 1e-30) }, {}
    PowerCepstrum => |me, i, row, units| if row != 1 { undefined } else if units == 0 { me.z[p(1, i)] } else { 10.0 * log10(me.z[p(1, i)] + 1e-30) }, {}
    FrequencyBin => |me, i, which, unit| if unit == 0 { if which == 1 || which == 2 { me.z[p(which, i)] } else { undefined } } else {
        let power = me.z[p(1, i)] * me.z[p(1, i)] + me.z[p(2, i)] * me.z[p(2, i)];
        if unit == 1 { power } else if unit == 2 { 10.0 * log10((power + 1e-30) / 4e-10) } else { undefined }
    }, {}
    PowerCepstrogram => |me, i, row, units| if row < 1 || row > me.ny { undefined } else if units == 0 { me.z[p(row, i)] } else { 10.0 * log10(me.z[p(row, i)] + 1e-30) }, {}
    BandFilterSpectrogram => |me, i, row, units| if units == 0 { me.z[p(row, i)] } else if me.z[p(row, i)] > 0.0 { 10.0 * log10(me.z[p(row, i)] / 4e-10) } else { -300.0 }, {}
    Spectrum => |me, i, which, units| {
        if units == 0 { return match which { 1 => me.z[p(1, i)], 2 => me.z[p(2, i)], _ => undefined }; }
        let (re, im) = (me.z[p(1, i)], me.z[p(2, i)]);
        let energyDensity = 2.0 * (re * re + im * im);   // sin fundir: GCC lo hace con un par de números
        if units == 1 { return energyDensity; }
        let powerDensity = energyDensity * me.dx;
        if units == 2 { return if powerDensity == 0.0 { -300.0 } else { 10.0 * log10(powerDensity / 4.0e-10) }; }
        undefined
    }, {}
    Formant => |me, iframe, which, units| {
        let frame = &me.frames[u(iframe)];
        let iformant = which >> 1;
        if iformant < 1 || iformant > frame.numberOfFormants { return undefined; }
        let frequency = frame.formant[u(iformant)].frequency;
        if which & 1 == 0 { return if units != 0 { NUMhertzToBark(frequency) } else { frequency }; }
        let bandwidth = frame.formant[u(iformant)].bandwidth;
        if units != 0 {
            let (fleft, fright) = (fma(-0.5, bandwidth, frequency), fma(0.5, bandwidth, frequency));
            return NUMhertzToBark(fright) - if fleft <= 0.0 { 0.0 } else { NUMhertzToBark(fleft) };
        }
        bandwidth
    }, {}
    Pitch => |me, iframe, ilevel, unit| {
        let c = &me.frames[u(iframe)].candidates[0];
        if !Pitch_util_frequencyIsVoiced(c.frequency, me.ceiling) { return undefined; }
        me.v_convertStandardToSpecialUnit(if ilevel == Pitch_LEVEL_FREQUENCY { c.frequency } else { c.strength }, ilevel, unit)
    }, {
        fn v_getMinimumUnit(&self, level: i64) -> i64 { if level == Pitch_LEVEL_FREQUENCY { kPitch_unit::MIN.0 as i64 } else { 0 } }
        fn v_getMaximumUnit(&self, level: i64) -> i64 { if level == Pitch_LEVEL_FREQUENCY { kPitch_unit::MAX.0 as i64 } else { Pitch_STRENGTH_UNIT_HARMONICS_NOISE_DB } }
        fn v_getUnitText(&self, level: i64, unit: i64, flags: i64) -> &'static str {
            let (corto, dibujo, menu) = (flags & 1 != 0, flags & 2 != 0, flags & Function_UNIT_TEXT_MENU != 0);
            let st = |a, b, c| if corto { a } else if dibujo { b } else { c };
            if level == Pitch_LEVEL_FREQUENCY {
                match kPitch_unit(unit as i32) {
                    kPitch_unit::HERTZ => if menu { "Hertz" } else { "Hz" }, kPitch_unit::HERTZ_LOGARITHMIC => if menu { "Hertz (logarithmic)" } else if corto && dibujo { "%%Hz%" } else { "Hz" }, kPitch_unit::MEL => "mel", kPitch_unit::LOG_HERTZ => if menu { "logHertz" } else { "logHz" },
                    kPitch_unit::SEMITONES_1 => st("st__1_", "semitones %%re% 1 Hz", "semitones re 1 Hz"), kPitch_unit::SEMITONES_100 => st("st__100_", "semitones %%re% 100 Hz", "semitones re 100 Hz"),
                    kPitch_unit::SEMITONES_200 => st("st__200_", "semitones %%re% 200 Hz", "semitones re 200 Hz"), kPitch_unit::SEMITONES_440 => st("st__a_", "semitones %%re% 440 Hz", "semitones re 440 Hz"),
                    kPitch_unit::ERB => if corto { "erb" } else { "ERB" }, _ => "",
                }
            } else if level == Pitch_LEVEL_STRENGTH { if unit == Pitch_STRENGTH_UNIT_HARMONICS_NOISE_DB { "dB" } else { "" } } else { "unknown" }
        }
        fn v_isUnitLogarithmic(&self, level: i64, unit: i64) -> bool { level == Pitch_LEVEL_FREQUENCY && unit == kPitch_unit::HERTZ_LOGARITHMIC.0 as i64 }
        fn v_convertToNonlogarithmic(&self, value: f64, level: i64, unit: i64) -> f64 { if self.v_isUnitLogarithmic(level, unit) { pow(10.0, value) } else { value } }
        fn v_convertStandardToSpecialUnit(&self, value: f64, level: i64, unit: i64) -> f64 {
            if level == Pitch_LEVEL_FREQUENCY {
                let st = |r: f64| if value <= 0.0 { undefined } else { (12.0 / NUMln2) * log(value / r) };
                match kPitch_unit(unit as i32) {
                    kPitch_unit::HERTZ => value, kPitch_unit::HERTZ_LOGARITHMIC | kPitch_unit::LOG_HERTZ => if value <= 0.0 { undefined } else { log10(value) },
                    kPitch_unit::MEL => NUMhertzToMel(value), kPitch_unit::SEMITONES_1 => st(1.0), kPitch_unit::SEMITONES_100 => st(100.0), kPitch_unit::SEMITONES_200 => st(200.0), kPitch_unit::SEMITONES_440 => st(440.0),
                    kPitch_unit::ERB => NUMhertzToErb(value), _ => undefined,
                }
            } else {
                match unit {
                    Pitch_STRENGTH_UNIT_AUTOCORRELATION => value,
                    Pitch_STRENGTH_UNIT_NOISE_HARMONICS_RATIO => if value <= 1e-15 { 1e15 } else if value > 1.0 - 1e-15 { 1e-15 } else { (1.0 - value) / value },
                    Pitch_STRENGTH_UNIT_HARMONICS_NOISE_DB => if value <= 1e-15 { -150.0 } else if value > 1.0 - 1e-15 { 150.0 } else { 10.0 * log10(value / (1.0 - value)) },
                    _ => undefined,
                }
            }
        }
        fn v_convertSpecialToStandardUnit(&self, value: f64, level: i64, unit: i64) -> f64 {
            if level != Pitch_LEVEL_FREQUENCY { return undefined; }
            let st = |r: f64| r * exp(value * (NUMln2 / 12.0));
            match kPitch_unit(unit as i32) {
                kPitch_unit::HERTZ => value, kPitch_unit::HERTZ_LOGARITHMIC | kPitch_unit::LOG_HERTZ => pow(10.0, value), kPitch_unit::MEL => NUMmelToHertz(value),
                kPitch_unit::SEMITONES_1 => st(1.0), kPitch_unit::SEMITONES_100 => st(100.0), kPitch_unit::SEMITONES_200 => st(200.0), kPitch_unit::SEMITONES_440 => st(440.0), kPitch_unit::ERB => NUMerbToHertz(value), _ => undefined,
            }
        } }
}
pub fn Pitch_util_frequencyIsVoiced(f: f64, ceiling: f64) -> bool { f > 0.0 && f < ceiling }
pub fn Sampled_init(me: &mut Sampled, xmin: f64, xmax: f64, nx: i64, dx: f64, x1: f64) { me.xmin = xmin; me.xmax = xmax; me.nx = nx; me.dx = dx; me.x1 = x1; }
pub fn kFormant_unit_getText(unit: kFormant_unit) -> &'static str { unit.text() }

/// AnyTier: cualquier clase con puntos en el tiempo.
pub trait PorTiempo: Data {
    fn f(&self) -> &Function;
    fn n(&self) -> i64;
    fn num(&self, i: i64) -> f64;
    fn quita(&mut self, i: i64);
}
macro_rules! por_tiempo { ($($c:ident)*) => { $(impl PorTiempo for $c {
    fn f(&self) -> &Function { self }
    fn n(&self) -> i64 { self.points.at.len() as i64 }
    fn num(&self, i: i64) -> f64 { self.points.at[u(i)].number }
    fn quita(&mut self, i: i64) { self.points.at.remove(u(i)); }
})* } }
por_tiempo!(RealTier PitchTier IntensityTier DurationTier AmplitudeTier SpectrumTier TextTier FormantTier);
impl PorTiempo for ERPTier {
    fn f(&self) -> &Function { self }
    fn n(&self) -> i64 { self.points.at.len() as i64 }
    fn num(&self, i: i64) -> f64 { self.points.at[u(i)].number }
    fn quita(&mut self, i: i64) { self.points.at.remove(u(i)); }
}
impl PorTiempo for VocalTractTier {
    fn f(&self) -> &Function { self }
    fn n(&self) -> i64 { self.d_vocalTracts.at.len() as i64 }
    fn num(&self, i: i64) -> f64 { self.d_vocalTracts.at[u(i)].number }
    fn quita(&mut self, i: i64) { self.d_vocalTracts.at.remove(u(i)); }
}

/// RealTier y las clases que salen de ella: lo que en Praat se elige con `klas`.
pub trait TierReal: Data + Default { fn real_mut(&mut self) -> &mut RealTier; fn real(&self) -> &RealTier; fn nombre() -> &'static str { Self::default().class_info().name } }
macro_rules! tier_real { ($($c:ident)*) => { $(impl TierReal for $c { fn real_mut(&mut self) -> &mut RealTier { self } fn real(&self) -> &RealTier { self } })* } }
tier_real!(RealTier PitchTier IntensityTier DurationTier AmplitudeTier SpectrumTier);

#[derive(Default, Clone, Copy)]
pub struct MelderCountAndFraction { pub count: i64, pub numerator: f64, pub denominator: f64 }
impl MelderCountAndFraction { pub fn get(&self) -> f64 { if self.denominator == 0.0 { undefined } else { self.numerator / self.denominator } } }
pub fn Function_init(me: &mut Function, xmin: f64, xmax: f64) { me.xmin = xmin; me.xmax = xmax; }

pub const Function_UNIT_TEXT_MENU: i64 = 0x00000004;   // Function.h
pub const Intensity_units_ENERGY: i64 = 1;   // Intensity.h
pub const Intensity_units_SONES: i64 = 2;   // Intensity.h
pub const Intensity_units_DB: i64 = 3;   // Intensity.h
pub const Intensity_averaging_MEDIAN: i64 = 0;   // Intensity.h
pub const Intensity_averaging_ENERGY: i64 = 1;   // Intensity.h
pub const Intensity_averaging_SONES: i64 = 2;   // Intensity.h
pub const Intensity_averaging_DB: i64 = 3;   // Intensity.h
pub const COMPRESSED_MODE_READ_FLOAT: i64 = 0;   // LongSound.h
pub const COMPRESSED_MODE_READ_SHORT: i64 = 1;   // LongSound.h
pub const Manipulation_OVERLAPADD: i64 = 1;   // Manipulation.h
pub const Manipulation_PULSES: i64 = 2;   // Manipulation.h
pub const Manipulation_PULSES_HUM: i64 = 3;   // Manipulation.h
pub const Manipulation_PITCH: i64 = 4;   // Manipulation.h
pub const Manipulation_PITCH_HUM: i64 = 5;   // Manipulation.h
pub const Manipulation_PULSES_PITCH: i64 = 6;   // Manipulation.h
pub const Manipulation_PULSES_PITCH_HUM: i64 = 7;   // Manipulation.h
pub const Manipulation_OVERLAPADD_NODUR: i64 = 8;   // Manipulation.h
pub const Manipulation_PULSES_FORMANT: i64 = 9;   // Manipulation.h
pub const Manipulation_PULSES_FORMANT_INTENSITY: i64 = 10;   // Manipulation.h
pub const Manipulation_PULSES_LPC: i64 = 11;   // Manipulation.h
pub const Manipulation_PULSES_LPC_INTENSITY: i64 = 12;   // Manipulation.h
pub const Manipulation_PITCH_LPC: i64 = 13;   // Manipulation.h
pub const Manipulation_PITCH_LPC_INTENSITY: i64 = 14;   // Manipulation.h
pub const Manipulation_PITCH_LPC_INT_DUR: i64 = 15;   // Manipulation.h
pub const Pitch_STRENGTH_UNIT_min: i64 = 0;   // Pitch.h
pub const Pitch_STRENGTH_UNIT_max: i64 = 2;   // Pitch.h
pub const Pitch_NEAREST: i64 = 0;   // Pitch.h
pub const Pitch_LINEAR: i64 = 1;   // Pitch.h
pub const PointProcess_to_Sound_phonation_DEFAULT_ADAPT_FACTOR: f64 = 1.0;   // PointProcess_and_Sound.h
pub const PointProcess_to_Sound_phonation_DEFAULT_MAXIMUM_PERIOD: f64 = 0.05;   // PointProcess_and_Sound.h
pub const PointProcess_to_Sound_phonation_DEFAULT_OPEN_PHASE: f64 = 0.7;   // PointProcess_and_Sound.h
pub const PointProcess_to_Sound_phonation_DEFAULT_COLLISION_PHASE: f64 = 0.03;   // PointProcess_and_Sound.h
pub const PointProcess_to_Sound_phonation_DEFAULT_POWER_1: f64 = 3.0;   // PointProcess_and_Sound.h
pub const PointProcess_to_Sound_phonation_DEFAULT_POWER_2: f64 = 4.0;   // PointProcess_and_Sound.h
pub const Sound_LEVEL_MONO: i64 = 0;   // Sound.h
pub const Sound_LEVEL_LEFT: i64 = 1;   // Sound.h
pub const Sound_LEVEL_RIGHT: i64 = 2;   // Sound.h
pub const Sound_TONE_COMPLEX_SINE: i64 = 0;   // Sound.h
pub const Sound_TONE_COMPLEX_COSINE: i64 = 1;   // Sound.h
pub const MARGIN: f64 = 0.01;   // LongSound.cpp
pub const USE_MEMMOVE: i64 = 1;   // LongSound.cpp
pub const PraatLibArg_OBJECT: i64 = 0;   // praat_Sound.cpp
pub const PraatLibArg_DOUBLE: i64 = 1;   // praat_Sound.cpp
pub const PraatLibArg_INT: i64 = 2;   // praat_Sound.cpp
pub const AC_HANNING: i64 = 0;   // Sound_to_Pitch.cpp
pub const AC_GAUSS: i64 = 1;   // Sound_to_Pitch.cpp
pub const FCC_NORMAL: i64 = 2;   // Sound_to_Pitch.cpp
pub const FCC_ACCURATE: i64 = 3;   // Sound_to_Pitch.cpp
pub const cc: f64 = 353.0;   // VocalTract_to_Spectrum.cpp
pub const rho: f64 = 1.14;   // VocalTract_to_Spectrum.cpp
pub const mu: f64 = 1.86e-5;   // VocalTract_to_Spectrum.cpp
pub const lambda: f64 = 0.0055;   // VocalTract_to_Spectrum.cpp
pub const cp: f64 = 240.0;   // VocalTract_to_Spectrum.cpp
pub const eta: f64 = 1.4;   // VocalTract_to_Spectrum.cpp
pub const shapeFactor: f64 = 2.0;   // VocalTract_to_Spectrum.cpp
pub const kTableEditor_MAXNUM_VISIBLE_COLUMNS: i64 = 100;   // TableEditor.h
pub const SIZE_INCHES: i64 = 80;   // TableEditor.cpp

// ---- melder/melder_colour.cpp (Paul Boersma)
pub const Melder_BLACK: Colour = [0.0; 3];
pub const Melder_WHITE: Colour = [1.0; 3];
pub const Melder_RED: Colour = [0.865, 0.034, 0.026];
pub const Melder_GREEN: Colour = [0.0, 0.5, 0.069];
pub const Melder_BLUE: Colour = [0.0, 0.0, 0.828];
pub const Melder_CYAN: Colour = [0.009, 0.669, 0.918];
pub const Melder_MAGENTA: Colour = [0.949, 0.033, 0.519];
pub const Melder_YELLOW: Colour = [0.984, 0.951, 0.02];
pub const Melder_MAROON: Colour = [0.5, 0.0, 0.0];
pub const Melder_LIME: Colour = [0.0, 1.0, 0.0];
pub const Melder_NAVY: Colour = [0.0, 0.0, 0.5];
pub const Melder_TEAL: Colour = [0.0, 0.5, 0.5];
pub const Melder_PURPLE: Colour = [0.5, 0.0, 0.5];
pub const Melder_OLIVE: Colour = [0.5, 0.5, 0.0];
pub const Melder_PINK: Colour = [1.0, 0.75, 0.75];
pub const Melder_SILVER: Colour = [0.75; 3];
pub const Melder_GREY: Colour = [0.5; 3];
pub fn MelderColour_equal(a: Colour, b: Colour) -> bool { a == b }
pub fn MelderColour_valid(c: Colour) -> bool { isdefined(c[0]) }
pub fn MelderColour_fromColourName(x: &str) -> Colour {
    match x.trim_start().to_lowercase().as_str() {
        "black" => Melder_BLACK, "white" => Melder_WHITE, "red" => Melder_RED, "green" => Melder_GREEN, "blue" => Melder_BLUE, "yellow" => Melder_YELLOW, "cyan" => Melder_CYAN, "magenta" => Melder_MAGENTA,
        "maroon" => Melder_MAROON, "lime" => Melder_LIME, "navy" => Melder_NAVY, "teal" => Melder_TEAL, "purple" => Melder_PURPLE, "olive" => Melder_OLIVE, "pink" => Melder_PINK, "silver" => Melder_SILVER, "grey" | "gray" => Melder_GREY,
        _ => [undefined; 3],
    }
}
pub fn MelderColour_fromNumberString(x: &str) -> Colour { [Melder_clipped(0.0, Melder_atof(x), 1.0); 3] }
pub fn MelderColour_fromRGBString(x: &str) -> Colour {
    let Some(x) = x.trim_start().strip_prefix('{') else { return [undefined; 3] };
    let c = |x: &str| Melder_clipped(0.0, Melder_atof(x), 1.0);
    let v: Vec<&str> = x.splitn(3, ',').collect();
    match v[..] { [a] => [c(a); 3], [a, b] => [c(a), c(b), 0.5], _ => [c(v[0]), c(v[1]), c(v[2])] }
}
pub fn MelderColour_fromColourNameOrNumberStringOrRGBString(x: &str) -> Colour {
    match x.trim_start().chars().next() { Some('{') => MelderColour_fromRGBString(x), Some('+' | '-' | '0'..='9') => MelderColour_fromNumberString(x.trim_start()), _ => MelderColour_fromColourName(x) }
}
pub fn MelderColour_fromColourNameOrRGBString(x: &str) -> Colour { if x.trim_start().starts_with('{') { MelderColour_fromRGBString(x) } else { MelderColour_fromColourName(x) } }
pub fn Melder_cyclingBackgroundColour(category: i64) -> Colour { [Melder_GREEN, Melder_SILVER, Melder_BLUE, Melder_YELLOW, Melder_RED, Melder_CYAN, Melder_MAROON, Melder_LIME, Melder_TEAL, Melder_MAGENTA][((category - 1) % 10) as usize] }
pub fn Melder_cyclingTextColour(category: i64) -> Colour { if (category - 1) % 2 == 0 { Melder_WHITE } else { Melder_BLACK } }

// ---- Constantes de cabeceras
pub const FilterBank_DBREF: f64 = 4e-10;
pub const FilterBank_DBFAC: f64 = 1.0;
pub const FilterBank_DBFLOOR: f64 = -20.0;
pub const FilterBank_HERTZ: i64 = 1;
pub const FilterBank_BARK: i64 = 2;
pub const FilterBank_MEL: i64 = 3;
pub const BandFilterSpectrogram_DBREF: f64 = 4e-10;
pub const BandFilterSpectrogram_DBFAC: f64 = 10.0;
pub const BandFilterSpectrogram_DBFLOOR: f64 = -100.0;
pub fn HZTOMEL(x: f64) -> f64 { NUMhertzToMel2(x) }
pub fn MELTOHZ(x: f64) -> f64 { NUMmelToHertz2(x) }
pub fn TO10LOG(x: f64) -> f64 { (10.0 / NUMln10) * log(x + 1e-30) }
pub fn EMPTY_STRING(x: &str) -> bool { x.is_empty() }
/// MAT::part copiada (part_MAT).
pub fn part_MAT(z: &MAT, a: i64, b: i64, c: i64, d: i64) -> MAT { let mut r = MAT::zero(max(0, b - a + 1) as usize, max(0, d - c + 1) as usize); for i in a..=b { for j in c..=d { r[p(i - a + 1, j - c + 1)] = z[p(i, j)]; } } r }
/// `char32 [n]` y Melder_sprint: el texto se corta en n - 1 letras.
pub fn Melder_sprint(n: usize, x: &str) -> String { x.chars().take(n - 1).collect() }

/// El print4 de TableOfReal.cpp, Transition.cpp y EditDistanceTable.cpp (iguales): un número en 39 letras como mucho.
pub fn print4(buffer: &mut String, value: f64, iformat: i64, _width: i64, precision: i64) {
    let g7 = || printf(value, 'g', 7);
    let t = if iformat == 4 {
        let (n, d) = NUMrationalize(value);
        if n == 0 { "0".into() } else if d > 1 { format!("{n}/{d}") } else { g7() }
    } else { printf(value, match iformat { 1 => 'f', 2 => 'e', _ => 'g' }, precision) };
    *buffer = t.chars().take(39).collect();
}

/// dwsys/Graphics_extensions.h (David Weenink): recorta segmentos en un rectángulo, según Skala (2005).
#[derive(Clone, Copy, Default)] struct HPoint { x: f64, y: f64, w: f64 }
pub struct LineSegmentClipper { corners: [HPoint; 4], edges: [HPoint; 4] }
fn hcross(a: HPoint, b: HPoint) -> HPoint { HPoint { x: fma(a.y, b.w, -(b.y * a.w)), y: fma(b.x, a.w, -(a.x * b.w)), w: fma(a.x, b.y, -(b.x * a.y)) } }
fn hin(a: HPoint, b: HPoint) -> f64 { fma(a.w, b.w, fma(a.x, b.x, a.y * b.y)) }
pub fn LineSegmentClipper_create(mut x1: f64, mut x2: f64, mut y1: f64, mut y2: f64) -> LineSegmentClipper {
    if x1 > x2 { std::mem::swap(&mut x1, &mut x2) }
    if y1 > y2 { std::mem::swap(&mut y1, &mut y2) }
    let h = |x, y| HPoint { x, y, w: 1.0 };
    let corners = [h(x1, y1), h(x2, y1), h(x2, y2), h(x1, y2)];
    LineSegmentClipper { corners, edges: std::array::from_fn(|i| hcross(corners[i], corners[(i + 1) % 4])) }
}
impl LineSegmentClipper {
    fn code(&self, p: HPoint) -> i32 {
        let c = &self.corners;
        (if p.x < c[0].x { 1 } else if p.x > c[2].x { 2 } else { 0 }) | (if p.y < c[0].y { 4 } else if p.y > c[2].y { 8 } else { 0 })
    }
    pub fn clip(&self, x1: &mut f64, y1: &mut f64, x2: &mut f64, y2: &mut f64) -> bool {
        const TAB1: [i32; 16] = [-1, 1, 1, 2, 2, -2, 1, 3, 3, 1, -2, 2, 2, 1, 1, -1];
        const TAB2: [i32; 16] = [-1, 4, 2, 4, 3, -2, 3, 4, 4, 3, -2, 3, 4, 2, 4, -1];
        const MASK: [i32; 16] = [-1, 4, 4, 2, 2, -2, 4, 8, 8, 4, -2, 2, 2, 4, 4, -1];
        let (mut from, mut to) = (HPoint { x: *x1, y: *y1, w: 1.0 }, HPoint { x: *x2, y: *y2, w: 1.0 });
        let (a, b) = (self.code(from), self.code(to));
        if a & b != 0 { return false; }
        if a | b != 0 {
            let q = hcross(from, to);
            let c = (0..4).filter(|&i| hin(q, self.corners[i]) >= 0.0).map(|i| 1usize << i).sum::<usize>();
            if c == 0 || c == 15 { return false; }
            assert!((c + 1) % 5 != 1);
            let e = |t: &[i32; 16]| self.edges[(t[c] - 1) as usize];
            if a != 0 && b != 0 { from = hcross(q, e(&TAB1)); to = hcross(q, e(&TAB2)); }
            else if a == 0 { to = hcross(q, e(if b & MASK[c] != 0 { &TAB1 } else { &TAB2 })); }
            else { from = hcross(q, e(if a & MASK[c] != 0 { &TAB1 } else { &TAB2 })); }
        }
        *x1 = from.x / from.w; *y1 = from.y / from.w; *x2 = to.x / to.w; *y2 = to.y / to.w;
        true
    }
}
pub fn LineSegmentClipper_clip(me: &LineSegmentClipper, x1: &mut f64, y1: &mut f64, x2: &mut f64, y2: &mut f64) -> bool { me.clip(x1, y1, x2, y2) }

// ---- Function.cpp, Sampled.cpp, SampledXY.cpp y AnyTier.cpp
pub fn Function_getUnitText(me: &dyn Muestras, level: i64, unit: i64, flags: i64) -> &'static str {
    me.v_getUnitText(level, unit, flags)
}
pub fn Function_isUnitLogarithmic(me: &dyn Muestras, level: i64, unit: i64) -> bool {
    me.v_isUnitLogarithmic(level, unit)
}
pub fn Function_convertStandardToSpecialUnit(me: &dyn Muestras, value: f64, level: i64, unit: i64) -> f64 {
    if isdefined(value) { me.v_convertStandardToSpecialUnit(value, level, unit) } else { undefined }
}
pub fn Function_unidirectionalAutowindow(me: &Function, xmin: &mut f64, xmax: &mut f64) {
    if *xmin >= *xmax {
        *xmin = me.xmin;
        *xmax = me.xmax;
    }
}
pub fn Function_bidirectionalAutowindow(me: &Function, x1: &mut f64, x2: &mut f64) {
    if *x1 == *x2 {
        *x1 = me.xmin;
        *x2 = me.xmax;
    }
}
pub fn Function_intersectRangeWithDomain(me: &Function, x1: &mut f64, x2: &mut f64) -> bool {
    if *x1 == *x2 {
        return false;
    }
    if *x1 < *x2 {
        if *x1 < me.xmin {
            *x1 = me.xmin;
        }
        if *x2 > me.xmax {
            *x2 = me.xmax;
        }
        if *x2 <= *x1 {
            return false;
        }
    } else {
        if *x2 < me.xmin {
            *x2 = me.xmin;
        }
        if *x1 > me.xmax {
            *x1 = me.xmax;
        }
        if *x1 <= *x2 {
            return false;
        }
    }
    true
}
pub fn SampledXY_getWindowSamplesY(me: &SampledXY, fromY: f64, toY: f64, iymin: &mut i64, iymax: &mut i64) -> i64 {
    let riymin = 1.0 + Melder_roundUp((fromY - me.y1) / me.dy);
    let riymax = 1.0 + Melder_roundDown((toY - me.y1) / me.dy);
    *iymin = (if riymin < 1.0 { 1 } else { riymin as i64 });
    *iymax = (if riymax > me.ny as f64 { me.ny } else { riymax as i64 });
    if *iymin > *iymax {
        return 0;
    }
    *iymax - *iymin + 1
}
pub fn SampledXY_unidirectionalAutowindowY(me: &SampledXY, ymin: &mut f64, ymax: &mut f64) {
    if *ymin >= *ymax {
        *ymin = me.ymin;
        *ymax = me.ymax;
    }
}
pub fn AnyTier_timeToLowIndex(me: &dyn PorTiempo, time: f64) -> i64 {
    if me.n() == 0 {
        return 0;
    }
    let mut ileft = 1;
    let mut iright = me.n();
    let mut tleft = me.num(ileft);
    if time < tleft {
        return 0;
    }
    let mut tright = me.num(iright);
    if time >= tright {
        return iright;
    }
    while iright > ileft + 1 {
        let imid = (ileft + iright) / 2;
        let tmid = me.num(imid);
        if time < tmid {
            iright = imid;
            tright = tmid;
        } else {
            ileft = imid;
            tleft = tmid;
        }
    }
    ileft
}
pub fn AnyTier_timeToHighIndex(me: &dyn PorTiempo, time: f64) -> i64 {
    if me.n() == 0 {
        return 0;
    }
    let mut ileft = 1;
    let mut iright = me.n();
    let mut tleft = me.num(ileft);
    if time <= tleft {
        return 1;
    }
    let mut tright = me.num(iright);
    if time > tright {
        return iright + 1;
    }
    while iright > ileft + 1 {
        let imid = (ileft + iright) / 2;
        let tmid = me.num(imid);
        if time <= tmid {
            iright = imid;
            tright = tmid;
        } else {
            ileft = imid;
            tleft = tmid;
        }
    }
    iright
}
pub fn Sampled_getWindowSamples(me: &Sampled, xmin: f64, xmax: f64, ixmin: &mut i64, ixmax: &mut i64) -> i64 {
    let ixmin_real = 1.0 + Melder_roundUp((xmin - me.x1) / me.dx);
    let ixmax_real = 1.0 + Melder_roundDown((xmax - me.x1) / me.dx);
    *ixmin = (if ixmin_real < 1.0 { 1 } else { ixmin_real as i64 });
    *ixmax = (if ixmax_real > me.nx as f64 { me.nx } else { ixmax_real as i64 });
    if *ixmin > *ixmax {
        return 0;
    }
    *ixmax - *ixmin + 1
}
pub fn Sampled_getValueAtSample(me: &dyn Muestras, sampleNumber: i64, levelNumber: i64, unit: i64) -> f64 {
    if sampleNumber < 1 || sampleNumber > me.nx {
        return undefined;
    }
    me.v_getValueAtSample(sampleNumber, levelNumber, unit)
}
pub fn Sampled_getValueAtX(me: &dyn Muestras, x: f64, levelNumber: i64, unit: i64, interpolate: bool) -> R<f64> {
    if x < me.xmin || x > me.xmax {
        return Ok(undefined);
    }
    if interpolate {
        let index_real = Sampled_xToIndex(me, x);
        let leftIndex = Melder_ifloor(index_real)?;
        let mut nearIndex = 0;
        let mut farIndex = 0;
        let mut phase = index_real - leftIndex as f64;
        if phase < 0.5 {
            nearIndex = leftIndex;
            farIndex = leftIndex + 1;
        } else {
            farIndex = leftIndex;
            nearIndex = leftIndex + 1;
            phase = 1.0 - phase;
        }
        if nearIndex < 1 || nearIndex > me.nx {
            return Ok(undefined);
        }
        let nearValue = me.v_getValueAtSample(nearIndex, levelNumber, unit);
        if isundef(nearValue) {
            return Ok(undefined);
        }
        if farIndex < 1 || farIndex > me.nx {
            return Ok(nearValue);
        }
        let farValue = me.v_getValueAtSample(farIndex, levelNumber, unit);
        if isundef(farValue) {
            return Ok(nearValue);
        }
        return Ok(fma(phase, (farValue - nearValue), nearValue));
    }
    Ok(Sampled_getValueAtSample(me, Sampled_xToNearestIndex(me, x)?, levelNumber, unit))
}
pub fn getSumAndDefinitionRange(me: &dyn Muestras, mut xmin: f64, mut xmax: f64, levelNumber: i64, unit: i64, interpolate: bool, mut out_sum: Option<&mut f64>, mut out_definitionRange: Option<&mut f64>) -> R<()> {
    let mut sum = Largo::from(0.0);
    let mut definitionRange = Largo::from(0.0);
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    if Function_intersectRangeWithDomain(me, &mut xmin, &mut xmax) {
        if interpolate {
            let mut imin = 0;
            let mut imax = 0;
            if Sampled_getWindowSamples(me, xmin, xmax, &mut imin, &mut imax) > 0 {
                let leftEdge = fma(-0.5, me.dx, me.x1);
                let rightEdge = fma(me.nx as f64, me.dx, leftEdge);
                for isamp in imin..=imax {
                    let mut value = me.v_getValueAtSample(isamp, levelNumber, unit);
                    if isdefined(value) {
                        definitionRange += Largo::from(1.0);
                        sum += Largo::from(value);
                    }
                }
                if xmin > leftEdge {
                    let mut phase = (fma((imin - 1) as f64, me.dx, me.x1) - xmin) / me.dx;
                    let mut rightValue = Sampled_getValueAtSample(me, imin, levelNumber, unit);
                    let mut leftValue = Sampled_getValueAtSample(me, imin - 1, levelNumber, unit);
                    if isdefined(rightValue) {
                        definitionRange -= Largo::from(0.5);
                        sum -= Largo::from(0.5 * rightValue);
                        if isdefined(leftValue) {
                            definitionRange += Largo::from(phase);
                            sum += Largo::from(phase * fma(0.5 * phase, (leftValue - rightValue), rightValue));
                        } else {
                            if phase > 0.5 {
                                phase = 0.5;
                            }
                            definitionRange += Largo::from(phase);
                            sum += Largo::from(phase * rightValue);
                        }
                    } else if isdefined(leftValue) && phase > 0.5 {
                        definitionRange += Largo::from(phase - 0.5);
                        sum += Largo::from((phase - 0.5) * leftValue);
                    }
                }
                if xmax < rightEdge {
                    let mut phase = (xmax - fma((imax - 1) as f64, me.dx, me.x1)) / me.dx;
                    let mut leftValue = Sampled_getValueAtSample(me, imax, levelNumber, unit);
                    let mut rightValue = Sampled_getValueAtSample(me, imax + 1, levelNumber, unit);
                    if isdefined(leftValue) {
                        definitionRange -= Largo::from(0.5);
                        sum -= Largo::from(0.5 * leftValue);
                        if isdefined(rightValue) {
                            definitionRange += Largo::from(phase);
                            sum += Largo::from(phase * fma(0.5 * phase, (rightValue - leftValue), leftValue));
                        } else {
                            if phase > 0.5 {
                                phase = 0.5;
                            }
                            definitionRange += Largo::from(phase);
                            sum += Largo::from(phase * leftValue);
                        }
                    } else if isdefined(rightValue) && phase > 0.5 {
                        definitionRange += Largo::from(phase - 0.5);
                        sum += Largo::from((phase - 0.5) * rightValue);
                    }
                }
            } else {
                let leftValue = Sampled_getValueAtSample(me, imax, levelNumber, unit);
                let rightValue = Sampled_getValueAtSample(me, imin, levelNumber, unit);
                let mut phase1 = (xmin - fma((imax - 1) as f64, me.dx, me.x1)) / me.dx;
                let mut phase2 = (xmax - fma((imax - 1) as f64, me.dx, me.x1)) / me.dx;
                if imin == imax + 1 {
                    if isdefined(leftValue) {
                        if isdefined(rightValue) {
                            definitionRange += Largo::from(phase2 - phase1);
                            sum += Largo::from((phase2 - phase1) * fma(0.5 * (phase1 + phase2), (rightValue - leftValue), leftValue));
                        } else if phase1 < 0.5 {
                            if phase2 > 0.5 {
                                phase2 = 0.5;
                            }
                            definitionRange += Largo::from(phase2 - phase1);
                            sum += Largo::from((phase2 - phase1) * leftValue);
                        }
                    } else if isdefined(rightValue) && phase2 > 0.5 {
                        if phase1 < 0.5 {
                            phase1 = 0.5;
                        }
                        definitionRange += Largo::from(phase2 - phase1);
                        sum += Largo::from((phase2 - phase1) * rightValue);
                    }
                }
            }
        } else {
            let rimin = Sampled_xToIndex(me, xmin);
            let rimax = Sampled_xToIndex(me, xmax);
            if rimax >= 0.5 && rimin < me.nx as f64 + 0.5 {
                let imin = (if rimin < 0.5 { 0 } else { Melder_iround(rimin)? });
                let imax = (if rimax >= me.nx as f64 + 0.5 { me.nx + 1 } else { Melder_iround(rimax)? });
                for isamp in imin + 1..imax {
                    let mut value = me.v_getValueAtSample(isamp, levelNumber, unit);
                    if isdefined(value) {
                        definitionRange += Largo::from(1.0);
                        sum += Largo::from(value);
                    }
                }
                if imin == imax {
                    let mut value = me.v_getValueAtSample(imin, levelNumber, unit);
                    if isdefined(value) {
                        let mut phase = rimax - rimin;
                        definitionRange += Largo::from(phase);
                        sum += Largo::from(phase * value);
                    }
                } else {
                    if imin >= 1 {
                        let mut value = me.v_getValueAtSample(imin, levelNumber, unit);
                        if isdefined(value) {
                            let mut phase = imin as f64 - rimin + 0.5;
                            definitionRange += Largo::from(phase);
                            sum += Largo::from(phase * value);
                        }
                    }
                    if imax <= me.nx {
                        let value = me.v_getValueAtSample(imax, levelNumber, unit);
                        if isdefined(value) {
                            let phase = rimax - imax as f64 + 0.5;
                            definitionRange += Largo::from(phase);
                            sum += Largo::from(phase * value);
                        }
                    }
                }
            }
        }
    }
    if let Some(out_sum) = out_sum.as_deref_mut() {
        *out_sum = sum.f64();
    }
    if let Some(out_definitionRange) = out_definitionRange.as_deref_mut() {
        *out_definitionRange = definitionRange.f64();
    }
    Ok(())
}
pub fn Sampled_getMean(me: &dyn Muestras, xmin: f64, xmax: f64, levelNumber: i64, unit: i64, interpolate: bool) -> R<f64> {
    let mut sum = 0.0;
    let mut definitionRange = 0.0;
    getSumAndDefinitionRange(me, xmin, xmax, levelNumber, unit, interpolate, Some(&mut sum), Some(&mut definitionRange))?;
    Ok(if definitionRange <= 0.0 { undefined } else { sum / definitionRange })
}
pub fn Vector_getMean(me: &Vector, xmin: f64, xmax: f64, channel: i64) -> R<f64> {
    Ok(Sampled_getMean(me, xmin, xmax, channel, 0, true)?)
}

// ---- Fórmulas (sys/Formula.cpp, en ../interprete). El `interpreter` de C++ es aquí el Praat que tiene al intérprete dentro.
use praat_interprete::formula::{Resultado, EXPRESSION_TYPE_NUMERIC};
/// Formula_compile (interpreter, me, expresión, kFormula_EXPRESSION_TYPE_NUMERIC, true): la fórmula ve una copia de `me`.
pub fn compila<T: Data + Clone + 'static>(interpreter: &mut Praat, me: &T, expresion: &str) -> R<()> {
    let o: praat_interprete::Obj = std::rc::Rc::new(std::cell::RefCell::new(Box::new(me.clone()) as Box<dyn Data>));
    let i = interpreter.interprete(); interpreter.Formula_compile(Some(&i), Some(o), expresion, EXPRESSION_TYPE_NUMERIC, true)
}
/// Formula_run (fila, columna) y result.numericResult.
pub fn celda(interpreter: &mut Praat, fila: i64, col: i64) -> R<f64> { match interpreter.Formula_run(fila, col)? { Resultado::Numero(x) => Ok(x), _ => unreachable!() } }
/// Matrix_formula (me, expresión, interpreter, target)
pub fn Matrix_formula(me: &Matrix, expresion: &str, interpreter: &mut Praat, target: &mut Matrix) -> R<()> {
    (|| { compila(interpreter, me, expresion)?; for r in 1..=me.ny { for c in 1..=me.nx { target.z[p(r, c)] = celda(interpreter, r, c)?; } } Ok(()) })().context(|| format!("{}: formula not completed.", messageName(me)))
}
/// `%.<precision><letra>` de printf.
pub fn printf(value: f64, letra: char, precision: i64) -> String {
    if value.is_nan() { return if value.is_sign_negative() { "-nan" } else { "nan" }.into(); }
    if value.is_infinite() { return if value < 0.0 { "-inf" } else { "inf" }.into(); }
    let k = if precision < 0 { 6 } else { precision as usize };
    match letra {
        'f' => format!("{value:.k$}"),
        'e' => { let t = format!("{value:.k$e}"); let (a, b) = t.split_once('e').unwrap(); let b: i32 = b.parse().unwrap(); format!("{a}e{}{:02}", if b < 0 { '-' } else { '+' }, b.abs()) }
        _ => ftoa::percent_g(value, k),
    }
}
/// melder_ftoa: Melder_half y el resto con sus nombres de C++.
pub fn Melder_graphicalHalf(x: f64) -> String { ftoa::graphical_half(x) }
/// `double *y = &buffer [1 - primero]` de C++: se indexa con u(i) para i = primero, primero + 1…
pub struct Corrido(pub Vec<f64>, pub i64);
impl Corrido { pub fn new(n: i64, primero: i64) -> Self { Self(vec![0.0; n.max(0) as usize], primero) } pub fn desde(&self, i: i64) -> &[f64] { &self.0[(i - self.1) as usize..] } }
impl std::ops::Index<usize> for Corrido { type Output = f64; fn index(&self, i: usize) -> &f64 { &self.0[(i as i64 + 1 - self.1) as usize] } }
impl std::ops::IndexMut<usize> for Corrido { fn index_mut(&mut self, i: usize) -> &mut f64 { &mut self.0[(i as i64 + 1 - self.1) as usize] } }
/// `me` visto como otra de sus clases, cuando viene de una colección de objetos cualesquiera.
pub fn como<T: 'static>(x: &dyn Data) -> &T { x.as_any().downcast_ref::<T>().unwrap_or_else(|| panic!("clase equivocada: {}", x.class_info().name)) }

impl From<kGraphics_horizontalAlignment> for H { fn from(a: kGraphics_horizontalAlignment) -> H { if a == kGraphics_horizontalAlignment::LEFT { H::Left } else if a == kGraphics_horizontalAlignment::CENTRE { H::Centre } else { H::Right } } }
pub fn TextGrid_checkSpecifiedTierNumberWithinRange(me: &TextGrid, tierNumber: i64) -> R<&dyn Data> {
    if tierNumber < 1 {
        return throw(format!("{}: the specified tier number is {}, but should be at least 1.", messageName(me), tierNumber));
    }
    if tierNumber > me.tiers.as_ref().unwrap().items.len() as i64 {
        return throw(format!("{}: the specified tier number ({}) exceeds my number of tiers ({}).", messageName(me), tierNumber, me.tiers.as_ref().unwrap().items.len() as i64));
    }
    Ok(&*me.tiers.as_ref().unwrap().items[u(tierNumber)])
}
pub fn PitchTier_create(tmin: f64, tmax: f64) -> R<PitchTier> { let mut me = PitchTier::default(); me.xmin = tmin; me.xmax = tmax; Ok(me) }
pub fn RealTier_getXAtIndex(me: &RealTier, i: i64) -> f64 { me.points.at[u(i)].number }
/// dwtools/KlattGrid.cpp: extremos de las líneas de un dibujo de conexiones.
#[derive(Clone, Default)] pub struct connections { pub numberOfConnections: i64, pub x: Vec<f64>, pub y: Vec<f64> }
pub const FFNet_COST_MSE: i64 = 1;
pub const Graphics_ARROW: i64 = 1;
pub const Graphics_TWOWAYARROW: i64 = 2;
pub const Graphics_LINE: i64 = 3;
pub const Art_Speaker_meshCount: i64 = 27;


/// melder/melder_require.h
pub fn fixUnspecifiedRange(a: &mut i64, b: &mut i64, maximo: i64) { if *a == 0 { *a = 1 } if *b == 0 { *b = maximo } }
pub fn fixUnspecifiedElementRange<T>(a: &mut i64, b: &mut i64, x: &[T]) { fixUnspecifiedRange(a, b, x.len() as i64) }
pub fn fixUnspecifiedRowRange(a: &mut i64, b: &mut i64, x: &MAT) { fixUnspecifiedRange(a, b, x.nrow as i64) }
pub fn fixUnspecifiedColumnRange(a: &mut i64, b: &mut i64, x: &MAT) { fixUnspecifiedRange(a, b, x.ncol as i64) }
pub const Pitch_speckle_NO: bool = false;
pub const Pitch_speckle_YES: bool = true;
/// stat/Table.cpp
pub fn Table_columnNamesToNumbers(me: &Table, columnNames: &[String]) -> R<Vec<i64>> { columnNames.iter().map(|n| alg::Table_columnNameToNumber_e(me, n)).collect() }
/// stat/Regression.cpp
pub fn Regression_getFactorIndexFromFactorName_e(me: &Regression, factorName: &str) -> R<i64> {
    me.parameters.at.iter().position(|p| s(&p.label) == factorName).map_or_else(|| throw(format!("{} has no parameter named \"{factorName}\".", messageName(me))), |i| Ok(i as i64 + 1))
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/: las funciones de Praat (Paul Boersma, David Weenink, Erez Volk y otros), un módulo por .cpp. Aquí, lo que está en los .h y los métodos virtuales.
#![allow(unused_variables, unused_mut, unused_assignments, unused_parens, unused_imports, clippy::all)]
use crate::comun::*;
use crate::stat::*;
pub mod constantes;
pub use constantes::*;
pub mod virtuales;
pub use virtuales::*;
macro_rules! modulos { ($($m:ident $f:literal)*) => { $(#[path = $f] pub mod $m; pub use $m::*;)* } }
modulos!(f_LongSound "LongSound.rs" f_info "info.rs" f_Strings "Strings.rs" f_Function "Function.rs" f_Sampled "Sampled.rs" f_SampledXY "SampledXY.rs" f_Matrix "Matrix.rs" f_Vector "Vector.rs" f_Matrix_and_Pitch "Matrix_and_Pitch.rs" f_Matrix_and_PointProcess "Matrix_and_PointProcess.rs" f_Matrix_and_Polygon "Matrix_and_Polygon.rs" f_ParamCurve "ParamCurve.rs" f_Polygon "Polygon.rs" f_Sound "Sound.rs" f_RealTier "RealTier.rs" f_AnyTier "AnyTier.rs" f_PointProcess "PointProcess.rs" f_AmplitudeTier "AmplitudeTier.rs" f_DurationTier "DurationTier.rs" f_IntensityTier "IntensityTier.rs" f_PitchTier "PitchTier.rs" f_FormantTier "FormantTier.rs" f_SpectrumTier "SpectrumTier.rs" f_H1minusH2Tier "H1minusH2Tier.rs" f_Pitch "Pitch.rs" f_Formant "Formant.rs" f_FormantGrid "FormantGrid.rs" f_TextGrid "TextGrid.rs" f_Spectrum "Spectrum.rs" f_Spectrogram "Spectrogram.rs" f_Ltas "Ltas.rs" f_Ltas_to_SpectrumTier "Ltas_to_SpectrumTier.rs" f_Intensity "Intensity.rs" f_Harmonicity "Harmonicity.rs" f_Excitation "Excitation.rs" f_Cochleagram "Cochleagram.rs" f_Cochleagram_and_Excitation "Cochleagram_and_Excitation.rs" f_Excitation_to_Formant "Excitation_to_Formant.rs" f_PitchTier_to_PointProcess "PitchTier_to_PointProcess.rs" f_PitchTier_to_Sound "PitchTier_to_Sound.rs" f_Pitch_AnyTier_to_PitchTier "Pitch_AnyTier_to_PitchTier.rs" f_Pitch_Intensity "Pitch_Intensity.rs" f_Pitch_to_PitchTier "Pitch_to_PitchTier.rs" f_Pitch_to_PointProcess "Pitch_to_PointProcess.rs" f_Pitch_to_Sound "Pitch_to_Sound.rs" f_PointProcess_and_Sound "PointProcess_and_Sound.rs" f_Sound_PointProcess "Sound_PointProcess.rs" f_Sound_and_Spectrogram "Sound_and_Spectrogram.rs" f_Sound_and_Spectrum "Sound_and_Spectrum.rs" f_Sound_enhance "Sound_enhance.rs" f_Sound_to_Cochleagram "Sound_to_Cochleagram.rs" f_Sound_to_Formant "Sound_to_Formant.rs" f_Sound_to_Harmonicity "Sound_to_Harmonicity.rs" f_Sound_to_Harmonicity_GNE "Sound_to_Harmonicity_GNE.rs" f_Sound_to_Intensity "Sound_to_Intensity.rs" f_Sound_to_Pitch "Sound_to_Pitch.rs" f_Sound_to_PointProcess "Sound_to_PointProcess.rs" f_Spectrum_and_Spectrogram "Spectrum_and_Spectrogram.rs" f_Spectrum_to_Excitation "Spectrum_to_Excitation.rs" f_Spectrum_to_Formant "Spectrum_to_Formant.rs" f_TextGrid_Sound "TextGrid_Sound.rs" f_Transition "Transition.rs" f_VocalTract "VocalTract.rs" f_VocalTract_to_Spectrum "VocalTract_to_Spectrum.rs" f_VoiceAnalysis "VoiceAnalysis.rs" f_Manipulation "Manipulation.rs" f_Distributions_and_Transition "Distributions_and_Transition.rs" f_Strings_extensions "Strings_extensions.rs" f_TextGrid_extensions "TextGrid_extensions.rs" f_WordList "WordList.rs" f_SpellingChecker "SpellingChecker.rs" f_Photo "Photo.rs");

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
        fn v_getUnitText(&self, level: i64, unit: i64, _flags: i64) -> &'static str {
            // Sin banderas de gráficos ni de menú: así lo piden todas las consultas.
            if level == Pitch_LEVEL_FREQUENCY {
                match kPitch_unit(unit as i32) {
                    kPitch_unit::HERTZ | kPitch_unit::HERTZ_LOGARITHMIC => "Hz", kPitch_unit::MEL => "mel", kPitch_unit::LOG_HERTZ => "logHz",
                    kPitch_unit::SEMITONES_1 => "semitones re 1 Hz", kPitch_unit::SEMITONES_100 => "semitones re 100 Hz", kPitch_unit::SEMITONES_200 => "semitones re 200 Hz", kPitch_unit::SEMITONES_440 => "semitones re 440 Hz",
                    kPitch_unit::ERB => "ERB", _ => "",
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

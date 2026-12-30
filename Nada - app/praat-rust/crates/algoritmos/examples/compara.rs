// SPDX-License-Identifier: GPL-3.0-or-later
//! Ejecuta los casos de pruebas/comparar.py. Uso: compara CARPETA, con CARPETA/casos.tsv: salida, operación y argumentos.
//! Un argumento `@nombre` es el objeto CARPETA/nombre.txt; los objetos que salen se guardan ahí mismo como texto de Praat.
use praat_algoritmos::comun::*;
use praat_algoritmos::dwsys::{ChebyshevSeries::*, FunctionSeries::*, LegendreSeries::*, Polynomial::*, Roots::*};
use praat_algoritmos::fon::*;
use praat_algoritmos::dwsys::{Permutation::*, Spline::*};
use praat_algoritmos::dwtools::{Polynomial_to_Spectrum::*, Roots_to_Spectrum::*, DataModeler::*};
use praat_algoritmos::fon2::*;
use praat_algoritmos::tabla::*;
use praat_objetos::enums::{kDataModelerData, kDataModelerFunction, kDataModelerParameterStatus, kDataModelerWeights, kFormantModelerWeights};
use praat_algoritmos::lpc::{FormantModeler::*, FormantPath::*, Formant_extensions::*, LPC_and_Tube::*, VocalTractTier::*, CPP::*, Cepstrum_and_Spectrum::*, PowerCepstrogram::*, PowerCepstrum::*, Sound_and_Cepstrum::*, Sound_to_CPP::*, Sound_to_PowerCepstrogram::*, LPC::*, LPC_and_Cepstrumc::*, LPC_and_Formant::*, LPC_and_LFCC::*, LPC_and_LineSpectralFrequencies::*, LPC_and_Polynomial::*, LPC_to_Spectrogram::*, LPC_to_Spectrum::*,
    LineSpectralFrequencies::*, Sound_and_LPC::*, Sound_to_Formant_mt::*};
use praat_melder::writefile::OutputEncoding;
use praat_objetos::{clases::*, data, thing::Data};
use std::path::{Path, PathBuf};

#[path = "../pruebas/ops_matrices.rs"] mod ops_matrices;
#[path = "../pruebas/ops_tablas.rs"] mod ops_tablas;
#[path = "../pruebas/ops_redes.rs"]
mod ops_redes;
#[path = "../pruebas/ops_gram.rs"]
mod ops_gram;
#[path = "../pruebas/ops_sonidos.rs"] mod ops_sonidos;
#[path = "../pruebas/ops_multi.rs"] mod ops_multi;
enum V { O(Box<dyn Data>), T(String) }
fn o<T: Data>(x: T) -> R<V> { Ok(V::O(Box::new(x))) }
fn n(x: f64) -> R<V> { Ok(V::T(d(x))) }
fn l(x: &[f64]) -> R<V> { Ok(V::T(x.iter().map(|x| d(*x)).collect::<Vec<_>>().join(" "))) }
struct A { a: Vec<String>, objetos: Vec<Option<Box<dyn Data>>> }
impl A {
    fn o<T: 'static>(&self, i: usize) -> &T { self.objetos[i].as_ref().unwrap_or_else(|| panic!("argumento {i}")).as_any().downcast_ref().expect("clase") }
    fn m<T: 'static>(&mut self, i: usize) -> &mut T { self.objetos[i].as_mut().expect("objeto").as_any_mut().downcast_mut().expect("clase") }
    fn f(&self, i: usize) -> f64 { let s = &self.a[i]; if s == "undefined" { f64::NAN } else { s.parse().unwrap_or_else(|_| panic!("número {s}")) } }
    fn pk(&self, i: usize) -> kVector_peakInterpolation { kVector_peakInterpolation::value(&self.a[i]) }
    fn ajuste(&self, i: usize) -> Ajuste { (self.f(i), self.f(i + 1), kCepstrum_trendType::value(&self.a[i + 2]), kCepstrum_trendFit::value(&self.a[i + 3])) }
    fn i(&self, i: usize) -> i64 { self.a[i].parse().unwrap_or_else(|_| panic!("entero {}", self.a[i])) }
    fn b(&self, i: usize) -> bool { self.a[i] == "yes" }
    #[allow(dead_code)] fn v(&self, i: usize) -> Vec<f64> { self.a[i].split_whitespace().map(|x| x.parse().unwrap()).collect() }
    #[allow(dead_code)] fn iv(&self, i: usize) -> Vec<i64> { self.a[i].split_whitespace().map(|x| x.parse().unwrap()).collect() }
}
fn wav(ruta: &str, desde: usize, cuantas: usize) -> Sound {
    let b = std::fs::read(ruta).expect("wav");
    let u16_ = |p: usize| u16::from_le_bytes([b[p], b[p + 1]]) as usize;
    let u32_ = |p: usize| u32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]]) as usize;
    let (mut p, mut canales, mut fs, mut bits) = (12, 1, 0, 16);
    loop {
        let largo = u32_(p + 4);
        if &b[p..p + 4] == b"fmt " { canales = u16_(p + 10); fs = u32_(p + 12); bits = u16_(p + 22); }
        if &b[p..p + 4] == b"data" {
            assert_eq!(bits, 16);
            let total = largo.min(b.len() - p - 8) / 2 / canales;
            let nx = cuantas.min(total - desde);
            let mut s = Sound_create(canales as i64, 0.0, nx as f64 / fs as f64, nx as i64, 1.0 / fs as f64, 0.5 / fs as f64);
            for c in 0..canales { for i in 0..nx { let q = p + 8 + 2 * ((desde + i) * canales + c); s.z[(c + 1, i + 1)] = i16::from_le_bytes([b[q], b[q + 1]]) as f64 / 32768.0 } }
            return s;
        }
        p += 8 + largo + largo % 2;
    }
}
/// Vocal sintética con ruido (determinista), un hueco de silencio y, si hay dos canales, el segundo distinto.
fn sintetico(fs: f64, nx: i64, canales: i64, tipo: i64) -> Sound {
    let mut s = Sound_create(canales, 0.0, nx as f64 / fs, nx, 1.0 / fs, 0.5 / fs);
    let mut semilla = 12345u64 + tipo as u64;
    let mut azar = || { semilla = semilla.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (semilla >> 33) as f64 / (1u64 << 31) as f64 * 2.0 - 1.0 };
    for c in 1..=canales as usize {
        let f0 = 110.0 * c as f64 + 13.0 * tipo as f64;
        let mut m = vec![[0.0f64; 2]; 4];
        for i in 1..=nx as usize {
            let t = i as f64 / fs;
            let pulso = if (t * f0).fract() < ((i - 1) as f64 / fs * f0).fract() { 1.0 } else { 0.0 };
            let mut x = if tipo == 3 { azar() * 0.1 } else { pulso + 0.003 * azar() };
            for (k, (f, b)) in [(700.0, 80.0), (1220.0, 90.0), (2600.0, 120.0), (3300.0, 200.0)].iter().enumerate() {
                let r = (-std::f64::consts::PI * b / fs).exp();
                let y = x * 0.2 + 2.0 * r * (std::f64::consts::TAU * f * (1.0 + 0.1 * t) / fs).cos() * m[k][0] - r * r * m[k][1];
                m[k] = [y, m[k][0]];
                x = y;
            }
            if tipo == 2 && t > 0.3 && t < 0.45 { x = 0.0; m = vec![[0.0; 2]; 4]; }
            s.z[(c, i)] = x * 0.2;
        }
    }
    s
}
fn serie(a: &A) -> &dyn Serie { como_serie(&**a.objetos[0].as_ref().unwrap()).unwrap() }
fn op(nombre: &str, a: &mut A) -> R<V> {
    use praat_algoritmos::artsynth as art;
    use praat_algoritmos::dwtools::MixingMatrix::*;
    let muscle = |i: usize| praat_objetos::enums::kArt_muscle::value(&a.a[i]).0 as i64;
    match nombre {
        "Formant_formula" => {
            let mut x: Formant = copia(a.o(0));
            Formant_formula(&mut x, a.f(1), a.f(2), a.i(3), a.i(4), &mut interprete_local(), &a.a[5])?;
            o(x)
        }
        "MixingMatrix_createSimple" => o(MixingMatrix_createSimple(a.i(2), a.i(1), &a.a[3])?),
        "MixingMatrix_setStandardChannelInterpretation" => {
            let mut x: MixingMatrix = copia(a.o(0));
            MixingMatrix_setStandardChannelInterpretation(&mut x);
            o(x)
        }
        "MixingMatrix_multiplyInputChannel" => {
            let mut x: MixingMatrix = copia(a.o(0));
            MixingMatrix_multiplyInputChannel(&mut x, a.i(1), a.f(2));
            o(x)
        }
        "Art_create" => o(art::Art_create()),
        "Speaker_create" => o(art::Speaker_create(&a.a[1], a.i(2) as i16)),
        "Artword_create" => o(art::Artword_create(a.f(1))),
        "Artword_setTarget" => {
            let mut x: Artword = copia(a.o(0));
            art::Artword_setTarget(&mut x, muscle(3), a.f(1), a.f(2))?;
            o(x)
        }
        "Artword_getTarget" => n(art::Artword_getTarget(&mut copia(a.o(0)), muscle(2), a.f(1))),
        "Artword_to_Art" => o(art::Artword_to_Art(&mut copia(a.o(0)), a.f(1))),
        "Art_Speaker_to_VocalTract" => o(art::Art_Speaker_to_VocalTract(a.o(0), a.o(1))?),
        "Artword_Speaker_to_Sound" => {
            praat_numeros::NUMrandom_initializeWithSeedUnsafelyButPredictably(5);
            let mut traces = [const { None }; 9];
            let [w1,w2,w3,p1,p2,p3,v1,v2,v3] = &mut traces;
            let sound = art::Artword_Speaker_to_Sound(&mut copia(a.o(0)), a.o(1), a.f(2), a.i(3),
                Some(w1), a.i(4), Some(w2), a.i(5), Some(w3), a.i(6),
                Some(p1), a.i(7), Some(p2), a.i(8), Some(p3), a.i(9),
                Some(v1), a.i(10), Some(v2), a.i(11), Some(v3), a.i(12))?;
            let k = a.i(13) as usize;
            if k == 0 { o(sound) } else { o(traces[k-1].take().unwrap()) }
        }
        "wav" => o(wav(&a.a[0], a.i(1) as usize, a.i(2) as usize)),
        "sintetico" => o(sintetico(a.f(0), a.i(1), a.i(2), a.i(3))),
        // Cepstrum
        "Sound_to_PowerCepstrogram" => o(Sound_to_PowerCepstrogram(a.o(0), a.f(1), a.f(2), a.f(3), a.f(4))?),
        "Sound_to_PowerCepstrogram_hillenbrand" => o(Sound_to_PowerCepstrogram_hillenbrand(a.o(0), a.f(1), a.f(2))?),
        "Sound_to_CPP" => o(Sound_to_CPP(a.o(0), a.f(1), a.f(2), a.f(3), a.f(4), a.f(5), a.b(6), a.f(7), a.f(8), a.pk(9), a.ajuste(10))?),
        "PowerCepstrogram_smooth" => o(PowerCepstrogram_smooth(a.o(0), a.f(1), a.f(2))?),
        "PowerCepstrogram_subtractTrend" => o(PowerCepstrogram_subtractTrend(a.o(0), a.ajuste(1))?),
        "PowerCepstrogram_subtractTrend_inplace" => { let mut m: PowerCepstrogram = copia(a.o(0)); PowerCepstrogram_subtractTrend_inplace(&mut m, a.ajuste(1))?; o(m) }
        "PowerCepstrogram_getCPPS" => n(PowerCepstrogram_getCPPS(a.o(0), a.b(1), a.f(2), a.f(3), a.f(4), a.f(5), a.f(6), a.pk(7), a.ajuste(8))?),
        "PowerCepstrogram_getCPPS_hillenbrand" => n(PowerCepstrogram_getCPPS_hillenbrand(a.o(0), a.b(1), a.f(2), a.f(3), a.f(4), a.f(5))?),
        "PowerCepstrogram_to_CPP" => o(PowerCepstrogram_to_CPP(a.o(0), a.f(1), a.f(2), a.pk(3), a.ajuste(4))?),
        "PowerCepstrogram_to_PowerCepstrum_slice" => o(PowerCepstrogram_to_PowerCepstrum_slice(a.o(0), a.f(1))?),
        "PowerCepstrogram_to_Matrix" => o(PowerCepstrogram_to_Matrix(a.o(0))),
        "PowerCepstrogram_to_Table_hillenbrand" => o(PowerCepstrogram_to_Table_hillenbrand(a.o(0), a.f(1), a.f(2))?),
        "PowerCepstrogram_to_Table_CPP" => o(PowerCepstrogram_to_Table_CPP(a.o(0), a.b(1), a.b(2), a.b(5), (a.i(3), a.i(4), a.i(6)), a.f(7), a.f(8), a.f(9), a.pk(10), a.ajuste(11))?),
        "PowerCepstrogram_to_Table_CPPvalues" => o(PowerCepstrogram_to_Table_CPPvalues(a.o(0), a.f(1), a.f(2), a.f(3), a.pk(4), a.ajuste(5))?),
        "PowerCepstrogram_to_Table_peakProminence" => o(PowerCepstrogram_to_Table_peakProminence(a.o(0), a.f(1), a.f(2), a.f(3), a.pk(4), a.ajuste(5))?),
        "PowerCepstrum_getPeak" => n(PowerCepstrum_getMaximumAndQuefrency_pitch(a.o(0), a.f(1), a.f(2), a.pk(3))?.0),
        "PowerCepstrum_getQuefrencyOfPeak" => n(PowerCepstrum_getMaximumAndQuefrency_pitch(a.o(0), a.f(1), a.f(2), a.pk(3))?.1),
        "PowerCepstrum_getMaximumAndQuefrency_q" => n(PowerCepstrum_getMaximumAndQuefrency_q(a.o(0), a.f(1), a.f(2), kCepstrum_peakInterpolation::value(&a.a[3]))?.0),
        "PowerCepstrum_getRNR" => n(PowerCepstrum_getRNR(a.o(0), a.f(1), a.f(2), a.f(3))?),
        "PowerCepstrum_getPeakProminence_hillenbrand" => n(PowerCepstrum_getPeakProminence_hillenbrand(a.o(0), a.f(1), a.f(2))?.0),
        "PowerCepstrum_getPeakProminence" => { let (x, y, t, m) = a.ajuste(4); n(PowerCepstrum_getPeakProminence(a.o(0), a.f(1), a.f(2), a.pk(3), x, y, t, m)?.0) }
        "PowerCepstrum_slope" => { let (x, y, t, m) = a.ajuste(1); n(PowerCepstrum_fitTrendLine(a.o(0), x, y, t, m)?.0) }
        "PowerCepstrum_intercept" => { let (x, y, t, m) = a.ajuste(1); n(PowerCepstrum_fitTrendLine(a.o(0), x, y, t, m)?.1) }
        "PowerCepstrum_getTrendLineValue" => { let (x, y, t, m) = a.ajuste(2); n(PowerCepstrum_getTrendLineValue(a.o(0), a.f(1), x, y, t, m)?) }
        "PowerCepstrum_getValueInBin" => n(PowerCepstrum_getValueAtSample(a.o::<PowerCepstrum>(0), a.i(1), 1, 1)),
        "PowerCepstrum_getQuefrencyFromIndex" => n(Sampled_indexToX(a.o::<PowerCepstrum>(0), a.i(1))),
        "PowerCepstrum_getIndexFromQuefrency" => n(Sampled_xToIndex(a.o::<PowerCepstrum>(0), a.f(1))),
        "PowerCepstrum_smooth" => o(PowerCepstrum_smooth(a.o(0), a.f(1), a.i(2))?),
        "PowerCepstrum_smooth_inplace" => { let mut m: PowerCepstrum = copia(a.o(0)); PowerCepstrum_smooth_inplace(&mut m, a.f(1), a.i(2))?; o(m) }
        "PowerCepstrum_subtractTrend" => { let (x, y, t, m) = a.ajuste(1); o(PowerCepstrum_subtractTrend(a.o(0), x, y, t, m)?) }
        "PowerCepstrum_subtractTrend_inplace" => { let (x, y, t, m) = a.ajuste(1); let mut p: PowerCepstrum = copia(a.o(0)); PowerCepstrum_subtractTrend_inplace(&mut p, x, y, t, m)?; o(p) }
        "PowerCepstrum_tabulateRhamonics" => o(PowerCepstrum_tabulateRhamonics(a.o(0), a.f(1), a.f(2), a.pk(3))?),
        "PowerCepstrum_to_Spectrum" => o(PowerCepstrum_to_Spectrum(a.o(0), a.b(1))?),
        "PowerCepstrum_to_Matrix" => o(PowerCepstrum_to_Matrix(a.o(0))),
        "Cepstrum_downto_PowerCepstrum" => o(Cepstrum_downto_PowerCepstrum(a.o(0))),
        "Cepstrum_to_Spectrum" => o(Cepstrum_to_Spectrum(a.o(0))?),
        "Cepstrum_to_Sound" => o(Cepstrum_to_Sound(a.o(0))?),
        "Sound_to_Cepstrum" => o(Sound_to_Cepstrum(a.o(0))?),
        "Sound_to_Cepstrum_bw" => o(Sound_to_Cepstrum_bw(a.o(0))?),
        "Sound_to_Spectrum" => o(Sound_to_Spectrum(a.o::<Sound>(0), a.b(1))?),
        "Spectrum_to_Sound" => o(Spectrum_to_Sound(a.o(0))?),
        "Spectrum_to_Cepstrum" => o(Spectrum_to_Cepstrum(a.o(0))?),
        "Spectrum_to_PowerCepstrum" => o(Spectrum_to_PowerCepstrum(a.o(0))?),
        "Spectrum_to_Cepstrum_hillenbrand" => o(Spectrum_to_Cepstrum_hillenbrand(a.o(0))?),
        "Matrix_to_PowerCepstrogram" => o(Matrix_to_PowerCepstrogram(a.o(0))),
        "Matrix_to_PowerCepstrum" => o(Matrix_to_PowerCepstrum(a.o(0))?),
        "Matrix_to_PowerCepstrum_row" => o(Matrix_to_PowerCepstrum_row(a.o(0), a.i(1))?),
        "Matrix_to_PowerCepstrum_column" => o(Matrix_to_PowerCepstrum_column(a.o(0), a.i(1))?),
        "CPP_to_Matrix" => o(CPP_to_Matrix(a.o(0))),
        "CPP_getMean" => n(CPP_getMean(a.o(0), a.f(1), a.f(2))),
        "CPP_getStandardDeviation" => n(CPP_getStandardDeviation(a.o(0), a.f(1), a.f(2))),
        "Vector_getMaximum" | "Vector_getXOfMaximum" | "Vector_getMinimum" | "Vector_getXOfMinimum" => {
            let v: &Vector = &a.o::<CPP>(0).base;
            let (e, x) = Vector_getExtremumAndX(v, a.f(1), a.f(2), 1, kVector_peakInterpolation::value(&a.a[3]), nombre.ends_with("Maximum"));
            n(if nombre.contains("XOf") { x } else { e })
        }
        "CPP_getValueAtTime" => n(Vector_getValueAtX(&a.o::<CPP>(0).base, a.f(1), 1, kVector_valueInterpolation::value(&a.a[2]))),
        "CPP_getValueInFrame" => n(a.o::<CPP>(0).z[(1, a.i(1) as usize)]),
        "compatibilidad" => { PowerCepstrum_CPPcompatibilitySettings(kCepstrum_CPPcompatibility::value(&a.a[0])); l(&[]) }
        "LPC_getGainInFrame" => n(a.o::<LPC>(0).d_frames[a.i(1) as usize - 1].gain),
        "LPC_getNumberOfCoefficients" => n(a.o::<LPC>(0).d_frames[a.i(1) as usize - 1].nCoefficients as f64),
        "LPC_getSamplingInterval" => n(a.o::<LPC>(0).samplingPeriod),
        "LPC_listAllGains" => l(&LPC_listAllGains(a.o(0))),
        "LPC_listCoefficientsInFrame" => l(&LPC_listCoefficientsInFrame(a.o(0), a.i(1))),
        "LPC_listAllCoefficients" => l(&LPC_listAllCoefficients(a.o(0)).cells),
        "LineSpectralFrequencies_getNumberOfFrequencies" => n(a.o::<LineSpectralFrequencies>(0).d_frames[a.i(1) as usize - 1].numberOfFrequencies as f64),
        "LineSpectralFrequencies_listFrequenciesInFrame" => l(&LineSpectralFrequencies_listFrequenciesInFrame(a.o(0), a.i(1))),
        "LineSpectralFrequencies_listAllFrequencies" => l(&LineSpectralFrequencies_listAllFrequencies(a.o(0)).cells),
        // Tracto vocal
        "LPC_to_VocalTract_slice" => o(LPC_to_VocalTract_slice(a.o(0), a.f(1), a.f(2))?),
        "LPC_to_VocalTract_slice_special" => o(LPC_to_VocalTract_slice_special(a.o(0), a.f(1), a.f(2), a.b(3), a.b(4))?),
        "VocalTract_to_Spectrum" => o(VocalTract_to_Spectrum(a.o(0), a.i(1), a.f(2), a.f(3), a.b(4), a.b(5))),
        "VocalTract_getLength" => { let v: &VocalTract = a.o(0); n(v.xmax - v.xmin) }
        "VocalTract_setLength" => { let mut v: VocalTract = copia(a.o(0)); VocalTract_setLength(&mut v, a.f(1)); o(v) }
        "VocalTract_to_VocalTractTier" => o(VocalTract_to_VocalTractTier(a.o(0), a.f(1), a.f(2), a.f(3))),
        "VocalTractTier_addVocalTract" => { let mut v: VocalTractTier = copia(a.o(0)); VocalTractTier_addVocalTract(&mut v, a.f(2), a.o(1)); o(v) }
        "VocalTractTier_to_VocalTract" => o(VocalTractTier_to_VocalTract(a.o(0), a.f(1))?),
        "VocalTractTier_to_LPC" => o(VocalTractTier_to_LPC(a.o(0), a.f(1))?),
        // DataModeler
        "tabla_modelo" => {
            // x, y, s: la función `tipo` (número de Praat) con ruido
            let (tipo, m, ruido) = (kDataModelerFunction(a.i(0) as i32), a.i(1), a.f(2));
            praat_numeros::NUMrandom_initializeWithSeedUnsafelyButPredictably(9);
            let dm = DataModeler_createSimple(a.f(3), a.f(4), m, &a.v(5), ruido, tipo)?;
            let mut t = Table_createWithColumnNames(m, &["x", "y", "s"]);
            for (i, p) in dm.data.iter().enumerate() {
                let i = i as i64 + 1;
                Table_setNumericValue(&mut t, i, 1, p.x);
                Table_setNumericValue(&mut t, i, 2, if a.b(6) && i % 7 == 3 { f64::NAN } else { p.y });
                Table_setNumericValue(&mut t, i, 3, 0.1 + 0.05 * (i % 4) as f64);
            }
            o(t)
        }
        "DataModeler_createSimple_valores" => {
            praat_numeros::NUMrandom_initializeWithSeedUnsafelyButPredictably(5);
            let m = DataModeler_createSimple(a.f(0), a.f(1), a.i(2), &a.v(3), a.f(4), kDataModelerFunction::value(&a.a[5]))?;
            n(DataModeler_getDataPointYValue(&m, a.i(6)))
        }
        "Table_to_DataModeler" => o(Table_to_DataModeler(a.o(0), a.f(1), a.f(2), 1, 2, if a.b(3) { 3 } else { 0 }, a.i(5), kDataModelerFunction::value(&a.a[4]))?),
        "DataModeler_to_Covariance_parameters" => o(DataModeler_to_Covariance_parameters(a.o(0))?),
        "DataModeler_to_Table_zscores" => o(DataModeler_to_Table_zscores(a.o(0))?),
        "DataModeler_getHessian" => l(&DataModeler_getHessian(a.o(0))?.cells),
        "DataModeler_listParameterValues" => l(&DataModeler_listParameterValues(a.o(0))),
        "DataModeler_reportChiSquared" => { let (c, p, d) = DataModeler_getChiSquaredQ(a.o(0))?; l(&[c, p, d]) }
        "DataModeler_getVarianceOfParameters" => n(DataModeler_getVarianceOfParameters(a.o(0), a.i(1), a.i(2))?.0),
        "DataModeler_getCoefficientOfDetermination" => n(DataModeler_getCoefficientOfDetermination(a.o(0))?.0),
        "DataModeler_getResidualSumOfSquares" => n(DataModeler_getResidualSumOfSquares(a.o(0)).0),
        "DataModeler_getNumberOfParameters" => n(a.o::<DataModeler>(0).numberOfParameters as f64),
        "DataModeler_getNumberOfDataPoints" => n(a.o::<DataModeler>(0).numberOfDataPoints as f64),
        "DataModeler_getModelValueAtX" => n(DataModeler_getModelValueAtX(a.o(0), a.f(1))),
        "DataModeler_operaciones" => {
            let mut m: DataModeler = copia(a.o(0));
            let (i, x) = (a.i(2), a.f(3));
            match &a.a[1][..] {
                "ajusta" => DataModeler_fit(&mut m)?,
                "fija" => { DataModeler_setParameterValue(&mut m, i, x, kDataModelerParameterStatus::FIXED_); DataModeler_fit(&mut m)? }
                "fija2" => { for k in [i, x as i64] { let v = m.parameters[k as usize - 1].value; DataModeler_setParameterValue(&mut m, k, v, kDataModelerParameterStatus::FIXED_) } DataModeler_fit(&mut m)? }
                "peso" => { DataModeler_setDataWeighing(&mut m, kDataModelerWeights(i as i32)); DataModeler_fit(&mut m)? }
                "invalida" => { DataModeler_setDataPointStatus(&mut m, i, kDataModelerData::INVALID)?; DataModeler_fit(&mut m)? }
                "tolerancia" => { DataModeler_setTolerance(&mut m, x); DataModeler_fit(&mut m)? }
                "libera" => DataModeler_setParametersFree(&mut m, i, x as i64)?,
                "aCero" => DataModeler_setParameterValuesToZero(&mut m, x)?,
                "puntoX" => DataModeler_setDataPointXValue(&mut m, i, x),
                "puntoY" => DataModeler_setDataPointYValue(&mut m, i, x),
                "puntoS" => DataModeler_setDataPointYSigma(&mut m, i, x),
                "nombre" => DataModeler_setParameterName(&mut m, i, "abc")?,
                z => panic!("{z}"),
            }
            o(m)
        }
        "DataModeler_getNumberOfFixedParameters" => n(DataModeler_getNumberOfFixedParameters(a.o(0)) as f64),
        "DataModeler_getNumberOfInvalidDataPoints" => n(DataModeler_getNumberOfInvalidDataPoints(a.o(0)) as f64),
        "DataModeler_getDegreesOfFreedom" => n(DataModeler_getDegreesOfFreedom(a.o(0)) as f64),
        "DataModeler_getResidualStandardDeviation" => n(DataModeler_getResidualStandardDeviation(a.o(0)) as f64),
        "DataModeler_getDataStandardDeviation" => n(DataModeler_getDataStandardDeviation(a.o(0)) as f64),
        "DataModeler_getParameterValue" => n(DataModeler_getParameterValue(a.o(0), a.i(1))),
        "DataModeler_getParameterStandardDeviation" => n(DataModeler_getParameterStandardDeviation(a.o(0), a.i(1))),
        "DataModeler_getDataPointXValue" => n(DataModeler_getDataPointXValue(a.o(0), a.i(1))),
        "DataModeler_getDataPointYValue" => n(DataModeler_getDataPointYValue(a.o(0), a.i(1))),
        "DataModeler_getDataPointYSigma" => n(DataModeler_getDataPointYSigma(a.o(0), a.i(1))),
        // FormantModeler, Formant_extensions, FormantPath
        "Formant_to_FormantModeler" => o(Formant_to_FormantModeler(a.o(0), a.f(1), a.f(2), &vec![a.i(4) + 1; a.i(3) as usize])?),
        "Formants_extractSmoothestPart" => {
            let n = a.objetos.iter().flatten().count();
            let v: Vec<&Formant> = (0..n).map(|i| a.o::<Formant>(i)).collect();
            let lim = if a.a.len() > n + 7 { Some((a.f(n + 7), a.f(n + 8), a.f(n + 9), a.f(n + 10), a.f(n + 11))) } else { None };
            o(Formants_extractSmoothestPart(&v, a.f(n), a.f(n + 1), a.i(n + 2), a.i(n + 3) + 1, a.f(n + 5), a.f(n + 6), lim)?)
        }
        "FormantModeler_reportChiSquared" => {
            let m: &FormantModeler = a.o(0);
            let k = m.trackmodelers.at.len() as i64;
            let mut v = vec![k as f64];
            for i in 1..=k { let (c, p, d) = FormantModeler_getChiSquaredQ(m, i, i)?; let i = i as f64; v.extend([i, i, c, i, p, i, d]) }
            let (c, p, d) = FormantModeler_getChiSquaredQ(m, 1, k)?;
            v.extend([k as f64, c, p, d]);
            l(&v)
        }
        "FormantModeler_to_Covariance_parameters" => o(FormantModeler_to_Covariance_parameters(a.o(0), a.i(1))?),
        "FormantModeler_extractDataModeler" => o(FormantModeler_extractDataModeler(a.o(0), a.i(1))?),
        "FormantModeler_to_Table_zscores" => o(FormantModeler_to_Table_zscores(a.o(0))?),
        "FormantModeler_processOutliers" => o(FormantModeler_processOutliers(a.o(0), a.f(1))?),
        "FormantModeler_getVarianceOfParameters" => n(FormantModeler_getVarianceOfParameters(a.o(0), a.i(1), a.i(2), a.i(3), a.i(4))?.0),
        "FormantModeler_getCoefficientOfDetermination" => n(FormantModeler_getCoefficientOfDetermination(a.o(0), a.i(1), a.i(2))?),
        "FormantModeler_getStress" => n(FormantModeler_getStress(a.o(0), a.i(1), a.i(2), a.i(3), a.f(4))?),
        "FormantModeler_getAverageDistanceBetweenTracks" => n(FormantModeler_getAverageDistanceBetweenTracks(a.o(0), a.i(1), a.i(2), (a.a[3] == "modelled") as i32)),
        "FormantModeler_getFormantsConstraintsFactor" => n(FormantModeler_getFormantsConstraintsFactor(a.o(0), a.f(1), a.f(2), a.f(3), a.f(4), a.f(5))),
        "FormantModeler_getNumberOfTracks" => n(FormantModeler_getNumberOfTracks(a.o(0)) as f64),
        "FormantModeler_getNumberOfDataPoints" => n(FormantModeler_getNumberOfDataPoints(a.o(0)) as f64),
        "FormantModeler_getModelValueAtTime" => n(FormantModeler_getModelValueAtTime(a.o(0), a.i(1), a.f(2))),
        "FormantModeler_operaciones" => {
            let mut m: FormantModeler = copia(a.o(0));
            match &a.a[1][..] {
                "ajusta" => FormantModeler_fit(&mut m)?,
                "peso" => { FormantModeler_setDataWeighing(&mut m, a.i(2), a.i(3), kFormantModelerWeights(a.i(4) as i32))?; FormantModeler_fit(&mut m)? }
                "tolerancia" => { FormantModeler_setTolerance(&mut m, a.f(2)); FormantModeler_fit(&mut m)? }
                "fija" => { FormantModeler_setParameterValueFixed(&mut m, a.i(2), a.i(3), a.f(4))?; FormantModeler_fit(&mut m)? }
                "libera" => FormantModeler_setParametersFree(&mut m, a.i(2), a.i(3), a.i(4), a.i(5))?,
                "aCero" => { FormantModeler_setParameterValuesToZero(&mut m, a.i(2), a.i(3), a.f(4))?; FormantModeler_fit(&mut m)? }
                "valor" => FormantModeler_setDataPointValue(&mut m, a.i(2), a.i(3), a.f(4)),
                "sigma" => FormantModeler_setDataPointSigma(&mut m, a.i(2), a.i(3), a.f(4)),
                "estado" => { FormantModeler_setDataPointStatus(&mut m, a.i(2), a.i(3), kDataModelerData::INVALID)?; FormantModeler_fit(&mut m)? }
                z => panic!("{z}"),
            }
            o(m)
        }
        "Formant_listFormantSlope" => l(&Formant_listFormantSlope(a.o(0), a.i(1), a.f(2), a.f(3), kSlopeCurve::value(&a.a[4]))?),
        "Formant_Spectrogram_to_IntensityTier" => o(Formant_Spectrogram_to_IntensityTier(a.o(0), a.o(1), a.i(2))?),
        "Formant_downto_Table" => o(Formant_downto_Table(a.o(0), Columnas { frame: a.b(1), time: if a.b(2) { Some(a.i(3)) } else { None }, intensity: if a.b(4) { Some(a.i(5)) } else { None }, numberOfFormants: a.b(6), frequencyDecimals: a.i(7), bandwidths: a.b(8) })),
        "Sound_to_FormantPath_any" => {
            let aj = Ajustes { marple_tol1: a.f(9), marple_tol2: a.f(10), huber_numberOfStdDev: a.f(11), huber_maximumNumberOfIterations: a.i(12), huber_tol: a.f(13) };
            let (p, s) = Sound_to_FormantPath_any(a.o(0), kLPC_Analysis::value(&a.a[6]), a.f(1), a.f(2), a.f(3), a.f(4), a.f(5), a.f(7), a.i(8), aj, a.b(14))?;
            match s { Some(s) => o(s), None => o(p) }
        }
        "FormantPath_getOptimalCeiling" => n(FormantPath_getOptimalCeiling(a.o(0), a.f(1), a.f(2), &a.iv(3), a.f(4))?),
        "FormantPath_getStressOfCandidate" => n(FormantPath_getStressOfCandidate(a.o(0), a.f(1), a.f(2), 0, 0, &a.iv(4), a.f(5), a.i(3))?),
        "FormantPath_getStressOfCandidates" => l(&FormantPath_getStressOfCandidates(a.o(0), a.f(1), a.f(2), 0, 0, &a.iv(3), a.f(4))?),
        "FormantPath_listCeilingFrequencies" => l(&a.o::<FormantPath>(0).ceilings),
        "FormantPath_getNumberOfCandidates" => n(a.o::<FormantPath>(0).ceilings.len() as f64),
        "FormantPath_setPath" => { let mut p = copia_camino(a.o(0)); FormantPath_setPath(&mut p, a.f(1), a.f(2), a.i(3))?; o(p) }
        "FormantPath_setPath_dos" => { let mut p = copia_camino(a.o(0)); FormantPath_setPath(&mut p, 0.2, 0.4, 2)?; FormantPath_setPath(&mut p, a.f(1), a.f(2), a.i(3))?; o(p) }
        "FormantPath_setOptimalPath" => { let mut p = copia_camino(a.o(0)); FormantPath_setOptimalPath(&mut p, a.f(1), a.f(2), &a.iv(3), a.f(4))?; o(p) }
        "FormantPath_to_Matrix_stress" => o(FormantPath_to_Matrix_stress(a.o(0), a.f(1), &a.iv(2), a.f(3))?),
        "FormantPath_to_Matrix_qSums" => o(FormantPath_to_Matrix_qSums(a.o(0), a.i(1))),
        "FormantPath_to_Matrix_transition" => o(FormantPath_to_Matrix_transition(a.o(0), a.i(1), a.b(2))),
        "FormantPath_getOptimumPath" => o(FormantPath_getOptimumPath(a.o(0), Pesos { q: a.f(1), frequencyChange: a.f(2), stress: a.f(3), ceilingChange: a.f(4) }, a.f(5), a.f(6), &a.iv(7), a.f(8))?.1),
        "FormantPath_pathFinder" => { let mut p = copia_camino(a.o(0)); FormantPath_pathFinder(&mut p, Pesos { q: a.f(1), frequencyChange: a.f(2), stress: a.f(3), ceilingChange: a.f(4) }, a.f(5), a.f(6), &a.iv(7), a.f(8))?; o(p) }
        "FormantPath_extractFormant" => o(FormantPath_extractFormant(a.o(0))?),
        "FormantPath_downTo_Table_stresses" => o(FormantPath_downTo_Table_stresses(a.o(0), a.f(1), a.f(2), &a.iv(3), a.f(4), a.i(5), if a.b(6) { Some(a.i(7)) } else { None })?),
        "FormantPath_downTo_Table_optimalInterval" => o(FormantPath_downTo_Table_optimalInterval(a.o(0), a.f(1), a.f(2), &a.iv(3), a.f(4),
            Columnas { frame: a.b(5), time: if a.b(6) { Some(a.i(7)) } else { None }, intensity: if a.b(8) { Some(a.i(9)) } else { None }, numberOfFormants: a.b(10), frequencyDecimals: a.i(11), bandwidths: a.b(12) }, a.b(13), a.b(14))?),
        "FormantModeler_getNumberOfParameters" => n(FormantModeler_getNumberOfParameters(a.o(0), a.i(1)) as f64),
        "FormantModeler_getNumberOfFixedParameters" => n(FormantModeler_getNumberOfFixedParameters(a.o(0), a.i(1)) as f64),
        "FormantModeler_getNumberOfInvalidDataPoints" => n(FormantModeler_getNumberOfInvalidDataPoints(a.o(0), a.i(1)) as f64),
        "FormantModeler_getDegreesOfFreedom" => n(FormantModeler_getDegreesOfFreedom(a.o(0), a.i(1)) as f64),
        "FormantModeler_getStandardDeviation" => n(FormantModeler_getStandardDeviation(a.o(0), a.i(1)) as f64),
        "FormantModeler_getResidualSumOfSquares" => n(FormantModeler_getResidualSumOfSquares(a.o(0), a.i(1)) as f64),
        "FormantModeler_getParameterValue" => n(FormantModeler_getParameterValue(a.o(0), a.i(1), a.i(2))),
        "FormantModeler_getParameterStandardDeviation" => n(FormantModeler_getParameterStandardDeviation(a.o(0), a.i(1), a.i(2))),
        "FormantModeler_getDataPointValue" => n(FormantModeler_getDataPointValue(a.o(0), a.i(1), a.i(2))),
        "FormantModeler_getDataPointSigma" => n(FormantModeler_getDataPointSigma(a.o(0), a.i(1), a.i(2))),
        // Permutation
        "Permutation_create" => { praat_numeros::NUMrandom_initializeWithSeedUnsafelyButPredictably(5); o(Permutation_create(a.i(0), a.b(1))) }
        "Permutation_createSimplePermutation" => o(Permutation_createSimplePermutation(&a.v(0).iter().map(|x| *x as i64).collect::<Vec<_>>())?),
        "Permutation_getNumberOfElements" => n(a.o::<Permutation>(0).numberOfElements as f64),
        "Permutation_getValueAtIndex" => n(Permutation_getValueAtIndex(a.o(0), a.i(1)) as f64),
        "Permutation_getIndexAtValue" => n(Permutation_getIndexAtValue(a.o(0), a.i(1)) as f64),
        "Permutation_getNumberOfInversions" => n(Permutation_getNumberOfInversions(a.o(0)) as f64),
        "Permutation_listValues" => l(&a.o::<Permutation>(0).p.iter().map(|x| *x as f64).collect::<Vec<_>>()),
        "Permutation_getAllInversions" => l(&Permutation_getAllInversions(a.o(0)).cells),
        "Permutation_getRandomInversions" => { praat_numeros::NUMrandom_initializeWithSeedUnsafelyButPredictably(5); l(&Permutation_getRandomInversions(a.o(0), a.i(1)).cells) }
        "Permutation_tableJump_inline" => { let mut p: Permutation = copia(a.o(0)); Permutation_tableJump_inline(&mut p, a.i(1), a.i(2)); o(p) }
        "Permutation_sort" => { let mut p: Permutation = copia(a.o(0)); Permutation_sort(&mut p); o(p) }
        "Permutation_swapBlocks" => { let mut p: Permutation = copia(a.o(0)); Permutation_swapBlocks(&mut p, a.i(1), a.i(2), a.i(3))?; o(p) }
        "Permutation_swapPositions" => { let mut p: Permutation = copia(a.o(0)); Permutation_swapPositions(&mut p, a.i(1), a.i(2))?; o(p) }
        "Permutation_swapNumbers" => { let mut p: Permutation = copia(a.o(0)); Permutation_swapNumbers(&mut p, a.i(1), a.i(2))?; o(p) }
        "Permutation_next_inplace" => { let mut p: Permutation = copia(a.o(0)); Permutation_next_inplace(&mut p)?; o(p) }
        "Permutation_previous_inplace" => { let mut p: Permutation = copia(a.o(0)); Permutation_previous_inplace(&mut p)?; o(p) }
        "Permutation_swapOneFromRange" => { praat_numeros::NUMrandom_initializeWithSeedUnsafelyButPredictably(5); let mut p: Permutation = copia(a.o(0)); Permutation_swapOneFromRange(&mut p, a.i(1), a.i(2), a.i(3), a.b(4))?; o(p) }
        "Permutation_permuteRandomly_inplace" => { praat_numeros::NUMrandom_initializeWithSeedUnsafelyButPredictably(5); let mut p: Permutation = copia(a.o(0)); Permutation_permuteRandomly_inplace(&mut p, a.i(1), a.i(2))?; o(p) }
        "Permutation_permuteRandomly" => { praat_numeros::NUMrandom_initializeWithSeedUnsafelyButPredictably(5); o(Permutation_permuteRandomly(a.o(0), a.i(1), a.i(2))?) }
        "Permutation_permuteBlocksRandomly" => { praat_numeros::NUMrandom_initializeWithSeedUnsafelyButPredictably(5); o(Permutation_permuteBlocksRandomly(a.o(0), a.i(1), a.i(2), a.i(3), a.b(4), a.b(5))?) }
        "Permutation_rotate" => o(Permutation_rotate(a.o(0), a.i(1), a.i(2), a.i(3))?),
        "Permutation_reverse" => o(Permutation_reverse(a.o(0), a.i(1), a.i(2))?),
        "Permutation_interleave" => o(Permutation_interleave(a.o(0), a.i(1), a.i(2), a.i(3), a.i(4))?),
        "Permutation_invert" => o(Permutation_invert(a.o(0))),
        "Permutations_multiply" => { let v: Vec<&Permutation> = (0..a.a.len()).map(|i| a.o(i)).collect(); o(Permutations_multiply(&v)?) }
        "Permutation_permutePartByOther" => o(Permutation_permutePartByOther(a.o(0), a.i(2), a.o(1))?),
        // LPC
        "Sound_to_LPC_auto" => o(Sound_to_LPC_auto(a.o(0), a.i(1), a.f(2), a.f(3), a.f(4))?),
        "Sound_to_LPC_covar" => o(Sound_to_LPC_covar(a.o(0), a.i(1), a.f(2), a.f(3), a.f(4))?),
        "Sound_to_LPC_burg" => o(Sound_to_LPC_burg(a.o(0), a.i(1), a.f(2), a.f(3), a.f(4))?),
        "Sound_to_LPC_marple" => o(Sound_to_LPC_marple(a.o(0), a.i(1), a.f(2), a.f(3), a.f(4), a.f(5), a.f(6))?),
        "Sound_to_LPC_robust" => o(Sound_to_LPC_robust(a.o(0), a.i(1), a.f(2), a.f(3), a.f(4), a.f(5), a.i(6), a.f(7), a.b(8))?),
        "LPC_and_Sound_to_LPC_robust" => o(LPC_and_Sound_to_LPC_robust(a.o(0), a.o(1), a.f(2), a.f(3), a.f(4), a.i(5), a.f(6), a.b(7))?),
        "Sound_to_Formant_robust" => o(Sound_to_Formant_robust(a.o(0), a.f(1), a.f(2), a.f(3), a.f(4), a.f(5), 50.0, a.f(6), a.i(7), a.f(8), a.b(9))?),
        "LPC_to_Formant" => o(LPC_to_Formant(a.o(0), a.f(1))?),
        "Formant_to_LPC" => o(Formant_to_LPC(a.o(0), 1.0 / a.f(1))?),
        "LPC_downto_Matrix_lpc" => o(LPC_downto_Matrix_lpc(a.o(0))?),
        "LPC_downto_Matrix_rc" => o(LPC_downto_Matrix_rc(a.o(0))?),
        "LPC_downto_Matrix_area" => o(LPC_downto_Matrix_area(a.o(0))?),
        "LPC_to_Polynomial" => o(LPC_to_Polynomial_slice(a.o(0), a.f(1))?),
        "LPC_to_Spectrum" => o(LPC_to_Spectrum(a.o(0), a.f(1), a.f(2), a.f(3), a.f(4))?),
        "LPC_to_Spectrogram" => o(LPC_to_Spectrogram(a.o(0), a.f(1), a.f(2), a.f(3))?),
        "LPC_to_LFCC" => o(LPC_to_LFCC(a.o(0), a.i(1))?),
        "LFCC_to_LPC" => o(LFCC_to_LPC(a.o::<LFCC>(0), a.i(1))?),
        "LPC_to_Cepstrumc" => o(LPC_to_Cepstrumc(a.o(0))?),
        "Cepstrumc_to_LPC" => o(Cepstrumc_to_LPC(a.m(0))?),
        "LPC_to_LineSpectralFrequencies" => o(LPC_to_LineSpectralFrequencies(a.o(0), a.f(1))?),
        "LineSpectralFrequencies_to_LPC" => o(LineSpectralFrequencies_to_LPC(a.o(0))?),
        "LineSpectralFrequencies_downto_Matrix" => o(LineSpectralFrequencies_downto_Matrix(a.o(0))),
        "LPC_Sound_filter" => o(LPC_Sound_filter(a.o(0), a.o(1), a.b(2))?),
        "LPC_Sound_filterInverse" => o(LPC_Sound_filterInverse(a.o(0), a.o(1))?),
        "LPC_Sound_filterWithFilterAtTime" => o(LPC_Sound_filterWithFilterAtTime(a.o(0), a.o(1), a.i(2), a.f(3))?),
        "LPC_Sound_filterInverseWithFilterAtTime" => o(LPC_Sound_filterInverseWithFilterAtTime(a.o(0), a.o(1), a.i(2), a.f(3))?),
        "Sound_resample" => o(Sound_resample(a.o(0), a.f(1), a.i(2))?),
        // dwsys: series y raíces
        "Polynomial_create" => o(Polynomial_createWithCoefficients(a.f(0), a.f(1), &a.v(2))),
        "LegendreSeries_create" => o(LegendreSeries_createWithCoefficients(a.f(0), a.f(1), &a.v(2))),
        "ChebyshevSeries_create" => o(ChebyshevSeries_createWithCoefficients(a.f(0), a.f(1), &a.v(2))),
        "Polynomial_createFromRealRoots" => o(Polynomial_createFromRealRoots(a.f(0), a.f(1), &a.v(2))),
        "Polynomial_createFromProductOfSecondOrderTerms" => o(Polynomial_createFromProductOfSecondOrderTerms(a.f(0), a.f(1), &a.v(2))),
        "Polynomial_to_Roots" => o(Polynomial_to_Roots(a.o(0))?),
        "Polynomial_getDerivative" => o(Polynomial_getDerivative(a.o(0))),
        "Polynomial_getPrimitive" => o(Polynomial_getPrimitive(a.o(0), a.f(1))),
        "Polynomial_scaleX" => o(Polynomial_scaleX(a.o(0), a.f(1), a.f(2))),
        "Polynomial_scaleCoefficients_monic" => { let mut p = a.o::<Polynomial>(0).clone(); Polynomial_scaleCoefficients_monic(&mut p); o(p) }
        "Polynomials_multiply" => o(Polynomials_multiply(a.o(0), a.o(1))?),
        "Polynomials_divide_q" => o(Polynomials_divide(a.o(0), a.o(1)).0),
        "Polynomials_divide_r" => o(Polynomials_divide(a.o(0), a.o(1)).1),
        "Polynomial_getArea" => n(Polynomial_getArea(a.o(0), a.f(1), a.f(2))),
        "Polynomial_getRealRoot" => n(Polynomial_findOneSimpleRealRoot_ridders(a.o(0), a.f(1), a.f(2))?),
        "LegendreSeries_getDerivative" => o(LegendreSeries_getDerivative(a.o(0))),
        "LegendreSeries_to_Polynomial" => o(LegendreSeries_to_Polynomial(a.o(0))),
        "ChebyshevSeries_to_Polynomial" => o(ChebyshevSeries_to_Polynomial(a.o(0))),
        "FunctionSeries_evaluate" => n(serie(a).v_evaluate(a.f(1))),
        "FunctionSeries_getExtremum" => { let s = serie(a); let (mut x, mut y) = (a.f(1), a.f(2)); Function_unidirectionalAutowindow(s.serie(), &mut x, &mut y); let e = s.v_getExtrema(x, y)?; n([e.0, e.1, e.2, e.3][a.i(3) as usize]) }
        "FunctionSeries_getNumberOfCoefficients" => n(serie(a).serie().numberOfCoefficients as f64),
        "FunctionSeries_getCoefficient" => n(serie(a).serie().coefficients[a.i(1) as usize - 1]),
        "FunctionSeries_setCoefficient" => { let mut p: Polynomial = copia(a.o(0)); FunctionSeries_setCoefficient(&mut p, a.i(1), a.f(2))?; o(p) }
        "FunctionSeries_setDomain" => { let mut p: Polynomial = copia(a.o(0)); FunctionSeries_setDomain(&mut p, a.f(1), a.f(2)); o(p) }
        "Polynomial_getOneRealRoot" => n(Polynomial_findOneSimpleRealRoot_nr(a.o(0), a.f(1), a.f(2))),
        "Polynomial_getRemainder" => { let mut p: Polynomial = copia(a.o(0)); n(Polynomial_divide_firstOrderFactor(&mut p, a.f(1))) }
        "Polynomial_divide_secondOrderFactor" => { let mut p: Polynomial = copia(a.o(0)); Polynomial_divide_secondOrderFactor(&mut p, a.f(1)); let k = p.numberOfCoefficients as usize; p.coefficients.truncate(k); o(p) }
        "Polynomial_evaluateDerivatives" => { let g = a.o::<Polynomial>(0).numberOfCoefficients as usize; l(&Polynomial_evaluateDerivatives(a.o(0), a.f(1), a.i(2)).iter().enumerate().map(|(i, x)| if i == 0 || i + 1 < g { *x } else { f64::NAN }).collect::<Vec<_>>()) },
        "Polynomial_evaluate_z" => { let z = Polynomial_evaluate_z(a.o(0), praat_numeros::numcomplex::dcomplex(a.f(1), a.f(2))); l(&[z.re, z.im]) }
        "Polynomial_to_Spectrum" => o(Polynomial_to_Spectrum(a.o(0), a.f(1), a.i(2), 1.0)?),
        "Roots_to_Spectrum" => o(Roots_to_Spectrum(a.o(0), a.f(1), a.i(2), 1.0)?),
        "Roots_getRootComplex" => { let z = Roots_getRoot(a.o(0), a.i(1))?; l(&[z.re, z.im]) }
        "Roots_getNumberOfRoots" => n(Roots_getNumberOfRoots(a.o(0)) as f64),
        "Roots_setRoot" => { let mut p: Roots = copia(a.o(0)); Roots_setRoot(&mut p, a.i(1), a.f(2), a.f(3))?; o(p) }
        "Roots_Polynomial_polish" => { let mut p: Roots = copia(a.o(0)); Roots_Polynomial_polish(&mut p, a.o(1)); o(p) }
        "MSpline_create" => o(MSpline_createWithCoefficients(a.f(0), a.f(1), a.i(2), &a.v(3), &a.v(4))?),
        "ISpline_create" => o(ISpline_createWithCoefficients(a.f(0), a.f(1), a.i(2), &a.v(3), &a.v(4))?),
        "MSpline_scaleX" => { let mut p: MSpline = copia(a.o(0)); Spline_scaleX(&mut p, a.f(1), a.f(2)); o(p) }
        "ISpline_scaleX" => { let mut p: ISpline = copia(a.o(0)); Spline_scaleX(&mut p, a.f(1), a.f(2)); o(p) }
        "MSpline_getOrder" => n(MSpline_getOrder(a.o(0)) as f64),
        "ISpline_getOrder" => n(ISpline_getOrder(a.o(0)) as f64),
        "Roots_getRoot" => { let z = Roots_getRoot(a.o(0), a.i(1))?; n(if a.i(2) == 0 { z.re } else { z.im }) }
        "Function_getEnd" => n(serie(a).serie().xmax),
        _ => ops_multi::op(nombre, a).unwrap_or_else(|| ops_matrices::op(nombre, a)),
    }
}
/// Copiar un FormantPath pierde el camino, también en Praat.
fn copia_camino(me: &FormantPath) -> FormantPath { let mut p: FormantPath = copia(me); p.path = me.path.clone(); p }
fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("carpeta"));
    // Varios procesos se reparten los casos: cada uno se queda con los que marca antes que los demás y espera a que estén sus datos.
    let primero = std::env::args().nth(2).map_or(true, |x| x == "0");
    let mut modelos: std::collections::HashMap<String, FormantModeler> = Default::default();
    let casos = std::fs::read_to_string(dir.join("casos.tsv")).unwrap();
    let padres = std::fs::read_to_string(dir.join("padres.tsv")).unwrap_or_default().lines().filter_map(|l| l.split_once('\t')).map(|(a, b)| (a.to_string(), b.to_string())).collect();
    let mut con_modelos: std::collections::HashSet<&str> = Default::default();
    for linea in casos.lines() {
        let c: Vec<&str> = linea.split('\t').collect();
        if c[1] == "Formant_to_FormantModeler" || c[2..].iter().any(|x| x.starts_with('@') && con_modelos.contains(&x[1..])) { con_modelos.insert(c[0]); if !primero { continue } }
        if std::fs::OpenOptions::new().write(true).create_new(true).open(dir.join(format!("{}.mio", c[0]))).is_err() { continue }
        for x in c[2..].iter().filter(|x| x.starts_with('@')) { while !dir.join(format!("{}.ok", &x[1..])).exists() { std::thread::sleep(std::time::Duration::from_millis(2)) } }
        if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let c: Vec<String> = c.iter().map(|x| x.strip_prefix('@').map_or_else(|| x.to_string(), |k| format!("@{}", vigente(&dir, k.into(), &padres)))).collect();
            uno(&dir, &c.iter().map(|x| &x[..]).collect::<Vec<_>>(), &mut modelos)
        })) {
            let msg = e.downcast_ref::<String>().map(String::as_str)
                .or_else(|| e.downcast_ref::<&str>().copied()).unwrap_or("panic");
            std::fs::write(dir.join(format!("{}.txt", c[0])), format!("ERROR PANIC {}: {msg}", c[1])).unwrap();
        }
        std::fs::write(dir.join(format!("{}.ok", c[0])), "").unwrap();
    }
}
/// Si una orden que cambia un objeto da error, el objeto sigue como estaba: lo que venga detrás se hace con el de antes (padres.tsv).
fn vigente(dir: &Path, mut x: String, padres: &std::collections::HashMap<String, String>) -> String {
    while let Some(p) = padres.get(&x) { if std::fs::read(dir.join(format!("{x}.txt"))).map_or(false, |b| b.starts_with(b"ERROR") && !b.starts_with(b"ERROR PANIC")) { x = p.clone() } else { break } }
    x
}
fn uno(dir: &Path, c: &[&str], modelos: &mut std::collections::HashMap<String, FormantModeler>) {
    if c[2..].iter().any(|x| x.starts_with('@') && std::fs::read(dir.join(format!("{}.txt", &x[1..]))).map_or(true, |b| b.starts_with(b"ERROR"))) { std::fs::write(dir.join(format!("{}.txt", c[0])), "ERROR DEPENDENCIA").unwrap(); return }
    let objetos = c[2..].iter().map(|x| x.strip_prefix('@').map(|k| {
        let mut ob = modelos.get(k).map_or_else(|| lee(dir, k), |m| m.data_copy());
        ob.thing_mut().name = Some(k.into());
        if let Some(x) = ob.as_any_mut().downcast_mut::<DTW>() { praat_algoritmos::dwtools::DTW::DTW_Path_recode(x).unwrap() }   // el crate de objetos difiere en el último bit
        ob
    })).collect();
    let mut a = A { a: c[2..].iter().map(|x| x.to_string()).collect(), objetos };
    let salida = dir.join(format!("{}.txt", c[0]));
    let t = std::time::Instant::now();
    HUBO_HILOS.store(false, std::sync::atomic::Ordering::Relaxed);
    match op(c[1], &mut a) {
        // Ni Praat puede leer un FormantModeler de un archivo: se guardan los modelos de cada formante.
        Ok(V::O(x)) if x.as_any().is::<FormantModeler>() => {
            let m: &FormantModeler = x.as_any().downcast_ref().unwrap();
            for (i, f) in m.trackmodelers.at.iter().enumerate() { std::fs::write(dir.join(format!("{}_{}.txt", c[0], i + 1)), data::write_to_text(f, true, OutputEncoding::Utf8, false).unwrap()).unwrap() }
            std::fs::write(salida, format!("FormantModeler {}", m.trackmodelers.at.len())).unwrap();
            modelos.insert(c[0].into(), copia(m));
        }
        Ok(V::O(x)) => { std::fs::write(dir.join(format!("{}.bin", c[0])), data::write_to_binary(&*x).unwrap()).unwrap(); std::fs::write(salida, data::write_to_text(&*x, true, OutputEncoding::Utf8, false).unwrap()).unwrap() }
        Ok(V::T(x)) => std::fs::write(salida, x).unwrap(),
        Err(e) => std::fs::write(salida, format!("ERROR {}", e.0)).unwrap(),
    }
    println!("{}\t{:.3}\t{}", c[0], t.elapsed().as_secs_f64(), HUBO_HILOS.load(std::sync::atomic::Ordering::Relaxed) as i32);
}
fn lee(dir: &Path, k: &str) -> Box<dyn Data> { data::read_from_file(&dir.join(format!("{k}.txt"))).unwrap_or_else(|e| panic!("{k}: {}", e.0)) }

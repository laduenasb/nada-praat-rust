// SPDX-License-Identifier: GPL-3.0-or-later
//! Operaciones de examples/compara.rs: coeficientes cepstrales, espectrogramas de bandas, DTW, polígonos.
use super::{l, n, o, ops_matrices::s, A, V};
use praat_algoritmos::comun::*;
use praat_algoritmos::dwtools::{CCs_to_DTW::*, DTW_and_TextGrid::*, Polygon_extensions::*, Sound_and_Spectrogram_extensions::*, Spectrogram_extensions::*, CC::*, DTW::*, MFCC::*, GaussianMixture::*, HMM::*};
use praat_objetos::{clases::*, enums::*};

pub fn semilla() { praat_numeros::NUMrandom_initializeWithSeedUnsafelyButPredictably(5) }
fn cc(a: &A, i: usize) -> &CC { let x = a.objetos[i].as_ref().unwrap().as_any(); x.downcast_ref::<MFCC>().map(|x| &**x).or_else(|| x.downcast_ref::<LFCC>().map(|x| &**x)).unwrap() }
fn banda(a: &A, i: usize) -> &BandFilterSpectrogram { let x = a.objetos[i].as_ref().unwrap().as_any(); x.downcast_ref::<MelSpectrogram>().map(|x| &**x).or_else(|| x.downcast_ref::<BarkSpectrogram>().map(|x| &**x)).unwrap() }
fn pendiente(a: &A, i: usize) -> i64 { ["no restriction", "1/3 < slope < 3", "1/2 < slope < 2", "2/3 < slope < 3/2"].iter().position(|x| *x == a.a[i]).unwrap() as i64 + 1 }
fn direccion(a: &A, i: usize) -> i64 { match a.a[i].as_str() { "X" => DTW_X, "Y" => DTW_Y, _ => DTW_XANDY } }
pub fn op(nombre: &str, a: &A) -> R<V> {
    let esc = |i: usize| (kSounds_convolve_scaling::value(&a.a[i]), kSounds_convolve_signalOutsideTimeDomain::value(&a.a[i + 1]));
    macro_rules! muta { ($t:ty, |$x:ident| $e:expr) => {{ let mut $x: $t = a.o::<$t>(0).clone(); $e; o($x) }} }
    match nombre {
        "Pitch_de" => {   // xmin xmax dx x1 techo frecuencias
            let f = a.v(5);
            let mut p = Pitch::default();
            (p.xmin, p.xmax, p.dx, p.x1, p.nx) = (a.f(0), a.f(1), a.f(2), a.f(3), f.len() as i64);
            p.ceiling = a.f(4);
            p.maxnCandidates = 1;
            p.frames = f.iter().map(|f| { let mut q = Pitch_Frame::default(); q.intensity = 0.5; q.nCandidates = 1; q.candidates = vec![Pitch_Candidate { frequency: *f, strength: 0.7 }]; q }).collect();
            o(p)
        }
        "TextGrid_de" => {   // xmin xmax, fronteras de los intervalos, puntos
            let (x0, x1) = (a.f(0), a.f(1));
            let mut t = TextGrid::default();
            (t.xmin, t.xmax) = (x0, x1);
            let mut i = IntervalTier::default();
            (i.xmin, i.xmax) = (x0, x1);
            i.name = Some("vocal".into());
            let mut b = vec![x0];
            b.extend(a.v(2));
            b.push(x1);
            for (k, w) in b.windows(2).enumerate() { let mut v = TextInterval::default(); (v.xmin, v.xmax) = (w[0], w[1]); v.text = Some(format!("i{k}")); i.intervals.at.push(v) }
            if a.a.len() > 4 { return o(i) }
            let mut p = TextTier::default();
            (p.xmin, p.xmax) = (x0, x1);
            p.name = Some("puntos".into());
            for (k, x) in a.v(3).iter().enumerate() { let mut v = TextPoint::default(); v.number = *x; v.mark = Some(format!("p{k}")); p.points.at.push(v) }
            let mut l = FunctionList::default();
            l.items = vec![Box::new(i), Box::new(p)];
            t.tiers = Some(Box::new(l));
            o(t)
        }
        "copia_Spectrogram" => o(a.o::<Spectrogram>(0).clone()),
        "Sound_to_BarkSpectrogram" => o(Sound_to_BarkSpectrogram(a.o(0), a.f(1), a.f(2), a.f(3), a.f(5), a.f(4))?),
        "Sound_to_MelSpectrogram" => o(Sound_to_MelSpectrogram(a.o(0), a.f(1), a.f(2), a.f(3), a.f(5), a.f(4))?),
        "Sound_Pitch_to_Spectrogram" => o(Sound_Pitch_to_Spectrogram(a.o(0), a.o(1), a.f(2), a.f(3), a.f(4), a.f(6), a.f(5), a.f(7))?),
        "Sound_to_MFCC" => o(Sound_to_MFCC(a.o(0), a.i(1), a.f(2), a.f(3), a.f(4), a.f(6), a.f(5))?),
        "MelSpectrogram_to_MFCC" => o(MelSpectrogram_to_MFCC(a.o(0), a.i(1))),
        "MFCC_to_MelSpectrogram" => o(MFCC_to_MelSpectrogram(a.o(0), a.i(1), a.i(2), a.b(3))),
        "MFCC_to_TableOfReal" => o(MFCC_to_TableOfReal(a.o(0), a.b(1))?),
        "MFCC_to_Matrix_features" => o(MFCC_to_Matrix_features(a.o(0), a.f(1), a.b(2))?),
        "MFCC_to_Sound" => o(MFCC_to_Sound(a.o(0))?),
        "MFCCs_crossCorrelate" => { let e = esc(2); o(MFCCs_crossCorrelate(a.o(0), a.o(1), e.0, e.1)?) }
        "MFCCs_convolve" => { let e = esc(2); o(MFCCs_convolve(a.o(0), a.o(1), e.0, e.1)?) }
        "CC_to_Matrix" => o(CC_to_Matrix(cc(a, 0))),
        "CC_getNumberOfCoefficients" => n(CC_getNumberOfCoefficients(cc(a, 0), a.i(1)) as f64),
        "CC_getValue" => n(CC_getValue(cc(a, 0), a.f(1), a.i(2))?),
        "CC_getValueInFrame" => n(CC_getValueInFrame(cc(a, 0), a.i(1), a.i(2))),
        "CC_getC0ValueInFrame" => n(CC_getC0ValueInFrame(cc(a, 0), a.i(1))),
        "BandFilterSpectrogram_to_Matrix" => o(BandFilterSpectrogram_to_Matrix(banda(a, 0), a.b(1))),
        "BandFilterSpectrogram_to_Intensity" => o(BandFilterSpectrogram_to_Intensity(banda(a, 0))),
        "BandFilterSpectrogram_equalizeIntensities" => if a.objetos[0].as_ref().unwrap().as_any().is::<MelSpectrogram>() { muta!(MelSpectrogram, |x| BandFilterSpectrogram_equalizeIntensities(&mut x, a.f(1))) } else { muta!(BarkSpectrogram, |x| BandFilterSpectrogram_equalizeIntensities(&mut x, a.f(1))) },
        "BandFilterSpectrograms_crossCorrelate" => { let e = esc(2); o(BandFilterSpectrograms_crossCorrelate(banda(a, 0), banda(a, 1), e.0, e.1)?) }
        "BandFilterSpectrograms_convolve" => { let e = esc(2); o(BandFilterSpectrograms_convolve(banda(a, 0), banda(a, 1), e.0, e.1)?) }
        "Spectrogram_getLongtermSpectralFlatness" => { let mut x: Spectrogram = a.o::<Spectrogram>(0).clone(); o(Spectrogram_getLongtermSpectralFlatness(&mut x, a.f(1), a.f(2), a.f(3), a.f(4))?) }
        "CCs_to_DTW" => { let mut x = CCs_to_DTW(cc(a, 0), cc(a, 1), a.f(2), a.f(3), a.f(4), a.f(5), a.f(6))?; DTW_findPath(&mut x, a.b(7), a.b(8), pendiente(a, 9))?; o(x) }
        "Sounds_to_DTW" => o(Sounds_to_DTW(a.o(0), a.o(1), a.f(2), a.f(3), a.f(4), pendiente(a, 5))?),
        "Spectrograms_to_DTW" => o(Spectrograms_to_DTW(a.o(0), a.o(1), a.b(2), a.b(3), pendiente(a, 4), 1.0)?),
        "Pitches_to_DTW" => o(Pitches_to_DTW(a.o(0), a.o(1), a.f(2), a.f(3), a.b(4), a.b(5), pendiente(a, 6))?),
        "Matrices_to_DTW" => o(Matrices_to_DTW(a.o(0), a.o(1), a.b(3), a.b(4), pendiente(a, 5), a.f(2))?),
        "DTW_findPath" => muta!(DTW, |x| DTW_findPath(&mut x, a.b(1), a.b(2), pendiente(a, 3))?),
        "DTW_findPath_bandAndSlope" => muta!(DTW, |x| DTW_findPath_bandAndSlope(&mut x, a.f(1), pendiente(a, 2))?),
        "DTW_Polygon_findPathInside" => muta!(DTW, |x| DTW_Polygon_findPathInside(&mut x, a.o(1), pendiente(a, 2))?),
        "DTW_to_Matrix_cumulativeDistances" => { let mut x: DTW = a.o::<DTW>(0).clone(); o(DTW_to_Matrix_cumulativeDistances(&mut x, a.f(1), pendiente(a, 2))?) }
        "DTW_Polygon_to_Matrix_cumulativeDistances" => { let mut x: DTW = a.o::<DTW>(0).clone(); o(DTW_Polygon_to_Matrix_cumulativeDistances(&mut x, a.o(1), pendiente(a, 2))?) }
        "DTW_to_Polygon" => o(DTW_to_Polygon(a.o(0), a.f(1), pendiente(a, 2))?),
        "DTW_to_Matrix_distances" => o(DTW_to_Matrix_distances(a.o(0))),
        "DTW_swapAxes" => o(DTW_swapAxes(a.o(0))),
        "DTW_Matrix_replace" => muta!(DTW, |x| DTW_Matrix_replace(&mut x, a.o(1))?),
        "DTW_getYTimeFromXTime" => n(DTW_getYTimeFromXTime(a.o(0), a.f(1))),
        "DTW_getXTimeFromYTime" => n(DTW_getXTimeFromYTime(a.o(0), a.f(1))),
        "DTW_getMaximumConsecutiveSteps" => n(DTW_getMaximumConsecutiveSteps(a.o(0), direccion(a, 1)) as f64),
        "DTW_TextGrid_to_TextGrid" => o(DTW_TextGrid_to_TextGrid(a.o(0), a.o(1), 0.0)?),
        "DTW_IntervalTier_to_Table" => o(DTW_IntervalTier_to_Table(a.o(0), a.o(1), 1.0 / 44100.0)?),
        "Polygon_createSimple" => o(Polygon_createSimple(&a.v(0))?),
        "Polygon_createFromRandomPoints" => { semilla(); o(Polygon_createFromRandomPoints(a.i(0), a.f(1), a.f(2), a.f(3), a.f(4))) }
        "Polygon_getLocationOfPoint" => s(match Polygon_getLocationOfPoint(a.o(0), a.f(1), a.f(2), a.f(3)) { Polygon_INSIDE => "I", Polygon_OUTSIDE => "O", Polygon_EDGE => "E", _ => "V" }.to_string()),
        "Polygon_getAreaOfConvexHull" => n(Polygon_getAreaOfConvexHull(a.o(0))),
        "Polygon_circularPermutation" => o(Polygon_circularPermutation(a.o(0), a.i(1))?),
        "Polygon_simplify" => { let p = Polygon_simplify(a.o(0))?; l(&p.x.iter().zip(&p.y).flat_map(|(x, y)| [*x, *y]).collect::<Vec<_>>()) },
        "Polygon_convexHull" => o(Polygon_convexHull(a.o(0))),
        "Polygon_translate" => muta!(Polygon, |x| Polygon_translate(&mut x, a.f(1), a.f(2))),
        "Polygon_rotate" => muta!(Polygon, |x| Polygon_rotate(&mut x, a.f(1), a.f(2), a.f(3))),
        "Polygon_scale" => muta!(Polygon, |x| Polygon_scale(&mut x, a.f(1), a.f(2))),
        "Polygon_reverseX" => muta!(Polygon, |x| Polygon_reverseX(&mut x)),
        "Polygon_reverseY" => muta!(Polygon, |x| Polygon_reverseY(&mut x)),
        "Sound_to_Polygon" => o(Sound_to_Polygon(a.o(0), a.i(1), a.f(2), a.f(3), a.f(4), a.f(5), a.f(6))?),
        "Sounds_to_Polygon_enclosed" => o(Sounds_to_Polygon_enclosed(a.o(0), a.o(1), a.i(2), a.f(3), a.f(4), a.f(5), a.f(6))?),
        _ => mezclas(nombre, a),
    }
}

fn mezclas(nombre: &str, a: &A) -> R<V> {
    let gua = |i: usize| kGaussianMixtureStorage::value(&a.a[i]);
    let cri = |i: usize| kGaussianMixtureCriterion::value(&a.a[i]);
    fn tr(a: &A, i: usize) -> &TableOfReal { super::ops_tablas::t(a, i) }
    macro_rules! gm { (|$x:ident| $e:expr) => {{ let mut $x: GaussianMixture = a.o::<GaussianMixture>(0).clone(); $e }} }
    macro_rules! hm { (|$x:ident| $e:expr) => {{ let mut $x: HMM = a.o::<HMM>(0).clone(); $e }} }
    let os = |i: usize| a.o::<HMMObservationSequence>(i);
    let ss = |i: usize| a.o::<HMMStateSequence>(i);
    match nombre {
        "TableOfReal_to_GaussianMixture_fromRowLabels" => o(TableOfReal_to_GaussianMixture_fromRowLabels(tr(a, 0), gua(1))?),
        "TableOfReal_to_GaussianMixture" => { semilla(); o(TableOfReal_to_GaussianMixture(tr(a, 0), a.i(1), a.f(2), a.i(3), a.f(4), gua(5), cri(6))?) }
        "TableOfReal_to_GaussianMixture_CEMM" => { semilla(); o(TableOfReal_to_GaussianMixture_CEMM(tr(a, 0), a.i(1), a.i(2), gua(3), a.i(4), a.f(5))?) }
        "GaussianMixture_TableOfReal_to_GaussianMixture_CEMM" => o(GaussianMixture_TableOfReal_to_GaussianMixture_CEMM(a.o(0), tr(a, 1), a.i(2), a.i(4), a.f(3))?),
        "GaussianMixture_TableOfReal_improveLikelihood" => gm!(|x| { GaussianMixture_TableOfReal_improveLikelihood(&mut x, tr(a, 1), a.f(2), a.i(3), a.f(4), cri(5))?; o(x) }),
        "GaussianMixture_TableOfReal_getLikelihoodValue" => gm!(|x| n(GaussianMixture_TableOfReal_getLikelihoodValue(&mut x, tr(a, 1), cri(2))? / tr(a, 1).numberOfRows as f64)),
        "GaussianMixture_TableOfReal_to_ClassificationTable" => gm!(|x| o(GaussianMixture_TableOfReal_to_ClassificationTable(&mut x, tr(a, 1))?)),
        "GaussianMixture_TableOfReal_to_TableOfReal_probabilities" => gm!(|x| o(GaussianMixture_TableOfReal_to_TableOfReal_probabilities(&mut x, tr(a, 1))?)),
        "GaussianMixture_TableOfReal_to_TableOfReal_responsibilities" => gm!(|x| o(GaussianMixture_TableOfReal_to_TableOfReal_responsibilities(&mut x, tr(a, 1))?)),
        "GaussianMixture_TableOfReal_to_Correlation" => gm!(|x| o(GaussianMixture_TableOfReal_to_Correlation(&mut x, tr(a, 1))?)),
        "GaussianMixture_TableOfReal_to_Table_BHEPNormalityTests" => gm!(|x| o(GaussianMixture_TableOfReal_to_Table_BHEPNormalityTests(&mut x, tr(a, 1), a.f(2))?)),
        "GaussianMixture_getProbabilityAtPosition_string" => gm!(|x| n(GaussianMixture_getProbabilityAtPosition_string(&mut x, &a.a[1])?)),
        "GaussianMixture_splitComponent" => gm!(|x| { GaussianMixture_splitComponent(&mut x, a.i(1))?; o(x) }),
        "GaussianMixture_PCA_to_Matrix_density" => gm!(|x| o(GaussianMixture_PCA_to_Matrix_density(&mut x, a.o(1), a.i(2), a.i(3), a.f(4), a.f(5), a.i(6), a.f(7), a.f(8), a.i(9))?)),
        "GaussianMixture_extractComponent" => o(GaussianMixture_extractComponent(a.o(0), a.i(1))?),
        "GaussianMixture_extractCentroids" => o(GaussianMixture_extractCentroids(a.o(0))?),
        "GaussianMixture_extractMixingProbabilities" => o(GaussianMixture_extractMixingProbabilities(a.o(0))?),
        "GaussianMixture_to_PCA" => o(GaussianMixture_to_PCA(a.o(0))?),
        "GaussianMixture_to_Covariance_between" => o(GaussianMixture_to_Covariance_between(a.o(0))?),
        "GaussianMixture_to_Covariance_within" => o(GaussianMixture_to_Covariance_within(a.o(0))?),
        "GaussianMixture_to_Covariance_total" => o(GaussianMixture_to_Covariance_total(a.o(0))?),
        "GaussianMixture_to_TableOfReal_randomSampling" => gm!(|x| { semilla(); o(GaussianMixture_to_TableOfReal_randomSampling(&mut x, a.i(1))?) }),
        "HMM_create" => o(HMM_create(a.b(0), a.i(1), a.i(2))),
        "HMM_createSimple" => o(HMM_createSimple(a.b(0), &a.a[1], &a.a[2])?),
        "HMM_createContinuousModel" => o(HMM_createContinuousModel(a.b(0), a.i(1), a.i(2), a.i(3), a.i(4), kHMMstorage::value(&a.a[5]))),
        "HMM_createFromHMMObservationSequence" => o(HMM_createFromHMMObservationSequence(os(0), a.i(1), a.b(2))?),
        "HMM_getProbabilityAtTimeBeingInState" => n(HMM_getProbabilityAtTimeBeingInState(a.o(0), a.i(1), a.i(2))),
        "HMM_getProbabilityAtTimeBeingInStateEmittingSymbol" => n(HMM_getProbabilityAtTimeBeingInStateEmittingSymbol(a.o(0), a.i(1), a.i(2), a.i(3))),
        "HMM_getProbabilityOfStayingInState" => n(HMM_getProbabilityOfStayingInState(a.o(0), a.i(1), a.i(2))),
        "HMM_getExpectedValueOfDurationInState" => n(HMM_getExpectedValueOfDurationInState(a.o(0), a.i(1))),
        "HMM_HMM_getCrossEntropy" => hm!(|x| { semilla(); let mut y: HMM = a.o::<HMM>(1).clone(); n(HMM_HMM_getCrossEntropy(&mut x, &mut y, a.i(2), a.b(3))?) }),
        "HMM_HMM_HMMObservationSequence_getCrossEntropy" => n(HMM_HMM_HMMObservationSequence_getCrossEntropy(a.o(0), a.o(1), os(2))?),
        "HMM_to_HMMObservationSequence" => hm!(|x| { semilla(); o(HMM_to_HMMObservationSequence(&mut x, a.i(1), a.i(2))?) }),
        "HMM_HMMStateSequence_getProbability" => n(HMM_HMMStateSequence_getProbability(a.o(0), ss(1))?),
        "HMM_HMMObservationSequence_getProbability" => n(HMM_HMMObservationSequence_getProbability(a.o(0), os(1))?),
        "HMM_HMMObservationSequence_getCrossEntropy" => n(HMM_HMMObservationSequence_getCrossEntropy(a.o(0), os(1))?),
        "HMM_HMMObservationSequence_getPerplexity" => n(HMM_HMMObservationSequence_getPerplexity(a.o(0), os(1))?),
        "HMM_HMMObservationSequence_to_HMMStateSequence" => o(HMM_HMMObservationSequence_to_HMMStateSequence(a.o(0), os(1))?),
        "HMM_HMMObservationSequenceBag_learn" => hm!(|x| { let k = a.a.len() - 2; let v: Vec<_> = (1..k).map(|i| os(i)).collect(); HMM_HMMObservationSequenceBag_learn(&mut x, &v, a.f(k), a.f(k + 1))?; o(x) }),
        "HMM_setTransitionProbabilities" => hm!(|x| { HMM_setTransitionProbabilities(&mut x, a.i(1), &a.v(2))?; o(x) }),
        "HMM_setEmissionProbabilities" => hm!(|x| { HMM_setEmissionProbabilities(&mut x, a.i(1), &a.v(2))?; o(x) }),
        "HMM_setStartProbabilities" => hm!(|x| { HMM_setStartProbabilities(&mut x, &a.v(1))?; o(x) }),
        "HMM_extractTransitionProbabilities" => o(HMM_extractTransitionProbabilities(a.o(0))?),
        "HMM_extractEmissionProbabilities" => o(HMM_extractEmissionProbabilities(a.o(0))?),
        "HMMObservationSequence_to_TableOfReal_transitions" => o(HMMObservationSequence_to_TableOfReal_transitions(os(0), a.b(1))?),
        "HMM_HMMObservationSequence_to_TableOfReal_transitions" => o(HMM_HMMObservationSequence_to_TableOfReal_transitions(a.o(0), os(1), a.b(2))?),
        "HMM_HMMStateSequence_to_TableOfReal_transitions" => o(HMM_HMMStateSequence_to_TableOfReal_transitions(a.o(0), ss(1), a.b(2))?),
        "Strings_to_TableOfReal_transitions" => o(Strings_to_TableOfReal_transitions(ss(0), a.b(1))?),
        "HMMObservationSequence_to_Strings" => o(HMMObservationSequence_to_Strings(os(0))),
        "HMMStateSequence_to_Strings" => o(HMMStateSequence_to_Strings(ss(0))),
        "Strings_to_HMMObservationSequence" => o(Strings_to_HMMObservationSequence(a.o(0))),
        _ => mas_sonidos(nombre, a),
    }
}

fn mas_sonidos(nombre: &str, a: &A) -> R<V> {
    use praat_algoritmos::dwtools::{Matrix_extensions::*, Sound_and_Spectrum_dft::*, Sound_extensions::*, Spectrum_extensions::*};
    match nombre {
        "Sound_createGammaTone" => o(Sound_createGammaTone(a.f(0), a.f(1), a.f(2), a.f(3), a.f(4), a.f(5), a.f(6), a.f(7), a.b(8))?),
        "Sound_createShepardToneComplex" => o(Sound_createShepardToneComplex(a.f(0), a.f(1), a.f(2), a.f(3), a.i(4), a.f(5), a.f(6), a.f(7))?),
        "Sound_createSlepian" => o(Sound_createSlepian(a.f(1) - a.f(0), a.f(2), a.f(3))?),
        "Sound_createSlepians" => o(Sound_createSlepians(a.i(0), a.f(2) - a.f(1), a.f(3), a.f(4))?),
        "Sound_filterByGammaToneFilter4" => o(Sound_filterByGammaToneFilter4(a.o(0), a.f(1), a.f(2))?),
        "Sound_fade" => { let mut x: Sound = a.o::<Sound>(0).clone(); Sound_fade(&mut x, a.i(1), a.f(2), a.f(3), a.b(4), a.b(5))?; o(x) }
        "Sound_to_Spectrum_resampled" => o(Sound_to_Spectrum_resampled(a.o(0), a.i(1))?),
        "Spectrum_to_Sound_resampled" => o(Spectrum_to_Sound_resampled(a.o(0), a.i(1))?),
        "Spectrum_unwrap" => o(Spectrum_unwrap(a.o(0))?.0),
        "Spectra_multiply" => o(Spectra_multiply(a.o(0), a.o(1))?),
        "Spectrum_conjugate" => { let mut x: Spectrum = a.o::<Spectrum>(0).clone(); Spectrum_conjugate(&mut x); o(x) }
        "Spectrum_resample" => o(Spectrum_resample(a.o(0), a.i(1))?),
        "Spectrum_shiftFrequencies" => o(Spectrum_shiftFrequencies(a.o(0), a.f(1), a.f(2), a.i(3))?),
        "Spectrum_compressFrequencyDomain" => o(Spectrum_compressFrequencyDomain(a.o(0), a.f(1), a.i(2), if a.a[3] == "linear" { 1 } else { 2 }, 1)?),
        "Matrix_scale" => { let mut x: Matrix = a.o::<Matrix>(0).clone(); Matrix_scale(&mut x, match a.a[1].as_str() { "extremum in matrix" => 1, "extremum in each row" => 2, _ => 3 })?; o(x) }
        "Matrix_transpose" => o(Matrix_transpose(a.o(0))),
        "Matrix_solveEquation" => o(Matrix_solveEquation(a.o(0), a.f(1))?),
        "Matrix_Matrix_solveEquation" => o(Matrix_Matrix_solveEquation(a.o(0), a.o(1), a.f(2))?),
        "Matrix_getMean" => n(Matrix_getMean(a.o(0), a.f(1), a.f(2), a.f(3), a.f(4))?),
        "Matrix_getStandardDeviation" => n(Matrix_getStandardDeviation(a.o(0), a.f(1), a.f(2), a.f(3), a.f(4))?),
        "Matrix_Eigen_complex" => { let (v, w) = Matrix_Eigen_complex(a.o(0))?; if a.i(1) == 1 { o(v) } else { o(w) } }
        "Matrix_readFromIDXFormatFile" => { let b = std::fs::read(&a.a[0]).unwrap(); assert!(IDXFormattedMatrixFileRecognizer(&b)); o(Matrix_readFromIDXFormatFile(&b, &a.a[0])?) }
        "Sound_a_Spectrum" => o(praat_algoritmos::fon::Sound_to_Spectrum(a.o::<Sound>(0), a.b(1))?),
        _ => klatt(nombre, a),
    }
}

/// El último argumento de una operación con tipo de formante es ese tipo.
fn klatt(nombre: &str, a: &A) -> R<V> {
    use praat_algoritmos::dwtools::{KlattGrid::*, KlattTable::*};
    use praat_objetos::enums::{kKlattGridFilterModel, kKlattGridFormantType};
    macro_rules! kg { (|$x:ident| $e:expr) => { { let mut y: KlattGrid = a.o::<KlattGrid>(0).clone(); { let $x = &mut y; $e; } o(y) } } }
    let t = || kKlattGridFormantType::value(a.a.last().unwrap());
    let modelo = |s: &str| kKlattGridFilterModel::value(s);
    let flujo = |s: &str| match s { "Powers in tiers" => 1, "t^2-t^3" => 2, _ => 3 };
    match nombre {
        "KlattGrid_getPitchAtTime" => n(KlattGrid_getPitchAtTime(a.o(0), a.f(1))),
        "KlattGrid_addPitchPoint" => kg!(|x| KlattGrid_addPitchPoint(x, a.f(1), a.f(2))),
        "KlattGrid_removePitchPoints" => kg!(|x| KlattGrid_removePitchPoints(x, a.f(1), a.f(2))),
        "KlattGrid_extractPitchTier" => o(KlattGrid_extractPitchTier(a.o(0))),
        "KlattGrid_replacePitchTier" => kg!(|x| KlattGrid_replacePitchTier(x, a.o(1))?),
        "KlattGrid_getVoicingAmplitudeAtTime" => n(KlattGrid_getVoicingAmplitudeAtTime(a.o(0), a.f(1))),
        "KlattGrid_addVoicingAmplitudePoint" => kg!(|x| KlattGrid_addVoicingAmplitudePoint(x, a.f(1), a.f(2))),
        "KlattGrid_removeVoicingAmplitudePoints" => kg!(|x| KlattGrid_removeVoicingAmplitudePoints(x, a.f(1), a.f(2))),
        "KlattGrid_extractVoicingAmplitudeTier" => o(KlattGrid_extractVoicingAmplitudeTier(a.o(0))),
        "KlattGrid_replaceVoicingAmplitudeTier" => kg!(|x| KlattGrid_replaceVoicingAmplitudeTier(x, a.o(1))?),
        "KlattGrid_getFlutterAtTime" => n(KlattGrid_getFlutterAtTime(a.o(0), a.f(1))),
        "KlattGrid_addFlutterPoint" => kg!(|x| KlattGrid_addFlutterPoint(x, a.f(1), a.f(2))),
        "KlattGrid_removeFlutterPoints" => kg!(|x| KlattGrid_removeFlutterPoints(x, a.f(1), a.f(2))),
        "KlattGrid_extractFlutterTier" => o(KlattGrid_extractFlutterTier(a.o(0))),
        "KlattGrid_replaceFlutterTier" => kg!(|x| KlattGrid_replaceFlutterTier(x, a.o(1))?),
        "KlattGrid_getPower1AtTime" => n(KlattGrid_getPower1AtTime(a.o(0), a.f(1))),
        "KlattGrid_addPower1Point" => kg!(|x| KlattGrid_addPower1Point(x, a.f(1), a.f(2))),
        "KlattGrid_removePower1Points" => kg!(|x| KlattGrid_removePower1Points(x, a.f(1), a.f(2))),
        "KlattGrid_extractPower1Tier" => o(KlattGrid_extractPower1Tier(a.o(0))),
        "KlattGrid_replacePower1Tier" => kg!(|x| KlattGrid_replacePower1Tier(x, a.o(1))?),
        "KlattGrid_getPower2AtTime" => n(KlattGrid_getPower2AtTime(a.o(0), a.f(1))),
        "KlattGrid_addPower2Point" => kg!(|x| KlattGrid_addPower2Point(x, a.f(1), a.f(2))),
        "KlattGrid_removePower2Points" => kg!(|x| KlattGrid_removePower2Points(x, a.f(1), a.f(2))),
        "KlattGrid_extractPower2Tier" => o(KlattGrid_extractPower2Tier(a.o(0))),
        "KlattGrid_replacePower2Tier" => kg!(|x| KlattGrid_replacePower2Tier(x, a.o(1))?),
        "KlattGrid_getOpenPhaseAtTime" => n(KlattGrid_getOpenPhaseAtTime(a.o(0), a.f(1))),
        "KlattGrid_addOpenPhasePoint" => kg!(|x| KlattGrid_addOpenPhasePoint(x, a.f(1), a.f(2))),
        "KlattGrid_removeOpenPhasePoints" => kg!(|x| KlattGrid_removeOpenPhasePoints(x, a.f(1), a.f(2))),
        "KlattGrid_extractOpenPhaseTier" => o(KlattGrid_extractOpenPhaseTier(a.o(0))),
        "KlattGrid_replaceOpenPhaseTier" => kg!(|x| KlattGrid_replaceOpenPhaseTier(x, a.o(1))?),
        "KlattGrid_getCollisionPhaseAtTime" => n(KlattGrid_getCollisionPhaseAtTime(a.o(0), a.f(1))),
        "KlattGrid_addCollisionPhasePoint" => kg!(|x| KlattGrid_addCollisionPhasePoint(x, a.f(1), a.f(2))),
        "KlattGrid_removeCollisionPhasePoints" => kg!(|x| KlattGrid_removeCollisionPhasePoints(x, a.f(1), a.f(2))),
        "KlattGrid_extractCollisionPhaseTier" => o(KlattGrid_extractCollisionPhaseTier(a.o(0))),
        "KlattGrid_replaceCollisionPhaseTier" => kg!(|x| KlattGrid_replaceCollisionPhaseTier(x, a.o(1))?),
        "KlattGrid_getDoublePulsingAtTime" => n(KlattGrid_getDoublePulsingAtTime(a.o(0), a.f(1))),
        "KlattGrid_addDoublePulsingPoint" => kg!(|x| KlattGrid_addDoublePulsingPoint(x, a.f(1), a.f(2))),
        "KlattGrid_removeDoublePulsingPoints" => kg!(|x| KlattGrid_removeDoublePulsingPoints(x, a.f(1), a.f(2))),
        "KlattGrid_extractDoublePulsingTier" => o(KlattGrid_extractDoublePulsingTier(a.o(0))),
        "KlattGrid_replaceDoublePulsingTier" => kg!(|x| KlattGrid_replaceDoublePulsingTier(x, a.o(1))?),
        "KlattGrid_getSpectralTiltAtTime" => n(KlattGrid_getSpectralTiltAtTime(a.o(0), a.f(1))),
        "KlattGrid_addSpectralTiltPoint" => kg!(|x| KlattGrid_addSpectralTiltPoint(x, a.f(1), a.f(2))),
        "KlattGrid_removeSpectralTiltPoints" => kg!(|x| KlattGrid_removeSpectralTiltPoints(x, a.f(1), a.f(2))),
        "KlattGrid_extractSpectralTiltTier" => o(KlattGrid_extractSpectralTiltTier(a.o(0))),
        "KlattGrid_replaceSpectralTiltTier" => kg!(|x| KlattGrid_replaceSpectralTiltTier(x, a.o(1))?),
        "KlattGrid_getAspirationAmplitudeAtTime" => n(KlattGrid_getAspirationAmplitudeAtTime(a.o(0), a.f(1))),
        "KlattGrid_addAspirationAmplitudePoint" => kg!(|x| KlattGrid_addAspirationAmplitudePoint(x, a.f(1), a.f(2))),
        "KlattGrid_removeAspirationAmplitudePoints" => kg!(|x| KlattGrid_removeAspirationAmplitudePoints(x, a.f(1), a.f(2))),
        "KlattGrid_extractAspirationAmplitudeTier" => o(KlattGrid_extractAspirationAmplitudeTier(a.o(0))),
        "KlattGrid_replaceAspirationAmplitudeTier" => kg!(|x| KlattGrid_replaceAspirationAmplitudeTier(x, a.o(1))?),
        "KlattGrid_getBreathinessAmplitudeAtTime" => n(KlattGrid_getBreathinessAmplitudeAtTime(a.o(0), a.f(1))),
        "KlattGrid_addBreathinessAmplitudePoint" => kg!(|x| KlattGrid_addBreathinessAmplitudePoint(x, a.f(1), a.f(2))),
        "KlattGrid_removeBreathinessAmplitudePoints" => kg!(|x| KlattGrid_removeBreathinessAmplitudePoints(x, a.f(1), a.f(2))),
        "KlattGrid_extractBreathinessAmplitudeTier" => o(KlattGrid_extractBreathinessAmplitudeTier(a.o(0))),
        "KlattGrid_replaceBreathinessAmplitudeTier" => kg!(|x| KlattGrid_replaceBreathinessAmplitudeTier(x, a.o(1))?),
        "KlattGrid_getFricationAmplitudeAtTime" => n(KlattGrid_getFricationAmplitudeAtTime(a.o(0), a.f(1))),
        "KlattGrid_addFricationAmplitudePoint" => kg!(|x| KlattGrid_addFricationAmplitudePoint(x, a.f(1), a.f(2))),
        "KlattGrid_removeFricationAmplitudePoints" => kg!(|x| KlattGrid_removeFricationAmplitudePoints(x, a.f(1), a.f(2))),
        "KlattGrid_extractFricationAmplitudeTier" => o(KlattGrid_extractFricationAmplitudeTier(a.o(0))),
        "KlattGrid_replaceFricationAmplitudeTier" => kg!(|x| KlattGrid_replaceFricationAmplitudeTier(x, a.o(1))?),
        "KlattGrid_getFricationBypassAtTime" => n(KlattGrid_getFricationBypassAtTime(a.o(0), a.f(1))),
        "KlattGrid_addFricationBypassPoint" => kg!(|x| KlattGrid_addFricationBypassPoint(x, a.f(1), a.f(2))),
        "KlattGrid_removeFricationBypassPoints" => kg!(|x| KlattGrid_removeFricationBypassPoints(x, a.f(1), a.f(2))),
        "KlattGrid_extractFricationBypassTier" => o(KlattGrid_extractFricationBypassTier(a.o(0))),
        "KlattGrid_replaceFricationBypassTier" => kg!(|x| KlattGrid_replaceFricationBypassTier(x, a.o(1))?),
        // Semilla, duración, puntos por capa: todas las capas con valores al azar dentro de lo razonable.
        "KlattGrid_sintetico" => {
            let mut semilla = 977 * a.i(0) as u64 + 5;
            let mut azar = |de: f64, a: f64| { semilla = semilla.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); de + (a - de) * ((semilla >> 33) as f64 / (1u64 << 31) as f64) };
            let (t0, d, np) = (0.1 * a.f(0) - 0.1, a.f(1), a.i(2));
            let mut x = KlattGrid_create(t0, t0 + d, 5, 2, 2, 2, 2, 6, 3);
            for (f, de, hasta) in [(KlattGrid_addPitchPoint as fn(&mut KlattGrid, f64, f64), 80.0, 260.0), (KlattGrid_addVoicingAmplitudePoint, 60.0, 90.0), (KlattGrid_addFlutterPoint, 0.0, 0.6), (KlattGrid_addPower1Point, 1.5, 2.9), (KlattGrid_addPower2Point, 3.0, 5.0),
                (KlattGrid_addOpenPhasePoint, 0.4, 0.9), (KlattGrid_addCollisionPhasePoint, 0.0, 0.1), (KlattGrid_addDoublePulsingPoint, -0.0, 0.5), (KlattGrid_addSpectralTiltPoint, 0.0, 20.0), (KlattGrid_addAspirationAmplitudePoint, 20.0, 60.0),
                (KlattGrid_addBreathinessAmplitudePoint, 20.0, 60.0), (KlattGrid_addFricationAmplitudePoint, 20.0, 60.0), (KlattGrid_addFricationBypassPoint, -20.0, 10.0)] { for _ in 0..np { let t = t0 + azar(0.0, d); f(&mut x, t, azar(de, hasta)) } }
            for (tipo, cuantos, base, ancho) in [(kKlattGridFormantType::ORAL, 5, 500.0, 60.0), (kKlattGridFormantType::NASAL, 2, 300.0, 90.0), (kKlattGridFormantType::NASAL_ANTI, 2, 400.0, 100.0), (kKlattGridFormantType::TRACHEAL, 2, 600.0, 200.0),
                (kKlattGridFormantType::TRACHEAL_ANTI, 2, 700.0, 180.0), (kKlattGridFormantType::FRICATION, 6, 900.0, 150.0), (kKlattGridFormantType::DELTA, 3, -40.0, -9.0)] {
                for i in 1..=cuantos { if i == 2 && np < 3 { continue } for _ in 0..np {
                    let t = t0 + azar(0.0, d);
                    KlattGrid_addFormantPoint(&mut x, tipo, i, t, base * i as f64 * azar(0.8, 1.3))?;
                    KlattGrid_addBandwidthPoint(&mut x, tipo, i, t0 + azar(0.0, d), ancho * azar(0.7, 1.5))?;
                    if KlattGrid_getAddressOfAmplitudes(&x, tipo).is_some() { KlattGrid_addAmplitudePoint(&mut x, tipo, i, t, azar(-20.0, 20.0))? }
                } }
            }
            o(x)
        }
        "KlattGrid_create" => o(KlattGrid_create(a.f(0), a.f(1), a.i(2), a.i(3), a.i(4), a.i(6), a.i(7), a.i(5), a.i(8))),
        "KlattGrid_createFromVowel" => o(KlattGrid_createFromVowel(a.f(0), a.f(1), a.f(2), a.f(3), a.f(4), a.f(5), a.f(6), a.f(7), a.f(8), a.f(9), a.f(10))?),
        "KlattGrid_createExample" => o(KlattGrid_createExample()?),
        "KlattGrid_getFormantAtTime" => n(KlattGrid_getFormantAtTime(a.o(0), t(), a.i(1), a.f(2))),
        "KlattGrid_getBandwidthAtTime" => n(KlattGrid_getBandwidthAtTime(a.o(0), t(), a.i(1), a.f(2))),
        "KlattGrid_getAmplitudeAtTime" => n(KlattGrid_getAmplitudeAtTime(a.o(0), t(), a.i(1), a.f(2))),
        "KlattGrid_getDeltaFormantAtTime" => n(KlattGrid_getDeltaFormantAtTime(a.o(0), a.i(1), a.f(2))),
        "KlattGrid_getDeltaBandwidthAtTime" => n(KlattGrid_getDeltaBandwidthAtTime(a.o(0), a.i(1), a.f(2))),
        "KlattGrid_addFormantPoint" => kg!(|x| KlattGrid_addFormantPoint(x, t(), a.i(1), a.f(2), a.f(3))?),
        "KlattGrid_addBandwidthPoint" => kg!(|x| KlattGrid_addBandwidthPoint(x, t(), a.i(1), a.f(2), a.f(3))?),
        "KlattGrid_addAmplitudePoint" => kg!(|x| KlattGrid_addAmplitudePoint(x, t(), a.i(1), a.f(2), a.f(3))?),
        "KlattGrid_addDeltaFormantPoint" => kg!(|x| KlattGrid_addDeltaFormantPoint(x, a.i(1), a.f(2), a.f(3))?),
        "KlattGrid_addDeltaBandwidthPoint" => kg!(|x| KlattGrid_addDeltaBandwidthPoint(x, a.i(1), a.f(2), a.f(3))?),
        "KlattGrid_removeFormantPoints" => kg!(|x| KlattGrid_removeFormantPoints(x, t(), a.i(1), a.f(2), a.f(3))),
        "KlattGrid_removeBandwidthPoints" => kg!(|x| KlattGrid_removeBandwidthPoints(x, t(), a.i(1), a.f(2), a.f(3))),
        "KlattGrid_removeAmplitudePoints" => kg!(|x| KlattGrid_removeAmplitudePoints(x, t(), a.i(1), a.f(2), a.f(3))),
        "KlattGrid_removeDeltaFormantPoints" => kg!(|x| KlattGrid_removeDeltaFormantPoints(x, a.i(1), a.f(2), a.f(3))),
        "KlattGrid_removeDeltaBandwidthPoints" => kg!(|x| KlattGrid_removeDeltaBandwidthPoints(x, a.i(1), a.f(2), a.f(3))),
        "KlattGrid_addFormant" => kg!(|x| KlattGrid_addFormant(x, t(), a.i(1))?),
        "KlattGrid_removeFormant" => kg!(|x| KlattGrid_removeFormant(x, t(), a.i(1))),
        "KlattGrid_addFormantFrequencyAndBandwidthTiers" => kg!(|x| KlattGrid_addFormantFrequencyAndBandwidthTiers(x, t(), a.i(1))?),
        "KlattGrid_removeFormantFrequencyAndBandwidthTiers" => kg!(|x| KlattGrid_removeFormantFrequencyAndBandwidthTiers(x, t(), a.i(1))),
        "KlattGrid_addFormantAmplitudeTier" => kg!(|x| KlattGrid_addFormantAmplitudeTier(x, t(), a.i(1))?),
        "KlattGrid_removeFormantAmplitudeTier" => kg!(|x| KlattGrid_removeFormantAmplitudeTier(x, t(), a.i(1))?),
        "KlattGrid_extractFormantGrid" => o(KlattGrid_extractFormantGrid(a.o(0), t())?),
        "KlattGrid_extractAmplitudeTier" => o(KlattGrid_extractAmplitudeTier(a.o(0), t(), a.i(1))?),
        "KlattGrid_extractDeltaFormantGrid" => o(KlattGrid_extractDeltaFormantGrid(a.o(0))),
        "KlattGrid_replaceFormantGrid" => kg!(|x| KlattGrid_replaceFormantGrid(x, t(), a.o(1))?),
        "KlattGrid_replaceDeltaFormantGrid" => kg!(|x| KlattGrid_replaceDeltaFormantGrid(x, a.o(1))?),
        "KlattGrid_replaceAmplitudeTier" => kg!(|x| KlattGrid_replaceAmplitudeTier(x, t(), a.i(2), a.o(1))?),
        "KlattGrid_extractPointProcess_glottalClosures" => o(KlattGrid_extractPointProcess_glottalClosures(&mut a.o::<KlattGrid>(0).clone())?),
        "KlattGrid_to_oralFormantGrid_openPhases" => o(KlattGrid_to_oralFormantGrid_openPhases(&mut a.o::<KlattGrid>(0).clone(), a.f(1))?),
        "KlattGrid_to_Sound" => { semilla(); let mut x: KlattGrid = a.o::<KlattGrid>(0).clone(); KlattGrid_setDefaultPlayOptions(&mut x); o(KlattGrid_to_Sound(&mut x)?) }
        "KlattGrid_to_Sound_phonation" => {
            semilla();
            let mut x: KlattGrid = a.o::<KlattGrid>(0).clone();
            KlattGrid_PhonationGridPlayOptions(&mut x, a.b(2), a.b(3), a.b(4), a.b(5), a.b(6), flujo(&a.a[7]), a.b(8), a.b(9), a.b(10));
            x.options.get_or_insert_with(Default::default).samplingFrequency = a.f(1);
            o(KlattGrid_to_Sound_phonation(&mut x)?)
        }
        "KlattGrid_to_Sound_special" => {
            semilla();
            let mut x: KlattGrid = a.o::<KlattGrid>(0).clone();
            KlattGrid_setDefaultPlayOptions(&mut x);
            { let p = x.options.as_mut().unwrap(); (p.xmin, p.xmax, p.samplingFrequency, p.scalePeak) = (a.f(1), a.f(2), a.f(3), a.b(4) as i32); }
            KlattGrid_PhonationGridPlayOptions(&mut x, a.b(5), a.b(6), a.b(7), a.b(8), a.b(9), flujo(&a.a[10]), a.b(11), a.b(12), a.b(13));
            KlattGrid_formantSelection_vocalTract(&mut x, modelo(&a.a[14]), std::array::from_fn(|i| a.i(15 + i)));
            KlattGrid_formantSelection_coupling(&mut x, std::array::from_fn(|i| a.i(21 + i)));
            KlattGrid_formantSelection_frication(&mut x, a.i(29), a.i(30), a.b(31));
            o(KlattGrid_to_Sound(&mut x)?)
        }
        "Sound_KlattGrid_filterByVocalTract" => o(Sound_KlattGrid_filterByVocalTract(a.o(0), &mut a.o::<KlattGrid>(1).clone(), modelo(&a.a[2]))?),
        "KlattTable_createExample" => o(KlattTable_createExample()),
        "KlattTable_to_KlattGrid" => o(KlattTable_to_KlattGrid(a.o(0), a.f(1))?),
        "KlattTable_to_Table" => o(KlattTable_to_Table(a.o(0))),
        "Table_to_KlattTable" => o(Table_to_KlattTable(a.o(0))?),
        "KlattTable_readFromRawTextFile" => {
            let filas: Vec<Vec<f64>> = std::fs::read_to_string(&a.a[0]).unwrap().lines().map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect()).collect();
            let mut m = praat_algoritmos::fon::Matrix_createSimple(filas.len() as i64, filas[0].len() as i64);
            m.z.cells = filas.concat();
            o(KlattTable_readFromRawTextFile(&m)?)
        }
        "KlattTable_to_Sound" => {
            KlattTable_reiniciar();
            let salida = ["sound", "voicing", "aspiration", "frication", "cascade-glottal-output", "parallel-glottal-output", "bypass-output", "all-excitations"].iter().position(|x| *x == a.a[7]).unwrap() as i32 + 1;
            o(KlattTable_to_Sound(a.o(0), a.f(1), if a.a[2] == "cascade" { 1 } else { 2 }, a.i(3), a.f(4), if a.a[6] == "impulsive" { 1 } else { 2 }, a.f(5), salida)?)
        }
        _ => crate::ops_redes::op(nombre, a),
    }
}

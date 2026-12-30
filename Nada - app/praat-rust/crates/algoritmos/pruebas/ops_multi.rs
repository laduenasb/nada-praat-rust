// SPDX-License-Identifier: GPL-3.0-or-later
//! Operaciones de examples/compara.rs: AnalyticSound, MultiSampledSpectrogram y sus clases, sensors/.
use super::{n, o, A, V};
use praat_algoritmos::comun::*;
use praat_algoritmos::dwtools::{AnalyticSound::*, MultiSampledSpectrogram::*, Vector_extensions::*};
use praat_algoritmos::sensors::{EMA::*, EMArawData::*, Electroglottogram::*};
use praat_algoritmos::fon::kSound_windowShape;
use praat_objetos::{clases::*, enums::kVectorSearchDirection};

fn puntos(a: &A, i: usize, me: &Sound) -> PointProcess { let mut p = PointProcess::default(); (p.xmin, p.xmax) = (me.xmin, me.xmax); p.t = a.v(i); p.nt = p.t.len() as i64; p }
/// Las órdenes de MultiSampledSpectrogram sirven a las dos clases.
macro_rules! con { ($a:ident, $x:ident => $e:expr) => { if $a.objetos[0].as_ref().unwrap().as_any().is::<GaborSpectrogram>() { let $x = $a.o::<GaborSpectrogram>(0); $e } else { let $x = $a.o::<ConstantQLog2FSpectrogram>(0); $e } } }
pub fn op(nombre: &str, a: &A) -> Option<R<V>> {
    let forma = |i: usize| kSound_windowShape::value(&a.a[i]);
    Some((|| match nombre {
        "Sound_to_AnalyticSound" => o(Sound_to_AnalyticSound(a.o(0))?),
        "AnalyticSound_to_Sound" => o(AnalyticSound_to_Sound(a.o(0))?),
        "AnalyticSound_to_Intensity" => o(AnalyticSound_to_Intensity(a.o(0))?),
        "Sound_to_ConstantQLog2FSpectrogram" => o(Sound_to_ConstantQLog2FSpectrogram(a.o(0), a.f(1), a.f(2), a.i(3), a.f(4), a.f(5), forma(6))?),
        "Sound_to_GaborSpectrogram" => o(Sound_to_GaborSpectrogram(a.o(0), a.f(1), a.f(2), a.f(3), a.f(4), forma(5))?),
        "ConstantQLog2FSpectrogram_translateSpectrum" => o(ConstantQLog2FSpectrogram_translateSpectrum(a.o(0), a.f(1), a.f(2), a.f(3), a.f(4))?),
        "MultiSampledSpectrogram_formula" => con!(a, x => { let mut x = x.clone(); MultiSampledSpectrogram_formula(&mut x, &a.a[1], &mut interprete_local())?; o(x) }),
        "MultiSampledSpectrogram_formula_part" => con!(a, x => { let mut x = x.clone(); MultiSampledSpectrogram_formula_part(&mut x, a.f(1), a.f(2), a.f(3), a.f(4), &a.a[5], &mut interprete_local())?; o(x) }),
        "MultiSampledSpectrogram_to_Spectrum" => con!(a, x => o(MultiSampledSpectrogram_to_Spectrum(x)?)),
        "MultiSampledSpectrogram_to_Sound" => con!(a, x => o(MultiSampledSpectrogram_to_Sound(x)?)),
        "MultiSampledSpectrogram_to_Sound_frequencyBin" => con!(a, x => o(MultiSampledSpectrogram_to_Sound_frequencyBin(x, a.i(1))?)),
        "Vector_getNearestLevelCrossing" => n(Vector_getNearestLevelCrossing(a.o::<Sound>(0), 1, a.f(1), a.f(2), kVectorSearchDirection::value(&a.a[3]))?),
        "Sound_extractElectroglottogram" => o(Sound_extractElectroglottogram(a.o(0), a.i(1), a.b(2))?),
        "Electroglottogram_highPassFilter" => o(Electroglottogram_highPassFilter(a.o(0), a.f(1), a.f(2))?),
        "Electroglottogram_firstCentralDifference" => o(Electroglottogram_firstCentralDifference(a.o(0), a.f(1))?),
        "Electroglottogram_derivative" => o(Sound_derivative(a.o::<Electroglottogram>(0), a.f(1), a.f(2), a.f(3))?),
        "Electroglottogram_to_Sound" => o(Electroglottogram_to_Sound(a.o(0))?),
        // umbral, fracción (o «-»), tiempos de los picos y de los valles
        "Electroglottogram_and_AmplitudeTiers_getLevels" | "Electroglottogram_AmplitudeTiers_to_TextGrid_closedGlottis" => {
            let me: &Electroglottogram = a.o(0);
            let picos = PointProcess_Sound_to_AmplitudeTier_point(&puntos(a, 3, me), me)?;
            let valles = PointProcess_Sound_to_AmplitudeTier_point(&puntos(a, 4, me), me)?;
            if a.a[2] == "-" { o(Electroglottogram_and_AmplitudeTiers_getLevels(me, &picos, &valles, a.f(1))?) }
            else { o(Electroglottogram_AmplitudeTiers_to_TextGrid_closedGlottis(me, &picos, &valles, a.f(1), a.f(2))?) }
        }
        "EMA_readFromCarstensEMA50xPosFile" => o(EMA_readFromCarstensEMA50xPosFile(&std::fs::read(&a.a[0]).unwrap())?),
        "EMArawData_readFromCarstensEMA50xAmpFile" => o(EMArawData_readFromCarstensEMA50xAmpFile(&std::fs::read(&a.a[0]).unwrap())?),
        _ => Err(praat_melder::MelderError("\u{1}".into())),
    })()).filter(|r| !matches!(r, Err(e) if e.0 == "\u{1}"))
}

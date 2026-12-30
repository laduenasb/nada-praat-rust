// SPDX-License-Identifier: GPL-3.0-or-later
// Operaciones de FFNet para compara.rs (sigue a ops_sonidos.rs).
use super::{n, o, ops_sonidos::semilla, A, V};
use praat_algoritmos::comun::*;
use praat_algoritmos::dwtools::{ActivationList::*, Categories::Categories_create, PatternList::*};
use praat_algoritmos::ffnet::{FFNet::*, FFNet_ActivationList_Categories::*, FFNet_Matrix::*, FFNet_PatternList_ActivationList::*, FFNet_PatternList_Categories::*};
use praat_objetos::clases::*;

pub fn op(nombre: &str, a: &A) -> R<V> {
    let coste = |a: &A, i: usize| if a.a[i] == "minimum-squared-error" { 1 } else { 2 };
    let modo = |a: &A, i: usize| if a.a[i] == "stochastic" { 2 } else { 1 };
    macro_rules! red { (|$x:ident| $e:expr) => { { let mut y: FFNet = a.o::<FFNet>(0).clone(); { let $x = &mut y; $e; } o(y) } } }
    match nombre {
        "FFNet_create" => { semilla(); let x = FFNet_create(a.i(0), a.i(2), a.i(3), a.i(1), a.b(4))?; if a.i(5) > 0 { o(FFNet_extractWeights(&x, a.i(5))?) } else { o(x) } }
        "FFNet_createIrisExample" => { semilla(); let (x, y, z) = FFNet_createIrisExample(a.i(0), a.i(1))?; match a.i(2) { 1 => o(x), 2 => o(y), _ => o(z) } }
        "FFNet_copia" => o(a.o::<FFNet>(0).clone()),
        "FFNet_getNumberOfLayers" => n(FFNet_getNumberOfLayers(a.o(0)) as f64),
        "FFNet_getNumberOfUnitsInLayer" => { let x: &FFNet = a.o(0); let c = match a.a.get(1).map(|s| s.as_str()) { Some("salida") => x.numberOfLayers, Some("entrada") => 0, _ => { let c = a.i(1); if c > x.numberOfLayers - 1 { -1 } else { c } } }; n(FFNet_getNumberOfUnitsInLayer(x, c) as f64) }
        "FFNet_getNumberOfWeightsToLayer" => { let x: &FFNet = a.o(0); let c = if a.a[1] == "salida" { x.numberOfLayers } else if a.i(1) > x.numberOfLayers - 1 { -1 } else { a.i(1) }; n(FFNet_getNumberOfWeightsToLayer(x, c) as f64) }
        "FFNet_getCategoryOfOutputUnit" => Ok(V::T(FFNet_getCategoryOfOutputUnit(a.o(0), a.i(1)).into())),
        "FFNet_getOutputUnitOfCategory" => n(FFNet_getOutputUnitOfCategory(a.o(0), &a.a[1]) as f64),
        "FFNet_getBias" => n(FFNet_getBias(a.o(0), a.i(1), a.i(2))),
        "FFNet_getWeight" => n(FFNet_getWeight(a.o(0), a.i(1), a.i(2), a.i(3))?),
        "FFNet_setBias" => red!(|x| FFNet_setBias(x, a.i(1), a.i(2), a.f(3))?),
        "FFNet_setWeight" => red!(|x| FFNet_setWeight(x, a.i(1), a.i(2), a.i(3), a.f(4))?),
        "FFNet_reset" => { semilla(); red!(|x| FFNet_reset(x, a.f(1))) }
        "FFNet_selectBiasesInLayer" => { semilla(); red!(|x| { FFNet_selectBiasesInLayer(x, a.i(1)); FFNet_reset(x, 0.3) }) }
        "FFNet_selectAllWeights" => { semilla(); red!(|x| { FFNet_selectBiasesInLayer(x, 1); FFNet_selectAllWeights(x); FFNet_reset(x, 0.3) }) }
        "FFNet_extractWeights" => o(FFNet_extractWeights(a.o(0), a.i(1))?),
        "FFNet_weightsToMatrix" => o(FFNet_weightsToMatrix(a.o(0), a.i(1), false)?),
        "FFNet_weightsFromMatrix" => o(FFNet_weightsFromMatrix(a.o(0), a.o(1), a.i(2))?),
        "FFNet_ActivationList_to_Categories" => { semilla(); o(FFNet_ActivationList_to_Categories(a.o(0), a.o(1), modo(a, 2))?) }
        "FFNet_Categories_to_ActivationList" => o(FFNet_Categories_to_ActivationList(a.o(0), a.o(1))?),
        "FFNet_PatternList_to_Categories" => { semilla(); o(FFNet_PatternList_to_Categories(&mut a.o::<FFNet>(0).clone(), a.o(1), modo(a, 2))?) }
        "FFNet_PatternList_to_ActivationList" => o(FFNet_PatternList_to_ActivationList(&mut a.o::<FFNet>(0).clone(), a.o(1), a.i(2))?),
        "PatternList_Categories_to_FFNet" => { semilla(); o(PatternList_Categories_to_FFNet(a.o(0), a.o(1), a.i(2), a.i(3))?) }
        "FFNet_PatternList_ActivationList_getCosts_total" => n(FFNet_PatternList_ActivationList_getCosts_total(&mut a.o::<FFNet>(0).clone(), a.o(1), a.o(2), coste(a, 3))),
        "FFNet_PatternList_ActivationList_getCosts_average" => n(FFNet_PatternList_ActivationList_getCosts_average(&mut a.o::<FFNet>(0).clone(), a.o(1), a.o(2), coste(a, 3))),
        "FFNet_PatternList_Categories_getCosts_total" => n(FFNet_PatternList_Categories_getCosts_total(&mut a.o::<FFNet>(0).clone(), a.o(1), a.o(2), coste(a, 3))),
        "FFNet_PatternList_Categories_getCosts_average" => n(FFNet_PatternList_Categories_getCosts_average(&mut a.o::<FFNet>(0).clone(), a.o(1), a.o(2), coste(a, 3))),
        // Épocas, tolerancia, [ritmo, inercia,] coste; «dos» repite el aprendizaje con el mismo minimizador.
        "FFNet_PatternList_ActivationList_learnSM" => { let mut m = None; red!(|x| FFNet_PatternList_ActivationList_learnSM(x, &mut m, a.o(1), a.o(2), a.i(3), a.f(4), coste(a, 5))) }
        "FFNet_PatternList_ActivationList_learnSD" => { let mut m = None; red!(|x| FFNet_PatternList_ActivationList_learnSD(x, &mut m, a.o(1), a.o(2), a.i(3), a.f(4), a.f(5), a.f(6), coste(a, 7))) }
        "FFNet_PatternList_Categories_learnSM" => { let mut m = None; red!(|x| FFNet_PatternList_Categories_learnSM(x, &mut m, a.o(1), a.o(2), a.i(3), a.f(4), coste(a, 5))?) }
        "FFNet_PatternList_Categories_learnSD" => { let mut m = None; red!(|x| FFNet_PatternList_Categories_learnSD(x, &mut m, a.o(1), a.o(2), a.i(3), a.f(4), a.f(5), a.f(6), coste(a, 7))?) }
        // Aprende rápido, otra vez rápido con otro coste, despacio, y da el mínimo.
        "FFNet_getMinimum" => {
            let mut x: FFNet = a.o::<FFNet>(0).clone();
            let mut m = None;
            for i in 0..a.i(3) { if i == 2 { FFNet_PatternList_Categories_learnSD(&mut x, &mut m, a.o(1), a.o(2), 9, 1e-7, 0.05, 0.0, 1)? } else { FFNet_PatternList_Categories_learnSM(&mut x, &mut m, a.o(1), a.o(2), 20, 1e-7, i as i32 + 1)? } }
            n(FFNet_getMinimum(&m))
        }
        "PatternList_create" => o(PatternList_create(a.i(1), a.i(0))),
        "Categories_create" => o(Categories_create()),
        "Matrix_to_PatternList" => o(Matrix_to_PatternList(a.o(0), a.i(1))?),
        "PatternList_to_Matrix" => o(PatternList_to_Matrix(a.o(0))),
        "ActivationList_to_PatternList" => o(ActivationList_to_PatternList(a.o(0))),
        "Matrix_to_ActivationList" => o(Matrix_to_ActivationList(a.o(0))),
        "ActivationList_to_Matrix" => o(ActivationList_to_Matrix(a.o(0))),
        _ => super::ops_gram::op(nombre, a),
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Matrix_and_NMF.cpp (David Weenink 2019-2022).
use crate::comun::*;
use crate::dwsys::NMF::*;
use crate::fon::Matrix_createSimple;
use praat_objetos::{clases::{Matrix, NMF}, enums::kNMF_Initialization};

type Mejora = fn(&mut NMF, &MAT, integer, f64, f64) -> R<()>;
fn crea(me: &Matrix, n: integer, vueltas: integer, tolx: f64, told: f64, m: kNMF_Initialization, mejora: Mejora) -> R<NMF> {
    (|| {
        let mut thee = NMF_createFromGeneralMatrix(&me.z, n)?;
        NMF_initializeFactorization(&mut thee, &me.z, m)?;
        mejora(&mut thee, &me.z, vueltas, tolx, told)?;
        Ok(thee)
    })().context(|| format!("{}: NMF cannot be created.", messageName(me)))
}
pub fn Matrix_to_NMF_mu(me: &Matrix, n: integer, vueltas: integer, tolx: f64, told: f64, m: kNMF_Initialization) -> R<NMF> { crea(me, n, vueltas, tolx, told, m, NMF_improveFactorization_mu) }
pub fn Matrix_to_NMF_als(me: &Matrix, n: integer, vueltas: integer, tolx: f64, told: f64, m: kNMF_Initialization) -> R<NMF> { crea(me, n, vueltas, tolx, told, m, NMF_improveFactorization_als) }
pub fn Matrix_to_NMF_is(me: &Matrix, n: integer, vueltas: integer, tolx: f64, told: f64, m: kNMF_Initialization) -> R<NMF> { crea(me, n, vueltas, tolx, told, m, NMF_improveFactorization_is) }
pub fn NMF_to_Matrix(me: &NMF) -> Matrix { let mut t = Matrix_createSimple(me.numberOfRows, me.numberOfColumns); t.z = NMF_synthesize(me); t }

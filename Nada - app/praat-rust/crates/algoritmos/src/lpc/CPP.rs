// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/CPP.cpp (David Weenink 2024-2026). Sin las órdenes de dibujo.
use crate::comun::*;
use crate::fon::*;
use praat_numeros::*;
use praat_objetos::clases::{Matrix, Pitch, CPP};

pub fn CPP_create(tmin: f64, tmax: f64, nt: integer, dt: f64, t1: f64) -> CPP {
    let mut me = CPP::default();
    Matrix_init(&mut me, tmin, tmax, nt, dt, t1, 1.0, 1.0, 1, 1.0, 1.0);
    me.voiced = vec![false; nt as usize];
    me
}
/// Solo cuentan los cuadros sonoros. En Praat 7.0.04 ninguno lo es hasta «Mark unvoiced CPP frames».
fn CPP_getSoundingValues(me: &CPP, mut tmin: f64, mut tmax: f64) -> VEC {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let (n, imin, imax) = Sampled_getWindowSamples(me, tmin, tmax);
    if n < 1 { return vec![] }
    (imin..=imax).filter(|&i| me.voiced.get(i as usize - 1) == Some(&true)).map(|i| me.z[(1, i as usize)]).collect()
}
pub fn CPP_getMean(me: &CPP, tmin: f64, tmax: f64) -> f64 { NUMmean(&CPP_getSoundingValues(me, tmin, tmax)) }
pub fn CPP_getStandardDeviation(me: &CPP, tmin: f64, tmax: f64) -> f64 { NUMstdev(&CPP_getSoundingValues(me, tmin, tmax)) }
pub fn CPP_getQuantile(me: &CPP, quantile: f64) -> f64 {
    let mut v = CPP_getSoundingValues(me, 0.0, 0.0);
    v.sort_by(f64::total_cmp);
    NUMquantile(&v, quantile)
}
/// Praat 7.0.04 marca los cuadros en el CPP de partida, después de copiarlo: el resultado sale sin marcar y el que cambia es `me`.
pub fn CPP_and_Pitch_to_CPP_markVoicing(me: &mut CPP, thee: &Pitch) -> R<CPP> {
    require(me.xmin == thee.xmin && me.xmax == thee.xmax, || "The domains of the CPP and the Pitch should be equal.".into())?;
    let him = copia(&*me);
    me.voiced.resize(me.nx as usize, false);
    for i in 1..=me.nx { me.voiced[i as usize - 1] = Pitch_isVoiced_t(thee, Sampled_indexToX(me, i))? }
    Ok(him)
}
pub fn CPP_to_Matrix(me: &CPP) -> Matrix { let m: &Matrix = me; copia(m) }
pub fn Matrix_to_CPP(me: &Matrix) -> CPP {
    let mut thee = CPP_create(me.xmin, me.xmax, me.nx, me.dx, me.x1);
    thee.z.row_mut(1).copy_from_slice(me.z.row(1));
    thee
}

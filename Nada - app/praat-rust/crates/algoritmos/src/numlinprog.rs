// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/NUMlinprog.cpp (Paul Boersma 2008-2018), sobre `glpk.rs`.
use crate::comun::*;
use crate::glpk::*;
#[derive(Default)]
pub struct NUMlinprog { linearProgram: glp_prob, ivar: usize, val: Vec<f64> }
fn tipo(a: f64, b: f64) -> u8 { if a.is_nan() { if b.is_nan() { GLP_FR } else { GLP_UP } } else if b.is_nan() { GLP_LO } else if a == b { GLP_FX } else { GLP_DB } }
pub fn NUMlinprog_new(maximize: bool) -> NUMlinprog { let mut me = NUMlinprog::default(); me.linearProgram.maximiza = maximize; me }
pub fn NUMlinprog_addVariable(me: &mut NUMlinprog, lowerBound: f64, upperBound: f64, coeff: f64) {
    me.linearProgram.glp_add_col(tipo(lowerBound, upperBound), lowerBound, upperBound);
    me.val.push(0.0);
    me.linearProgram.glp_set_obj_coef(me.ivar, coeff);   // como en Praat: ivar es 0, así que solo cambia el término constante
}
pub fn NUMlinprog_addConstraint(me: &mut NUMlinprog, lowerBound: f64, upperBound: f64) {
    me.linearProgram.glp_add_row(tipo(lowerBound, upperBound), lowerBound, upperBound);
    me.ivar = 0;
}
pub fn NUMlinprog_addConstraintCoefficient(me: &mut NUMlinprog, coefficient: f64) {
    me.val[me.ivar] = coefficient;
    me.ivar += 1;
    if me.ivar == me.val.len() { me.linearProgram.glp_set_mat_row(&me.val) }
}
pub fn NUMlinprog_run(me: &mut NUMlinprog) -> R<()> {
    let r = match me.linearProgram.glp_simplex() {
        Err(Fallo::EBADB) => Some("Unable to start the search, because the initial basis is invalid."),
        Err(Fallo::ESING) => Some("Unable to start the search, because the basis matrix is singular."),
        Err(Fallo::ECOND) => Some("Unable to start the search, because the basis matrix is ill-conditioned."),
        Err(Fallo::EBOUND) => Some("Unable to start the search, because some variables have incorrect bounds."),
        Err(Fallo::EFAIL) => Some("Search prematurely terminated due to solver failure."),
        Ok(()) => match me.linearProgram.glp_get_status() {
            Estado::INFEAS => Some("Solution is infeasible."),
            Estado::NOFEAS => Some("Problem has no feasible solution."),
            Estado::UNBND => Some("Problem has unbounded solution."),
            Estado::UNDEF => Some("Solution is undefined."),
            _ => None,
        },
    };
    match r { Some(m) => praat_melder::throw(m).context(|| "Linear programming: not run.".into()), None => Ok(()) }
}
pub fn NUMlinprog_getPrimalValue(me: &NUMlinprog, ivar: integer) -> f64 { me.linearProgram.glp_get_col_prim(ivar as usize) }

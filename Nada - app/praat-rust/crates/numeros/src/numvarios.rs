// SPDX-License-Identifier: GPL-3.0-or-later
//! Módulos pequeños: dwsys/NUMselect.h, NUMmachar.cpp y NUMstring.cpp (David Weenink), y melder/NUMlinprog.cpp (Paul Boersma).
use crate::cmath::*;
use crate::lapack::dlamch;
use crate::num::*;
use crate::regular_exp::*;
use crate::str32::*;
use crate::str_::*;
use praat_melder::{ftoa, throw, R};

// ---- NUMselect.h
/// El cuantil sin ordenar del todo. Praat selecciona con el algoritmo de Alexandrescu; aquí, con el de la
/// biblioteca de Rust: el valor elegido es el mismo, aunque los demás no queden en el mismo orden.
pub fn NUMquantile_e(v: &mut [f64], factor: f64) -> R<f64> {
    if v.is_empty() { return throw("quantile_e: cannot determine quantile from an emplty vector.") }
    if v.len() == 1 { return Ok(v[0]) }
    let place = fma(factor, v.len() as f64, 0.5);
    let left = Melder_ifloor(place)?.clamp(1, v.len() as i64 - 1);
    let (_, medio, altos) = v.select_nth_unstable_by(left as usize - 1, f64::total_cmp);
    let min = altos.iter().copied().fold(altos[0], |m, x| if x < m { x } else { m });
    let slope = min - *medio;
    Ok(if slope == 0.0 { *medio } else { fma(place - left as f64, slope, *medio) })
}

// ---- NUMmachar.cpp
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct machar_Table { pub base: i32, pub t: i32, pub emin: i32, pub emax: i32, pub rnd: i32, pub prec: f64, pub eps: f64, pub rmin: f64, pub sfmin: f64, pub rmax: f64 }
pub fn NUMmachar() -> machar_Table {
    let i = |c| dlamch(c) as i32;
    machar_Table { base: i('B'), t: i('N'), emin: i('M'), emax: i('L'), rnd: i('R'), prec: dlamch('P'), eps: dlamch('E'), rmin: dlamch('U'), sfmin: dlamch('S'), rmax: dlamch('O') }
}

// ---- NUMstring.cpp
/// Lo que hay desde la primera coincidencia.
pub fn strstr_regexp(string: &str, search_regexp: &str) -> R<Option<String>> {
    let mut re = CompileRE_throwable(search_regexp, 0)?;
    let texto = a32(string);
    Ok(ExecRE_32(&mut re, &texto, 0, None, false, 0, 0, None, None).then(|| de32(&texto[re.startp[0].unwrap()..texto.len() - 1])))
}
/// (resultado, coincidencias, textos con alguna coincidencia)
pub fn string32vector_searchAndReplace(me: &[String], search: &str, replace: &str, maximumNumberOfReplaces: i64, use_regexp: bool) -> R<(Vec<String>, i64, i64)> {
    let mut re = if use_regexp { Some(CompileRE_throwable(search, 0)?) } else { None };
    let (mut nmatches, mut nstringmatches) = (0, 0);
    let result = me.iter().map(|x| {
        let (r, n) = match &mut re {
            Some(re) => replace_regex_STR_cuenta(x, re, replace, maximumNumberOfReplaces),
            None => (replace_STR(x, search, replace, maximumNumberOfReplaces), replace_STR_cuantas(x, search, maximumNumberOfReplaces)),
        };
        nmatches += n;
        nstringmatches += (n > 0) as i64;
        r
    }).collect();
    Ok((result, nmatches, nstringmatches))
}
pub fn NUMnumber_as_stringWithDotReplacedByUnderscore(time: f64) -> String { ftoa::double(time).replace('.', "_") }

// ---- NUMlinprog.cpp: la interfaz está, pero falta el símplex de GLPK (glp_simplex).
#[derive(Clone, Debug, Default)]
pub struct NUMlinprog { pub maximize: bool, pub variables: Vec<(f64, f64, f64)>, pub restricciones: Vec<(f64, f64, Vec<f64>)> }
pub fn NUMlinprog_new(maximize: bool) -> NUMlinprog { NUMlinprog { maximize, ..Default::default() } }
pub fn NUMlinprog_addVariable(me: &mut NUMlinprog, lowerBound: f64, upperBound: f64, coeff: f64) { me.variables.push((lowerBound, upperBound, coeff)) }
pub fn NUMlinprog_addConstraint(me: &mut NUMlinprog, lowerBound: f64, upperBound: f64) { me.restricciones.push((lowerBound, upperBound, vec![])) }
pub fn NUMlinprog_addConstraintCoefficient(me: &mut NUMlinprog, coefficient: f64) {
    if let Some(r) = me.restricciones.last_mut() { r.2.push(coefficient) }
}
pub fn NUMlinprog_run(_me: &mut NUMlinprog) -> R<()> { throw("Pendiente de traducir: glp_simplex") }
pub fn NUMlinprog_getPrimalValue(_me: &NUMlinprog, _ivar: i64) -> R<f64> { throw("Pendiente de traducir: glp_get_col_prim") }

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::sort::NUMquantile;
    #[test]
    fn cuenta_y_cuantil() {
        let x: Vec<String> = ["aXbX", "", "XXX"].map(String::from).to_vec();
        assert_eq!(string32vector_searchAndReplace(&x, "X", "-", 0, false).unwrap(), (vec!["a-b-".into(), "".into(), "---".into()], 5, 2));
        assert_eq!(string32vector_searchAndReplace(&x, "X", "-", 0, true).unwrap(), (vec!["a-b-".into(), "".into(), "---".into()], 5, 2));
        for n in 1..60 {
            let mut v: Vec<f64> = (0..n).map(|i| ((i * 37) % 23) as f64 * 0.7).collect();
            let mut o = v.clone();
            o.sort_by(f64::total_cmp);
            for q in [0.0, 0.1, 0.5, 0.9, 1.0] { assert_eq!(NUMquantile(&o, q), NUMquantile_e(&mut v, q).unwrap()) }
        }
        assert_eq!(NUMmachar().t, 53);
        assert_eq!(NUMmachar().emax, 1024);
    }
}

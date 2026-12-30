// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/SVD.cpp: la clase SVD (el cálculo está en praat-numeros) y la GSVD (David Weenink 1993-2024).
use crate::comun::*;
use praat_numeros::{lapack, svd, *};
use praat_objetos::clases::{GSVD, SVD};
type MAT = praat_numeros::MAT;

pub fn numerica(me: &SVD) -> svd::SVD { svd::SVD { tolerance: me.tolerance, isTransposed: me.isTransposed, numberOfRows: me.numberOfRows as usize, numberOfColumns: me.numberOfColumns as usize, u: me.u.clone(), v: me.v.clone(), d: me.d.clone() } }
pub fn SVD_createFromGeneralMatrix(m: &MAT) -> R<SVD> {
    let s = svd::SVD_createFromGeneralMatrix(m)?;
    Ok(SVD { tolerance: s.tolerance, isTransposed: s.isTransposed, numberOfRows: s.numberOfRows as integer, numberOfColumns: s.numberOfColumns as integer, u: s.u, v: s.v, d: s.d, ..Default::default() })
}
pub fn GSVD_create_vacia(numberOfColumns: integer) -> GSVD {
    let n = numberOfColumns as usize;
    GSVD { numberOfColumns, q: MAT::zero(n, n), r: MAT::zero(n, n), d1: vec![0.0; n], d2: vec![0.0; n], ..Default::default() }
}
pub fn GSVD_create(m1: &MAT, m2: &MAT) -> R<GSVD> {
    let (m, n, p) = (m1.nrow, m1.ncol, m2.nrow);
    let (mut a, mut b) = (transpose_MAT(m1), transpose_MAT(m2));
    let g = lapack::dggsvd_q(m as i64, n as i64, p as i64, &mut a.cells, &mut b.cells);
    (|| {
        require(g.info == 0, || format!("dggsvd failed with error = {}", g.info))?;
        let kl = (g.k + g.l) as usize;
        // Praat se detiene si el rango es menor que el número de columnas, porque Q no cabe.
        require(kl == n, || format!("GSVD: el rango conjunto ({kl}) es menor que el número de columnas ({n})."))?;
        let mut me = GSVD_create_vacia(kl as integer);
        me.d1.copy_from_slice(&g.alpha[..kl]);
        me.d2.copy_from_slice(&g.beta[..kl]);
        me.q = transpose_MAT(&MAT { nrow: n, ncol: n, cells: g.q });
        // Con m < n, Praat lee de `a` más allá de sus filas (y de la matriz: aquí 0).
        for i in 1..=kl { for j in i..=kl { me.r[(i, j)] = a.cells.get(i - 1 + (n - kl + j - 1) * m).copied().unwrap_or(0.0) } }
        Ok(me)
    })().context(|| "GSVD not created.".into())
}
pub fn GSVD_setTolerance(me: &mut GSVD, tolerance: f64) { me.tolerance = tolerance }
pub fn GSVD_getTolerance(me: &GSVD) -> f64 { me.tolerance }

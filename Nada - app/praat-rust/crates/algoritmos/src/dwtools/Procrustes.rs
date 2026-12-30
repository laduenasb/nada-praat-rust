// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/AffineTransform.cpp, Procrustes.cpp, Configuration_and_Procrustes.cpp y Configuration_AffineTransform.cpp (David Weenink 1993-2023).
use crate::comun::*;
use crate::stat::*;
use praat_numeros::{svd::*, *};
use praat_objetos::{clases::{AffineTransform, Configuration, Procrustes, TableOfReal}, thing::Data};

/// Lo que en Praat son los métodos virtuales v_transform y v_invert.
pub trait Transformacion: Data {
    fn dimension(&self) -> integer;
    fn transform(&self, dentro: &MAT) -> MAT;
}
fn suma(m: &mut MAT, t: &[f64]) { for i in 1..=m.nrow { for (x, t) in m.row_mut(i).iter_mut().zip(t) { *x += t } } }
impl Transformacion for AffineTransform {
    fn dimension(&self) -> integer { self.dimension }
    fn transform(&self, dentro: &MAT) -> MAT { let mut m = mul_MAT(dentro, &self.r); suma(&mut m, &self.t); m }
}
impl Transformacion for Procrustes {
    fn dimension(&self) -> integer { self.base.dimension }
    fn transform(&self, dentro: &MAT) -> MAT { let mut m = mul_MAT(dentro, &self.r); for x in &mut m.cells { *x *= self.s } suma(&mut m, &self.t); m }
}
pub fn AffineTransform_init(me: &mut AffineTransform, dimension: integer) -> R<()> {
    require(dimension > 0, || "Dimensionality should be greater than zero.".into())?;
    me.dimension = dimension;
    me.r = MAT::zero(dimension as usize, dimension as usize);
    me.t = vec![0.0; dimension as usize];
    Ok(())
}
pub fn AffineTransform_create(dimension: integer) -> R<AffineTransform> { let mut me = AffineTransform::default(); AffineTransform_init(&mut me, dimension).context(|| "AffineTransform not created.".into())?; Ok(me) }
pub fn AffineTransform_invert(me: &AffineTransform) -> R<AffineTransform> {
    let mut thee: AffineTransform = copia(me);
    thee.r = newMATpseudoInverse(&me.r, 0.000001)?;
    thee.t = mul_VEC_mv(&thee.r, &me.t).iter().map(|x| x * -1.0).collect();
    Ok(thee)
}
pub fn Procrustes_invert(me: &Procrustes) -> Procrustes {
    let mut thee: Procrustes = copia(me);
    thee.s = if me.s == 0.0 { 1.0 } else { 1.0 / me.s };
    thee.r = transpose_MAT(&me.r);
    let s = thee.s;
    thee.t = mul_VEC_mv(&me.r, &me.t).iter().map(|x| x * -s).collect();
    thee
}
pub fn AffineTransform_extractMatrix(me: &AffineTransform) -> R<TableOfReal> {
    let mut thee = TableOfReal_deMAT(me.r.clone())?;
    thee.rowLabels = (1..=me.dimension).map(|i| Some(i.to_string())).collect();
    thee.columnLabels = thee.rowLabels.clone();
    Ok(thee)
}
pub fn AffineTransform_extractTranslationVector(me: &AffineTransform) -> R<TableOfReal> { TableOfReal_deMAT(MAT { nrow: 1, ncol: me.t.len(), cells: me.t.clone() }) }
pub fn Procrustes_create(dimension: integer) -> R<Procrustes> {
    let mut me = Procrustes::default();
    AffineTransform_init(&mut me, dimension).context(|| "Procrustes not created.".into())?;
    me.s = 1.0;
    for i in 1..=dimension as usize { me.r[(i, i)] = 1.0 }
    Ok(me)
}
pub fn Configurations_to_Procrustes(me: &Configuration, thee: &Configuration, orthogonal: bool) -> R<Procrustes> {
    (|| {
        require(me.numberOfRows == thee.numberOfRows && me.numberOfColumns == thee.numberOfColumns, || "Configurations must have the same number of points and the same dimension.".into())?;
        let mut p = Procrustes_create(me.numberOfColumns)?;
        let (r, ts) = NUMprocrustes(&me.data, &thee.data, !orthogonal)?;
        p.r = r;
        if let Some((t, s)) = ts { p.t = t; p.s = s }
        Ok(p)
    })().context(|| "Procrustes from two Configurations not created.".into())
}
fn col(m: &MAT, j: usize) -> VEC { crate::comun::columna(m, j as integer) }
fn do_steps45(w: &MAT, t: &mut MAT, c: &MAT) -> f64 {
    for j in 1..=w.ncol { if NUMinner(&col(w, j), &col(t, j)) < 0.0 { for i in 1..=t.nrow { t[(i, j)] *= -1.0 } } }
    let mut f = 0.0;
    for j in 1..=w.ncol {
        let tj = col(t, j);
        let d = NUMinner(&col(w, j), &tj);
        let mut tct = 0.0;
        for k in 1..=w.ncol { tct = fma(t[(k, j)], NUMinner(c.row(k), &tj), tct) }
        if tct > 0.0 { f = (Largo::from(f) + Largo::from(d) / Largo::from(tct.sqrt())).into() }
    }
    f
}
/// La escala inicial usa la fila `icol` de b leída a lo largo de la columna (sigue en las filas siguientes), como en Praat.
fn NUMmaximizeCongruence_inplace(t: &mut MAT, b: &MAT, a: &MAT, maximumNumberOfIterations: integer, tolerance: f64) -> R<()> {
    if b.ncol == 1 { t[(1, 1)] = 1.0; return Ok(()) }
    let n = b.ncol;
    let mut u = MAT::zero(n, n);
    let mut evec = vec![0.0; n];
    let c = mtm_MAT(a);
    let mut w = mul_MAT(&transpose_MAT(a), b);
    require(NUMsum_MAT(&c) != 0.0 && NUMsum_MAT(&w) != 0.0, || "NUMmaximizeCongruence: the matrix should not be zero.".into())?;
    for j in 1..=n {
        let fila: VEC = (0..b.nrow).map(|k| b.cells.get((j - 1) * n + k).copied().unwrap_or(0.0)).collect();
        let mut scale = NUMinner(&col(b, j), &fila);
        if scale > 0.0 { scale = 1.0 / scale.sqrt() }
        for i in 1..=n { w[(i, j)] *= scale }
    }
    evec[0] = 1.0;
    let rho = VECdominantEigenvector_inplace(&mut evec, &c, 1.0e-6)?;
    let mut f = do_steps45(&w, t, &c);
    let mut k = 0;
    loop {
        for j in 1..=n {
            let mut p = Largo::from(0.0);
            for k in 1..=n { for i in 1..=n { p += Largo::from(t[(k, j)] * c[(k, i)] * t[(i, j)]) } }
            let p: f64 = p.into();
            let tj = col(t, j);
            let q = NUMinner(&col(&w, j), &tj);
            let ww = NUMsum2(&col(&w, j));
            for i in 1..=n {
                u[(i, j)] = if q == 0.0 { 0.0 } else {
                    let ct = NUMinner(c.row(i), &tj);
                    (q * fma(-rho, t[(i, j)], ct) / p - 2.0 * ww * t[(i, j)] / q - w[(i, j)]) / p.sqrt()
                };
            }
        }
        let svd = SVD_createFromGeneralMatrix(&u)?;
        *t = mul_MAT(&svd.u, &transpose_MAT(&svd.v));
        for x in &mut t.cells { *x *= -1.0 }
        k += 1;
        let f_old = f;
        f = do_steps45(&w, t, &c);
        if !((f_old - f).abs() > max(tolerance * f_old.abs(), NUMeps) && k < maximumNumberOfIterations) { return Ok(()) }
    }
}
pub fn Configurations_to_AffineTransform_congruence(me: &Configuration, thee: &Configuration, maximumNumberOfIterations: integer, tolerance: f64) -> R<AffineTransform> {
    (|| {
        let mut p = Configurations_to_Procrustes(me, thee, false)?;
        NUMmaximizeCongruence_inplace(&mut p.r, &me.data, &thee.data, maximumNumberOfIterations, tolerance)?;
        let mut at = AffineTransform_create(p.dimension)?;
        at.r = p.r.clone();
        Ok(at)
    })().context(|| format!("{}: no congruence transformation created.", messageName(me)))
}
pub fn Configuration_AffineTransform_to_Configuration(me: &Configuration, thee: &dyn Transformacion) -> R<Configuration> {
    require(me.numberOfColumns == thee.dimension(), || "The number of columns in the Configuration should equal the dimension of the transform.".into()).context(|| "Configuration not created.".into())?;
    let mut him: Configuration = copia(me);
    him.data = thee.transform(&me.data);
    Ok(him)
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Configuration.cpp (David Weenink 1993-2023).
use crate::comun::*;
use crate::dwtools::{Procrustes::*, TableOfReal_extensions::*, PCA::*};
use crate::stat::*;
use praat_numeros::*;
use praat_objetos::clases::{Configuration, TableOfReal};

static R_x1: [f64; 32] = [-5.0, -5.0, -5.0, -5.0, -5.0, -5.0, -5.0, -5.0, -5.0, -5.0, -5.0, -4.0, -3.0, -2.0, -1.0, 0.0, 1.0, 2.25, 3.0, 3.0, 2.25, 1.0, 0.0, -1.0, -2.0, -3.0, -4.0, -1.0, 0.0, 1.0, 2.0, 3.0];
static R_y1: [f64; 32] = [-6.0, -5.0, -4.0, -3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0, 4.0, 4.0, 4.0, 4.0, 4.0, 4.0, 4.0, 3.5, 2.0, 1.0, -0.5, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -2.0, -3.0, -4.0, -5.0, -6.0];
static R_x2: [f64; 32] = [0.94756043346272423, 0.73504466902509913, 0.4528453515175927, 0.46311499024105723, 0.30345454816993439, 0.075184942115601547, -0.090010071904764719, -0.19630977381424003, -0.36341509807865086, -0.54216996409132612, -0.68704678013309872, -0.67370169194623086, -0.69336494336440502, -0.67809065144478664, -0.61382610572366281, -0.68656530656078996, -0.57704879646736551, -0.63417502349009069, -0.37153350651419026, -0.091809666009009777, 0.054833807442559397, 0.1445593164362155, 0.055587230806920782, 0.18201798315035453, 0.048445620192953162, 0.081595930742961439, 0.20063623749033621, 0.28546520751183313, 0.39384438699721991, 0.62832258520372286, 0.78548335015622228, 1.0610707888793069];
static R_y2: [f64; 32] = [0.49630791172076621, 0.53320347382055022, 0.62384637225470441, 0.47592708487655661, 0.50364353255684202, 0.55311720162084443, 0.55118713773007066, 0.50007736370068601, 0.40432332354648709, 0.49817059660482677, 0.49803436631629411, 0.33213829258059019, 0.14585700576425648, -0.022110500334692869, -0.1752555003289698, -0.29448744336706828, -0.45639468287493545, -0.59177815505008013, -0.74980550818568981, -0.78095916436791279, -0.64447562732895125, -0.49526830813007033, -0.22443396573313243, -0.066378148077667398, -0.03498490725857361, 0.16196028200653381, 0.30633527000982519, -0.14894460651161745, -0.30808798640907431, -0.35920781945385832, -0.62766325578928184, -0.60389363590825562];

/// Empieza con posiciones al azar, como en Praat.
pub fn Configuration_create(numberOfPoints: integer, numberOfDimensions: integer) -> R<Configuration> {
    (|| {
        let mut me = Configuration::default();
        TableOfReal_init(&mut me, numberOfPoints, numberOfDimensions)?;
        TableOfReal_setSequentialRowLabels(&mut me, 0, 0, "", 1, 1)?;
        TableOfReal_setSequentialColumnLabels(&mut me, 0, 0, "dimension ", 1, 1)?;
        me.metric = 2;
        me.w = vec![1.0; numberOfDimensions as usize];
        Configuration_randomize(&mut me);
        Ok(me)
    })().context(|| "Configuration not created.".into())
}
pub fn Configuration_setMetric(me: &mut Configuration, metric: integer) { me.metric = metric }
pub fn Configuration_setDefaultWeights(me: &mut Configuration) { me.w.fill(1.0) }
pub fn Configuration_setSqWeights(me: &mut Configuration, weight: &[f64]) { for (w, x) in me.w.iter_mut().zip(weight) { *w = x.sqrt() } }
pub fn Configuration_normalize(me: &mut Configuration, mut sumsq: f64, columns: bool) {
    TableOfReal_centreColumns(me);
    if columns { MATnormalizeColumns_inplace(&mut me.data, 2.0, if sumsq <= 0.0 { 1.0 } else { sumsq.sqrt() }) } else {
        if sumsq <= 0.0 { sumsq = me.numberOfRows as f64 }
        MATnormalize_inplace(&mut me.data, 2.0, sumsq);
    }
}
pub fn Configuration_randomize(me: &mut Configuration) { for x in &mut me.data.cells { *x = NUMrandomUniform(-1.0, 1.0) } }
pub fn Configuration_rotate(me: &mut Configuration, mut dimension1: integer, mut dimension2: integer, angle_degrees: f64) {
    if dimension1 == dimension2 || angle_degrees == 0.0 { return }
    if dimension1 > dimension2 { std::mem::swap(&mut dimension1, &mut dimension2) }
    if dimension1 < 1 || dimension2 > me.numberOfColumns { return }
    let phi = std::f64::consts::PI * (2.0 - angle_degrees / 180.0);
    let (cosa, sina) = (cos(phi), sin(phi));
    let (a, b) = (dimension1 as usize, dimension2 as usize);
    for i in 1..=me.data.nrow {
        let (x1, x2) = (me.data[(i, a)], me.data[(i, b)]);
        me.data[(i, a)] = fma(cosa, x1, sina * x2);
        me.data[(i, b)] = fma(-sina, x1, cosa * x2);
    }
}
pub fn Configuration_invertDimension(me: &mut Configuration, dimension: integer) {
    if dimension < 1 || dimension > me.numberOfColumns { return }
    for i in 1..=me.data.nrow { let x = &mut me.data[(i, dimension as usize)]; *x = -*x }
}
fn NUMsquaredVariance(a: &MAT, rawPowers: bool) -> f64 {
    let mut v4 = Largo::from(0.0);
    for j in 1..=a.ncol {
        let (mut sum4, mut mean) = (Largo::from(0.0), Largo::from(0.0));
        for i in 1..=a.nrow { let sq = a[(i, j)] * a[(i, j)]; sum4 += Largo::from(sq * sq); mean += Largo::from(sq) }
        v4 += sum4;
        if !rawPowers { v4 -= mean * mean / Largo::from(a.nrow as f64) }
    }
    v4.into()
}
fn NUMvarimax(xm: &MAT, normalizeRows: bool, quartimax: bool, mut maximumNumberOfIterations: integer, tolerance: f64) -> MAT {
    let mut ym = xm.clone();
    if xm.ncol == 1 { return ym }
    if xm.ncol == 2 { maximumNumberOfIterations = 1 }
    let mut norm = vec![0.0; xm.nrow];
    if normalizeRows { for i in 1..=ym.nrow { norm[i - 1] = NUMnorm(ym.row(i), 2.0); for x in ym.row_mut(i) { *x /= norm[i - 1] } } }
    let mut varianceSq = NUMsquaredVariance(&ym, quartimax);
    if varianceSq == 0.0 { return ym }
    let mut k = 0;
    loop {
        for icol in 1..=xm.ncol {
            for jcol in icol + 1..=xm.ncol {
                let mut u: VEC = (1..=xm.nrow).map(|i| { let (x, y) = (ym[(i, icol)], ym[(i, jcol)]); fma(x, x, -(y * y)) }).collect();
                let mut v: VEC = (1..=xm.nrow).map(|i| 2.0 * ym[(i, icol)] * ym[(i, jcol)]).collect();
                if !quartimax && xm.nrow != 1 { centre_VEC_inout(&mut u); centre_VEC_inout(&mut v); }
                let a = 2.0 * NUMinner(&u, &v);
                let b = NUMinner(&u, &u) - NUMinner(&v, &v);
                let c = hypot(a, b);
                let mut vc = ((c + b) / (2.0 * c)).sqrt();
                if a > 0.0 { vc = -vc }
                let cost = (0.5 + 0.5 * vc).sqrt();
                let sint = (0.5 - 0.5 * vc).sqrt();
                let (t11, t12, t21, t22) = if vc < 0.0 { (sint, cost, cost, -sint) } else { (cost, sint, -sint, cost) };
                for i in 1..=xm.nrow {
                    let (x, y) = (ym[(i, icol)], ym[(i, jcol)]);
                    ym[(i, icol)] = fma(x, t11, y * t21);
                    ym[(i, jcol)] = fma(x, t12, y * t22);
                }
            }
        }
        k += 1;
        let old = varianceSq;
        varianceSq = NUMsquaredVariance(&ym, quartimax);
        if !((old - varianceSq).abs() > max(tolerance * old, NUMeps) && k < maximumNumberOfIterations) { break }
    }
    // Con varianza nula Praat sale antes y deja las filas normalizadas.
    if normalizeRows { for i in 1..=ym.nrow { for x in ym.row_mut(i) { *x *= norm[i - 1] } } }
    ym
}
pub fn Configuration_varimax(me: &Configuration, normalizeRows: bool, quartimax: bool, maximumNumberOfIterations: integer, tolerance: f64) -> Configuration {
    let mut thee: Configuration = copia(me);
    thee.data = NUMvarimax(&me.data, normalizeRows, quartimax, maximumNumberOfIterations, tolerance);
    thee
}
pub fn Configuration_congruenceRotation(me: &Configuration, thee: &Configuration, maximumNumberOfIterations: integer, tolerance: f64) -> R<Configuration> {
    Configurations_to_AffineTransform_congruence(me, thee, maximumNumberOfIterations, tolerance).and_then(|at| Configuration_AffineTransform_to_Configuration(me, &at)).context(|| format!("{}: congruence rotation not performed.", messageName(me)))
}
pub fn Configuration_rotateToPrincipalDirections(me: &mut Configuration) -> R<()> {
    let t = messageName(me);
    me.data = MAT_asPrincipalComponents(&me.data, me.data.ncol).context(|| format!("{t}: not rotated to principal directions."))?;
    Ok(())
}
pub fn TableOfReal_to_Configuration(me: &TableOfReal) -> R<Configuration> {
    let mut thee = Configuration_create(me.numberOfRows, me.numberOfColumns)?;
    thee.data = me.data.clone();
    TableOfReal_copyLabels(me, &mut thee, 1, 1)?;
    Ok(thee)
}
pub fn TableOfReal_to_Configuration_pca(me: &TableOfReal, mut numberOfDimensions: integer) -> R<Configuration> {
    if numberOfDimensions < 1 || numberOfDimensions > me.numberOfColumns { numberOfDimensions = me.numberOfColumns }
    TableOfReal_to_PCA_byRows(me).and_then(|p| PCA_TableOfReal_to_Configuration(&p, me, numberOfDimensions)).context(|| format!("{}: pca not performed.", messageName(me)))
}
pub fn Configuration_createLetterRExample(choice: integer) -> R<Configuration> {
    let mut me = Configuration_create(32, 2)?;
    praat_objetos::thing::Data::thing_mut(&mut me).name = Some(if choice == 2 { "R_fit" } else { "R" }.into());
    let (x, y) = if choice == 2 { (&R_x2, &R_y2) } else { (&R_x1, &R_y1) };
    for i in 1..=32 { me.data[(i, 1)] = x[i - 1]; me.data[(i, 2)] = y[i - 1] }
    Ok(me)
}
pub fn Configuration_createCarrollWishExample() -> R<Configuration> {
    let mut me = Configuration_create(9, 2)?;
    me.data.cells = vec![-1.0, 1.0, 0.0, 1.0, 1.0, 1.0, -1.0, 0.0, 0.0, 0.0, 1.0, 0.0, -1.0, -1.0, 0.0, -1.0, 1.0, -1.0];
    me.rowLabels = "ABCDEFGHI".chars().map(|c| Some(c.into())).collect();
    Ok(me)
}

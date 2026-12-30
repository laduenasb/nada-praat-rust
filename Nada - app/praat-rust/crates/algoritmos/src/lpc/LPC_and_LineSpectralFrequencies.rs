// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/LPC_and_LineSpectralFrequencies.cpp (David Weenink 2016-2025).
//! Si en un cuadro no aparecen todas las raíces, se usan las que quedaron del cuadro anterior del mismo hilo.
use super::LPC::LPC_createCompletelyInitialized;
use super::LineSpectralFrequencies::LineSpectralFrequencies_create;
use crate::comun::*;
use crate::dwsys::Polynomial::*;
use crate::dwsys::Roots::Roots_create;
use praat_melder::progreso::{self, Progreso};
use praat_numeros::{acos, cos, NUMpi};
use praat_objetos::clases::{LPC_Frame, LineSpectralFrequencies, Polynomial, Roots, LPC};

fn cos2x(g: &mut [f64]) {
    let n = g.len() as integer;
    let mut g = M1(g);
    for i in 3..=n {
        for j in (i + 1..=n).rev() { g[j - 2] -= g[j] }
        g[i - 2] = fma(-2.0, g[i], g[i - 2]);
    }
}
fn termina(p: &mut Polynomial, g_order: integer) {
    let mut c = M1(&mut p.coefficients);
    for i in 1..=g_order + 1 { c[i] = c[g_order + i] }
    p.numberOfCoefficients = g_order + 1;
    cos2x(&mut p.coefficients[..g_order as usize + 1]);
}
fn LPC_Frame_into_Polynomial_sum(me: &LPC_Frame, psum: &mut Polynomial) {
    let order = me.nCoefficients as integer;
    let (a, mut c) = (S1(&me.a), M1(&mut psum.coefficients));
    c[order + 2] = 1.0;
    for i in 1..=order { c[order + 2 - i] = a[i] + a[order + 1 - i] }
    c[1] = 1.0;
    psum.numberOfCoefficients = order + 2;
    if order % 2 == 0 { Polynomial_divide_firstOrderFactor(psum, -1.0); }
    termina(psum, (order + 1) / 2);
}
fn LPC_Frame_into_Polynomial_dif(me: &LPC_Frame, pdif: &mut Polynomial) {
    let order = me.nCoefficients as integer;
    let (a, mut c) = (S1(&me.a), M1(&mut pdif.coefficients));
    c[order + 2] = -1.0;
    for i in 1..=order { c[order + 2 - i] = -a[i] + a[order + 1 - i] }
    c[1] = 1.0;
    pdif.numberOfCoefficients = order + 2;
    if order % 2 == 0 { Polynomial_divide_firstOrderFactor(pdif, 1.0); } else { Polynomial_divide_secondOrderFactor(pdif, 1.0) }
    let g_order = pdif.numberOfCoefficients / 2;
    termina(pdif, g_order);
}
fn Polynomial_into_Roots_searchOnGrid(me: &Polynomial, thee: &mut Roots, gridSize: f64) -> R<integer> {
    let mut xmin = me.xmin;
    let mut n = 0;
    while xmin < me.xmax && n < me.numberOfCoefficients - 1 {
        let xmax = min(me.xmax, xmin + gridSize);
        let root = Polynomial_findOneSimpleRealRoot_ridders(me, xmin, xmax)?;
        if isdefined(root) && (n == 0 || thee.roots[n as usize - 1].0 != root) { thee.roots[n as usize] = (root, 0.0); n += 1; }
        xmin = xmax;
    }
    Ok(n)
}
pub fn LPC_to_LineSpectralFrequencies(me: &LPC, mut gridSize: f64) -> R<LineSpectralFrequencies> {
    let order = me.maxnCoefficients as integer;
    let mut thee = LineSpectralFrequencies_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, order, 0.5 / me.samplingPeriod);
    if gridSize <= 0.0 { gridSize = 0.02 }
    let maximumFrequency = thee.maximumFrequency;
    let n = order + 1;
    let _progreso = Progreso::nuevo("LPC to LineSpectralFrequencies...")
        .context(|| format!("{}: no LineSpectralFrequencies created.", messageName(me)))?;
    por_cuadros(&mut thee.d_frames, 40,
        || Ok((Polynomial_create(-2.0, 2.0, n), Polynomial_create(-2.0, 2.0, n), Roots_create((n + 1) / 2))),
        |(gsum, gdif, roots), cuadro, out| {
            if let Some(fraccion) = progreso::estimado() {
                let analizados = iround(me.nx as f64 * fraccion)?;
                progreso::avisa(0.98 * fraccion, &format!("Analysed approximately {analizados} out of {} frames", me.nx))?;
            }
            let l = &me.d_frames[cuadro as usize - 1];
            out.frequencies = vec![0.0; order as usize];
            out.numberOfFrequencies = order;
            LPC_Frame_into_Polynomial_sum(l, gsum);
            let hsum = gsum.numberOfCoefficients - 1;
            LPC_Frame_into_Polynomial_dif(l, gdif);
            let hdif = gdif.numberOfCoefficients - 1;
            let (mut grid, mut bisections, mut found) = (gridSize, 0, 0);
            while found < hsum && bisections < 10 { found = Polynomial_into_Roots_searchOnGrid(gsum, roots, grid)?; grid *= 0.5; bisections += 1; }
            let r = |i: integer| roots.roots[i as usize - 1].0;
            let mut f = M1(&mut out.frequencies);
            for i in 1..=hsum { f[2 * i - 1] = acos(r(hsum + 1 - i) / 2.0) / NUMpi * maximumFrequency }
            for i in 1..=hdif {
                let xmax = r(hsum + 1 - i);
                let xmin = if i == hsum { gsum.xmin } else { r(hsum - i) };
                let root = Polynomial_findOneSimpleRealRoot_ridders(gdif, xmin, xmax)?;
                if isdefined(root) { f[2 * i] = acos(root / 2.0) / NUMpi * maximumFrequency } else { out.numberOfFrequencies -= 1 }
            }
            out.frequencies.resize(out.numberOfFrequencies as usize, 0.0);
            Ok(())
        },
    ).context(|| format!("{}: no LineSpectralFrequencies created.", messageName(me)))?;
    Ok(thee)
}
pub fn LineSpectralFrequencies_to_LPC(me: &LineSpectralFrequencies) -> R<LPC> {
    let mut thee = LPC_createCompletelyInitialized(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.maximumNumberOfFrequencies, 0.5 / me.maximumFrequency);
    let capacidad = me.maximumNumberOfFrequencies + 2;
    let _progreso = Progreso::nuevo("LineSpectralFrequencies to LPC...")
        .context(|| format!("{}: no LPC created from LineSpectralFrequencies.", messageName(me)))?;
    por_cuadros(&mut thee.d_frames, 40,
        || Ok((Polynomial_create(-1.0, 1.0, capacidad), Polynomial_create(-1.0, 1.0, capacidad))),
        |(fs, fa), cuadro, frame| {
            if let Some(fraccion) = progreso::estimado() {
                let analizados = iround(me.nx as f64 * fraccion)?;
                progreso::avisa(0.98 * fraccion, &format!("Analysed approximately {analizados} out of {} frames", me.nx))?;
            }
            let l = &me.d_frames[cuadro as usize - 1];
            let (n, f, a) = (l.numberOfFrequencies, S1(&l.frequencies), &mut frame.a);
            let m = (n + 1) / 2;
            for i in 1..=m { a[i as usize - 1] = -2.0 * cos(f[2 * i - 1] / me.maximumFrequency * NUMpi) }
            Polynomial_initFromProductOfSecondOrderTerms(fs, &a[..m as usize]);
            let m = n / 2;
            for i in 1..=m { a[i as usize - 1] = -2.0 * cos(f[2 * i] / me.maximumFrequency * NUMpi) }
            Polynomial_initFromProductOfSecondOrderTerms(fa, &a[..m as usize]);
            if n % 2 == 0 { Polynomial_multiply_firstOrderFactor(fs, -1.0); Polynomial_multiply_firstOrderFactor(fa, 1.0); }
            else { Polynomial_multiply_secondOrderFactor(fa, 1.0) }
            for i in 1..=fs.numberOfCoefficients - 2 { a[(n - i) as usize] = 0.5 * (fs.coefficients[i as usize] + fa.coefficients[i as usize]) }
            Ok(())
        },
    ).context(|| format!("{}: no LPC created from LineSpectralFrequencies.", messageName(me)))?;
    Ok(thee)
}

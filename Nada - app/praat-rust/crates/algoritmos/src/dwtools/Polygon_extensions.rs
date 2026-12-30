// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Polygon_extensions.cpp (David Weenink 1993-2023; Djmw). Sin los dibujos ni el recorte de un polígono por otro (Polygons_clip, Polygons_union), que no tiene orden de menú.
use crate::comun::*;
use crate::fon::*;
use crate::fon3::Polygon_create;
use praat_numeros::*;
use praat_objetos::clases::{Polygon, Sound};

pub const Polygon_INSIDE: i32 = -1;
pub const Polygon_OUTSIDE: i32 = 0;
pub const Polygon_EDGE: i32 = 3;
pub const Polygon_VERTEX: i32 = 5;

fn Polygon_area(me: &Polygon) -> f64 {
    let mut area = Largo::from(0.0);
    let mut j = me.numberOfPoints as usize - 1;
    for i in 0..me.numberOfPoints as usize { area += Largo::from((me.x[j] + me.x[i]) * (me.y[j] - me.y[i])); j = i }
    fabs((area * Largo::from(0.5)).f64())
}
/// (xmin, xmax, ymin, ymax)
pub fn Polygon_getExtrema(me: &Polygon) -> R<(f64, f64, f64, f64)> { Ok((NUMmin_e(&me.x)?, NUMmax_e(&me.x)?, NUMmin_e(&me.y)?, NUMmax_e(&me.y)?)) }
pub fn Polygon_createSimple(v: &[f64]) -> R<Polygon> {
    (|| {
        require(v.len() >= 6, || "There should be at least 3 points (= x,y pairs) in the Polygon".into())?;
        require(v.len() % 2 == 0, || "One value is missing.".into())?;
        let mut me = Polygon_create(v.len() as integer / 2);
        for (i, p) in v.chunks(2).enumerate() { me.x[i] = p[0]; me.y[i] = p[1] }
        Ok(me)
    })().context(|| "Polygon not created.".into())
}
pub fn Polygon_createFromRandomPoints(numberOfVertices: integer, xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> Polygon {
    let mut me = Polygon_create(numberOfVertices);
    for i in 0..numberOfVertices as usize { me.x[i] = NUMrandomUniform(xmin, xmax); me.y[i] = NUMrandomUniform(ymin, ymax) }
    me
}
pub fn Polygon_translate(me: &mut Polygon, xt: f64, yt: f64) { for x in &mut me.x { *x += xt } for y in &mut me.y { *y += yt } }
pub fn Polygon_rotate(me: &mut Polygon, alpha: f64, xc: f64, yc: f64) {
    let f = alpha * NUMpi / 180.0;
    let (cosa, sina) = (cos(f), sin(f));
    Polygon_translate(me, -xc, -yc);
    for (x, y) in me.x.iter_mut().zip(&mut me.y) { let (a, b) = (*x, *y); *x = fma(cosa, a, -(sina * b)); *y = fma(sina, a, cosa * b) }
    Polygon_translate(me, xc, yc);
}
pub fn Polygon_scale(me: &mut Polygon, xs: f64, ys: f64) { for x in &mut me.x { *x *= xs } for y in &mut me.y { *y *= ys } }
pub fn Polygon_reverseX(me: &mut Polygon) { for x in &mut me.x { *x *= -1.0 } }
pub fn Polygon_reverseY(me: &mut Polygon) { for y in &mut me.y { *y *= -1.0 } }
fn recorta(y: f64, ymin: f64, ymax: f64) -> f64 { if ymin >= ymax { y } else if y > ymax { ymax } else if y < ymin { ymin } else { y } }
fn haz(puntos: &[(f64, f64)]) -> Polygon { let mut p = Polygon_create(puntos.len() as integer); for (i, (x, y)) in puntos.iter().enumerate() { p.x[i] = *x; p.y[i] = *y } p }
pub fn Sound_to_Polygon(me: &Sound, channel: integer, mut tmin: f64, mut tmax: f64, ymin: f64, ymax: f64, level: f64) -> R<Polygon> {
    (|| {
        require(channel > 0 && channel <= me.ny, || "Channel does not exist.".into())?;
        Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
        if tmin < me.xmin { tmin = me.xmin }
        if tmax > me.xmax { tmax = me.xmax }
        require(tmin < me.xmax && tmax > me.xmin, || "Invalid domain.".into())?;
        let (i1, i2) = (Sampled_xToHighIndex(me, tmin)?, Sampled_xToLowIndex(me, tmax)?);
        let xmin = fma(-0.5, me.dx, me.x1);
        let xmax = fma(me.nx as f64, me.dx, xmin);
        if tmin < xmin { tmin = xmin }
        if tmax > xmax { tmax = xmax }
        let c = |y: f64| recorta(y, ymin, ymax);
        let valor = |t: f64| Vector_getValueAtX(me, t, channel, kVector_valueInterpolation::LINEAR);
        let mut v = vec![(tmin, c(level)), (tmin, c(valor(tmin)))];
        for i in i1..=i2 { v.push((Sampled_indexToX(me, i), c(me.z[(channel as usize, i as usize)]))) }
        v.push((tmax, c(valor(tmax))));
        v.push((tmax, c(level)));
        Ok(haz(&v))
    })().context(|| format!("{}:no Polygon created.", messageName(me)))
}
pub fn Sounds_to_Polygon_enclosed(me: &Sound, thee: &Sound, channel: integer, mut tmin: f64, mut tmax: f64, ymin: f64, ymax: f64) -> R<Polygon> {
    (|| {
        require(channel > 0 && channel <= me.ny && channel <= thee.ny, || "Invalid channel.".into())?;
        let (xmin1, xmin2) = (fma(-0.5, me.dx, me.x1), fma(-0.5, thee.dx, thee.x1));
        let xmin = if me.xmin > thee.xmin { xmin1 } else { xmin2 };
        let xmax = if me.xmax < thee.xmax { fma(me.nx as f64, me.dx, xmin1) } else { fma(thee.nx as f64, thee.dx, xmin2) };
        require(xmax > xmin, || "Domains should overlap.".into())?;
        if tmin >= tmax { tmin = xmin; tmax = xmax }
        if tmin < xmin { tmin = xmin }
        if tmax > xmax { tmax = xmax }
        require(tmin < xmax && tmax > xmin, || "Invalid domain.".into())?;
        let c = |y: f64| recorta(y, ymin, ymax);
        let valor = |s: &Sound, t: f64| Vector_getValueAtX(s, t, if s.ny == 1 { 1 } else { channel }, kVector_valueInterpolation::LINEAR);
        let muestra = |s: &Sound, i: integer| (Sampled_indexToX(s, i), c(s.z[(if s.ny == 1 { 1 } else { channel } as usize, i as usize)]));
        let mut v = vec![(tmin, c(valor(me, tmin)))];
        for i in Sampled_xToHighIndex(me, tmin)?..=Sampled_xToLowIndex(me, tmax)? { v.push(muestra(me, i)) }
        // Solo el primer valor interpolado se recorta, como en el original.
        v.push((tmax, valor(me, tmax)));
        v.push((tmax, valor(thee, tmax)));
        for i in (Sampled_xToHighIndex(thee, tmin)?..=Sampled_xToLowIndex(thee, tmax)?).rev() { v.push(muestra(thee, i)) }
        v.push((tmin, valor(thee, tmin)));
        Ok(haz(&v))
    })().context(|| format!("{}: no enclosed Polygon created.", messageName(me)))
}
/// ¿Están los puntos de istart a iend (circular) entre los dos extremos? Devuelve también los puntos de los extremos.
fn pointsInsideInterval(x: &[f64], istart: usize, iend: usize) -> (bool, usize, usize) {
    let (n, x) = (x.len(), |i: usize| x[i - 1]);
    let (mut imax, mut imin) = (istart, istart);
    for i in istart + 1..=if iend > istart { iend } else { iend + n } {
        let k = (i - 1) % n + 1;
        if x(k) > x(imax) { imax = k } else if x(k) < x(imin) { imin = k }
    }
    let (mut a, mut b) = if x(istart) > x(iend) { (imax, imin) } else { (imin, imax) };
    if x(istart) == x(a) && x(iend) == x(b) { a = istart; b = iend }
    (a == istart && b == iend, a, b)
}
pub fn Polygon_circularPermutation(me: &Polygon, nshift: integer) -> R<Polygon> {
    let mut thee = me.clone();
    for i in 0..me.numberOfPoints {
        let k = (i + 1 + nshift - 1) % me.numberOfPoints;
        // Un desplazamiento negativo grande escribe fuera del polígono en Praat.
        require(k >= 0, || "Shift out of range.".into())?;
        thee.x[k as usize] = me.x[i as usize];
        thee.y[k as usize] = me.y[i as usize];
    }
    Ok(thee)
}
fn copyNonCollinearities(p: &[(f64, f64)], thee: &mut Vec<(f64, f64)>, a: usize, b: usize) {
    let v: Vec<f64> = if p[a - 1].0 != p[b - 1].0 { p.iter().map(|q| q.0).collect() } else { p.iter().map(|q| q.1).collect() };
    let (dentro, ja, jb) = pointsInsideInterval(&v, a, b);
    if !dentro { if a != ja { thee.push(p[ja - 1]) } if b != jb { thee.push(p[jb - 1]) } }
    thee.push(p[b - 1]);
}
pub fn Polygon_simplify(me: &Polygon) -> R<Polygon> {
    let mut p: Vec<(f64, f64)> = vec![];
    for q in me.x.iter().copied().zip(me.y.iter().copied()) { if p.last() != Some(&q) { p.push(q) } }
    if p.last() == p.first() { p.pop(); }
    let np = p.len();
    require(np > 2, || "Not enough points left after doublet removal.".into()).context(|| format!("{}: not simplified.", messageName(me)))?;
    let plano = |a: usize, b: usize, c: usize| {
        let ((x1, y1), (x2, y2), (x3, y3)) = (p[a - 1], p[b - 1], p[c - 1]);
        fabs(fma(x3, y1 - y2, fma(x1, y2 - y3, x2 * (y3 - y1)))) < 1e-15
    };
    let mut thee = vec![];
    let mut collend = 2;
    let mut plana = plano(np, 1, 2);
    while plana && collend < np { collend += 1; plana = plano(collend - 2, collend - 1, collend) }
    collend -= 1;
    plana = plano(np - 1, np, 1);
    let mut collstart = np - 1;
    while plana && collstart > collend { collstart -= 1; plana = plano(collstart, collstart + 1, collstart + 2) }
    collstart += 1;
    if collend + np > collstart + 1 { copyNonCollinearities(&p, &mut thee, collstart, collend) } else { thee.push(p[0]) }
    let mut collinearity = false;
    let endpos = collstart - 1;
    for i in collend + 1..=endpos {
        if plano(i - 1, i, i % np + 1) {
            if !collinearity { collinearity = true; collstart = i - 1 }
            collend = i + 1;
            if i != endpos { continue }
        }
        if !collinearity { thee.push(p[i - 1]) } else { copyNonCollinearities(&p, &mut thee, collstart, collend); collinearity = false }
    }
    if !collinearity && collend != endpos + 1 { thee.push(p[endpos]) }
    require(thee.len() > 2, || "Not enough points left after collinear points removal.".into()).context(|| format!("{}: not simplified.", messageName(me)))?;
    Ok(haz(&thee))
}
pub fn Polygon_getLocationOfPoint(me: &Polygon, x0: f64, y0: f64, eps: f64) -> i32 {
    let (x, y, n) = (&me.x, &me.y, me.numberOfPoints as usize);
    if y[0] == y0 && x[0] == x0 { return Polygon_VERTEX }
    let mut nup = 0;
    for i in 0..n {
        let j = if i + 1 < n { i + 1 } else { 0 };
        if y[j] == y0 {
            if x[j] == x0 { return Polygon_VERTEX }
            if y[i] == y0 && (x[j] > x0) == (x[i] < x0) { return Polygon_EDGE }
        }
        if (y[i] < y0) != (y[j] < y0) {
            let cuenta = if y[j] > y[i] { 1 } else { -1 };
            if x[i] >= x0 && x[j] > x0 { nup += cuenta } else if x[i] >= x0 || x[j] > x0 {
                let a = fma(x[i] - x0, y[j] - y0, -((x[j] - x0) * (y[i] - y0)));
                if fabs(a) <= eps { return Polygon_EDGE }
                if (a > 0.0) == (y[j] > y[i]) { nup += cuenta }
            }
        }
    }
    if nup % 2 == 0 { Polygon_OUTSIDE } else { Polygon_INSIDE }
}
pub fn Polygon_convexHull(me: &Polygon) -> Polygon {
    if me.numberOfPoints <= 3 { return me.clone() }
    let (mut x, mut y) = (me.x.clone(), me.y.clone());
    NUMsortTogether(&mut x, &mut y);
    let gira = |h: &[usize], i: usize| { let (a, b) = (h[h.len() - 2], h[h.len() - 1]); fma(x[b] - x[a], y[i] - y[a], -((y[b] - y[a]) * (x[i] - x[a]))) > 0.0 };
    let mut hull: Vec<usize> = vec![];
    for i in 0..x.len() { while hull.len() >= 2 && !gira(&hull, i) { hull.pop(); } hull.push(i) }
    let t = hull.len() + 1;
    for i in (0..x.len() - 1).rev() { while hull.len() >= t && !gira(&hull, i) { hull.pop(); } hull.push(i) }
    haz(&hull.iter().map(|i| (x[*i], y[*i])).collect::<Vec<_>>())
}
pub fn Polygon_getAreaOfConvexHull(me: &Polygon) -> f64 { Polygon_area(&Polygon_convexHull(me)) }

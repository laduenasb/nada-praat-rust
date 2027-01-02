// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Polygon_extensions.cpp (David Weenink 1993-2023; Djmw). Sin los dibujos.
use crate::comun::*;
use crate::fon::*;
use crate::fon3::Polygon_create;
use praat_numeros::*;
use praat_objetos::clases::{Polygon, Sound};
use crate::dwsys::DoublyLinkedList::*;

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

// ---------------------------------------------------------------------------------------------------------------
// Recorte y unión de dos polígonos (Polygons_clip y Polygons_union no tienen orden de menú en Praat).

pub const INTERSECTION_OUTSIDE: i32 = 0;
pub const INTERSECTION_PROPER: i32 = 1;
pub const INTERSECTION_AT_EDGE: i32 = 2;
pub const INTERSECTION_AT_VERTEX: i32 = 3;
pub const INTERSECTION_COPLANAR: i32 = 4;

/// Devuelve la clase de cruce y, si lo hay, el punto (12 es del sujeto, 34 del que recorta).
fn get_collinearIntersectionPoint(x1: f64, x2: f64, x3: f64, x4: f64) -> (i32, f64) {
    let p3inb12 = (x1 < x3 && x3 <= x2) || (x1 > x3 && x3 >= x2);
    let p4inb12 = (x1 < x4 && x4 <= x2) || (x1 > x4 && x4 >= x2);
    let fuera = (INTERSECTION_OUTSIDE, 0.0);
    let vertice = |x: f64| (INTERSECTION_AT_VERTEX, x);
    let borde = |x: f64| (INTERSECTION_AT_EDGE, x);
    if x1 < x2 {
        if x3 < x4 {
            if x2 < x3 || x4 < x1 { fuera } else if p3inb12 { vertice(if p4inb12 { x4 } else { x2 }) } else if p4inb12 { vertice(x4) } else { borde(x2) }
        } else if x2 < x4 || x3 < x1 { fuera } else if p3inb12 || p4inb12 { vertice(x4) } else { borde(x2) }
    } else if x3 < x4 {
        if x1 < x3 || x4 < x2 { fuera } else if p3inb12 { vertice(if p4inb12 { x4 } else { x3 }) } else if p4inb12 { vertice(x4) } else { borde(x2) }
    } else if x1 < x4 || x3 < x2 { fuera } else if p3inb12 { vertice(x3) } else if p4inb12 { vertice(x4) } else { vertice(x3) }
}
/// (clase de cruce, mua, mub) de las rectas 12 y 34; si el cruce es degenerado solo cuenta la punta.
fn LineSegments_getIntersection([mut x1, y1, mut x2, y2, mut x3, y3, mut x4, y4]: [f64; 8], eps: f64) -> (i32, f64, f64) {
    let fuera = (INTERSECTION_OUTSIDE, 0.0, 0.0);
    if max(x1, x2) - min(x3, x4) < -eps || max(x3, x4) - min(x1, x2) < -eps { return fuera }
    if max(y1, y2) - min(y3, y4) < -eps || max(y3, y4) - min(y1, y2) < -eps { return fuera }
    let cruz = |a: f64, b: f64, c: f64, d: f64| fma(a, b, -(c * d));
    let cad = cruz(x3 - x1, y4 - y3, y3 - y1, x4 - x3);
    let cab = cruz(x3 - x1, y2 - y1, y3 - y1, x2 - x1);
    let bd = cruz(x2 - x1, y4 - y3, y2 - y1, x4 - x3);
    if fabs(bd) > eps {
        let (mut mua, mut mub) = (cad / bd, cab / bd);
        if mua <= eps || mua > 1.0 + eps || mub < eps || mub > 1.0 + eps { return fuera }
        if mua > eps && mua <= 1.0 - eps && mub >= eps && mub < 1.0 - eps { return (INTERSECTION_PROPER, mua, mub) }
        if fabs(mua - 1.0) < eps { mua = 1.0 }
        if fabs(mub - 1.0) < eps { mub = 1.0 }
        let clase = if mua == 1.0 { if mub == 1.0 { INTERSECTION_AT_VERTEX } else { INTERSECTION_AT_EDGE } } else { INTERSECTION_AT_VERTEX };
        (clase, mua, mub)
    } else {
        // paralelas o alineadas
        if fabs(cad) > eps && fabs(cab) > eps { return fuera }
        if x1 == x2 { x1 = y1; x2 = y2; x3 = y3; x4 = y4 }
        let (clase, xs) = get_collinearIntersectionPoint(x1, x2, x3, x4);
        if clase == INTERSECTION_OUTSIDE { return fuera }
        (clase + INTERSECTION_COPLANAR, fabs((xs - x1) / (x2 - x1)), fabs((xs - x3) / (x4 - x3)))
    }
}

/// `structVertex`: `neighbour` es el nodo gemelo en la otra lista.
#[derive(Clone, Default, Debug)]
struct Vertex { x: f64, y: f64, alpha: f64, neighbour: Option<usize>, poly_npoints: integer, id: integer, intersect: i32, entry: i32, processed: bool }
type V = Nodos<Vertex>;
fn compara_alpha(a: &Vertex, b: &Vertex) -> i32 { if a.alpha < b.alpha { -1 } else if a.alpha > b.alpha { 1 } else { 0 } }
fn nodo(x: Option<usize>) -> R<usize> { x.ok_or_else(|| MelderError("Polygon clipping ran off a list of vertices.".into())) }

fn Vertices_addCopyBack(nodos: &mut V, me: &mut DoublyLinkedList, n: usize) {
    let copia = nodos[n].data.clone();
    let k = DoublyLinkedNode_create(nodos, copia);
    DoublyLinkedList_addBack(nodos, me, k);
}
fn Polygon_to_Vertices(nodos: &mut V, me: &Polygon, close: bool) -> R<DoublyLinkedList> {
    let mut thee = DoublyLinkedList_create();
    for i in 0..me.numberOfPoints as usize {
        let k = DoublyLinkedNode_create(nodos, Vertex { x: me.x[i], y: me.y[i], ..Default::default() });
        DoublyLinkedList_addBack(nodos, &mut thee, k);
    }
    if close { let f = nodo(thee.front)?; Vertices_addCopyBack(nodos, &mut thee, f) }
    Ok(thee)
}
/// `Melder_debug == -1` (la orden Debug).
fn depurando() -> bool { praat_interprete::gsl_fdistinv::MELDER_DEBUG.get() == -1 }
fn escribe(s: String) { MelderInfo_writeLine(s.strip_suffix('\n').unwrap_or(&s)) }
/// Lo que Praat escribe en la ventana Info con `Melder_debug == -1`.
fn Vertices_print(nodos: &V, me: &DoublyLinkedList, thee: &DoublyLinkedList) -> String {
    let mut s = String::from("\n");
    for (lista, letra, salto) in [(me, "S", true), (thee, "C", false)] {
        let (mut n, mut simples) = (lista.front, 0);
        while let Some(k) = n {
            let v = &nodos[k].data;
            let (tipo, nt, itype, nt2) = if v.intersect == 0 { simples += 1; (letra, simples, "-".to_string(), 0) }
                else { ("I", v.id, v.intersect.to_string(), v.neighbour.map_or(0, |m| nodos[m].data.id)) };
            s += &format!("{tipo}{nt} I{itype}, ({}, {}), {}, E{}({nt2})\n", d(v.x), d(v.y), d(v.alpha), v.entry);
            n = nodos[k].next;
        }
        if salto { s += "\n" }
    }
    s
}
fn Vertices_sortIntersections(nodos: &mut V, me: &mut DoublyLinkedList) -> R<()> {
    let mut ni = me.front;
    let mut first = None;
    while ni != me.back {
        let k = nodo(ni)?;
        if nodos[k].data.intersect == 0 {
            if let Some(f) = first.take() { let p = nodo(nodos[k].prev)?; DoublyLinkedList_sortPart(nodos, me, f, p, compara_alpha) }
        } else if first.is_none() { first = Some(k) }
        ni = nodos[k].next;
    }
    if let Some(f) = first { let p = nodo(nodos[nodo(ni)?].prev)?; DoublyLinkedList_sortPart(nodos, me, f, p, compara_alpha) }
    Ok(())
}
fn Vertices_addIntersections(nodos: &mut V, me: &mut DoublyLinkedList, thee: &mut DoublyLinkedList) -> R<()> {
    (|| {
        let eps = 1e-15;
        let mut id = 0;
        require(me.numberOfNodes >= 4 && thee.numberOfNodes >= 4, || "We need at least three vertices.".into())?;
        let salta = |nodos: &V, mut n: usize| -> R<usize> { while nodos[n].data.intersect != 0 { n = nodo(nodos[n].next)? } Ok(n) };
        let mut ni = me.front;
        while ni != me.back {
            let mut k = nodo(ni)?;
            let siguiente = nodo(nodos[k].next)?;
            let (x1, y1, x2, y2) = (nodos[k].data.x, nodos[k].data.y, nodos[siguiente].data.x, nodos[siguiente].data.y);
            let mut nj = thee.front;
            while nj != thee.back {
                let mut j = nodo(nj)?;
                if nodos[j].data.intersect != 0 { break }
                let njn = salta(nodos, nodo(nodos[j].next)?)?;
                let (x3, y3, x4, y4) = (nodos[j].data.x, nodos[j].data.y, nodos[njn].data.x, nodos[njn].data.y);
                let (clase, mua, mub) = LineSegments_getIntersection([x1, y1, x2, y2, x3, y3, x4, y4], eps);
                if clase != INTERSECTION_OUTSIDE {
                    id += 1;
                    let ins = Vertex { x: fma(mua, x2 - x1, x1), y: fma(mua, y2 - y1, y1), alpha: mua, intersect: clase, id, ..Default::default() };
                    let inc = Vertex { alpha: mub, ..ins.clone() };
                    let ns = DoublyLinkedNode_create(nodos, ins);
                    let nc = DoublyLinkedNode_create(nodos, inc);
                    nodos[ns].data.neighbour = Some(nc);
                    nodos[nc].data.neighbour = Some(ns);
                    DoublyLinkedList_addAfter(nodos, me, k, ns);
                    DoublyLinkedList_addAfter(nodos, thee, j, nc);
                    k = ns;
                    ni = Some(k);
                    j = nc;
                }
                nj = Some(salta(nodos, nodo(nodos[j].next)?)?);
            }
            ni = nodos[k].next;
        }
        if depurando() { escribe(Vertices_print(nodos, me, thee)) }
        Vertices_sortIntersections(nodos, me)?;
        Vertices_sortIntersections(nodos, thee)?;
        if depurando() { escribe(Vertices_print(nodos, me, thee)) }
        Ok(())
    })().context(|| "Intersections not calculated.".into())
}

const Polygon_EN: i32 = 1;
const Polygon_EX: i32 = 2;
const Polygon_ENEX: i32 = 3;

fn Vertices_markEntryPoints(nodos: &mut V, me: &DoublyLinkedList, firstLocation: i32) -> R<()> {
    let mut entry = if firstLocation == Polygon_INSIDE { Polygon_EX } else if firstLocation == Polygon_OUTSIDE { Polygon_EN } else { Polygon_ENEX };
    // el primero y el último nunca son cruces
    let mut ni = nodos[nodo(me.front)?].next;
    while ni != me.back {
        let k = nodo(ni)?;
        if nodos[k].data.intersect != 0 {
            nodos[k].data.entry = entry;
            entry = if entry == Polygon_EN { Polygon_EX } else if entry == Polygon_EX { Polygon_EN } else { Polygon_ENEX };
        }
        ni = nodos[k].next;
    }
    Ok(())
}
fn Verticeses_connectClippingPathsUnion(nodos: &mut V, me: &DoublyLinkedList, thee: &DoublyLinkedList) -> R<DoublyLinkedList> {
    // el primer vértice de `me` fuera de `thee`, buscando el primer cruce de entrada
    let mut firstOutside = nodo(me.front)?;
    let mut firstOutsideSet = true;
    let mut ni = me.front;
    while let Some(k) = ni {
        if nodos[k].data.intersect == 0 {
            if !firstOutsideSet { firstOutside = k; break }
        } else if nodos[k].data.entry == Polygon_EN { break } else { firstOutsideSet = false }
        ni = nodos[k].next;
    }
    let mut him = DoublyLinkedList_create();
    let mut poly_npoints = 0;
    let mut current = Some(firstOutside);
    let (mut inside, mut forward) = (false, true);
    loop {
        let mut k = nodo(current)?;
        Vertices_addCopyBack(nodos, &mut him, k);
        poly_npoints += 1;
        if nodos[k].data.intersect != 0 {   // saltar al otro polígono
            k = nodo(nodos[k].data.neighbour)?;
            inside = !inside;
            forward = nodos[k].data.entry == Polygon_EX;
        }
        current = if forward { nodos[k].next.or(if inside { thee.front } else { me.front }) }
            else { nodos[k].prev.or(if inside { thee.back } else { me.back }) };
        if current == Some(firstOutside) || current.is_none() || poly_npoints >= me.numberOfNodes { break }
    }
    let f = nodo(him.front)?;
    nodos[f].data.poly_npoints = poly_npoints;
    Ok(him)
}
fn Verticeses_connectClippingPaths(nodos: &mut V, me: &DoublyLinkedList, thee: &DoublyLinkedList) -> R<DoublyLinkedList> {
    (|| {
        let mut him = DoublyLinkedList_create();
        let mut prevPoly = None;
        let mut poly_npoints = 0;
        // Con caminos que no se cierran Praat no termina.
        let mut presupuesto = 4 * (nodos.len() + 1) * (nodos.len() + 1);
        let mut ni = me.front;
        while let Some(i) = ni {
            ni = nodos[i].next;
            if nodos[i].data.intersect == 0 || nodos[i].data.processed { continue }
            let currentPoly = him.back;
            Vertices_addCopyBack(nodos, &mut him, i);
            poly_npoints += 1;
            if currentPoly.is_none() || currentPoly == him.front {   // vacía o con un solo nodo
                prevPoly = him.front;
            } else {
                let p = nodo(prevPoly)?;
                nodos[p].data.poly_npoints = poly_npoints;
                poly_npoints = 0;
                prevPoly = currentPoly;
            }
            let mut current = i;
            nodos[current].data.processed = true;
            let mut jumps = 0;
            loop {
                presupuesto -= 1;
                require(presupuesto > 0, || "Clipping paths do not close.".into())?;
                let entry = nodos[current].data.entry;
                if entry == Polygon_EN || entry == Polygon_EX {
                    let adelante = entry == Polygon_EN;
                    let paso = |nodos: &V, k: usize| if adelante { nodos[k].next } else { nodos[k].prev };
                    let mut c = paso(nodos, current);
                    while let Some(k) = c.filter(|k| nodos[*k].data.intersect == 0) {
                        Vertices_addCopyBack(nodos, &mut him, k);
                        poly_npoints += 1;
                        c = paso(nodos, k);
                    }
                    match c {
                        None => {
                            let lista = if jumps % 2 == 0 { me } else { thee };
                            let mut k = nodo(if adelante { lista.front } else { lista.back })?;
                            loop {
                                k = nodo(paso(nodos, k))?;
                                if nodos[k].data.intersect != 0 { break }
                                Vertices_addCopyBack(nodos, &mut him, k);
                                poly_npoints += 1;
                            }
                            Vertices_addCopyBack(nodos, &mut him, k);   // el cruce
                            poly_npoints += 1;
                            current = k;
                        }
                        Some(k) if k == i => break,
                        // Praat retrocede aquí un nodo
                        Some(k) => current = nodo(if adelante { nodos[k].prev } else { nodos[k].next })?,
                    }
                }
                nodos[current].data.processed = true;
                current = nodo(nodos[current].data.neighbour)?;
                jumps += 1;
                nodos[current].data.processed = true;
                if current == i { break }
            }
        }
        let p = nodo(prevPoly)?;
        nodos[p].data.poly_npoints = poly_npoints;
        Ok(him)
    })().context(|| "No clipping vertices created.".into())
}
fn Vertices_to_Polygon(nodos: &V, ni: &mut Option<usize>) -> R<Polygon> {
    (|| {
        let mut n = nodo(*ni)?;
        let nPoints = nodos[n].data.poly_npoints;
        require(nPoints != 0, || "No number info.".into())?;
        let mut thee = vec![(nodos[n].data.x, nodos[n].data.y)];
        let mut i = 1;
        let resto = loop {
            let Some(k) = nodos[n].next else { break None };
            n = k;
            if nodos[n].data.poly_npoints != 0 || i > nPoints { break Some(n) }
            i += 1;
            // Praat escribiría aquí fuera del polígono.
            require(i <= nPoints, || "Too many vertices for the polygon.".into())?;
            thee.push((nodos[n].data.x, nodos[n].data.y));
        };
        *ni = resto;
        let mut p = Polygon_create(nPoints);
        for (k, (x, y)) in thee.into_iter().enumerate() { p.x[k] = x; p.y[k] = y }
        Ok(p)
    })().context(|| "Polygon not created.".into())
}
fn Vertices_to_Polygons(nodos: &V, me: &DoublyLinkedList) -> R<Vec<Polygon>> {
    let mut thee = vec![];
    let mut node = me.front;
    loop {
        thee.push(Vertices_to_Polygon(nodos, &mut node).context(|| "No polygon collection created.".into())?);
        if node.is_none() { return Ok(thee) }
    }
}
fn Polygons_findClippings(me: &Polygon, use_myinterior: bool, thee: &Polygon, use_thyinterior: bool) -> R<Vec<Polygon>> {
    (|| {
        let mut nodos = V::new();
        let mut subject = Polygon_to_Vertices(&mut nodos, me, true)?;
        let ns = subject.numberOfNodes;
        let mut clip = Polygon_to_Vertices(&mut nodos, thee, true)?;
        let eps = 1e-15;
        Vertices_addIntersections(&mut nodos, &mut subject, &mut clip)?;
        let firstLocation = Polygon_getLocationOfPoint(thee, me.x[0], me.y[0], eps);
        // Sin cruces, Praat mete los polígonos en una colección que no ha creado y se cierra.
        require(subject.numberOfNodes != ns, || "The polygons do not intersect.".into())?;
        Vertices_markEntryPoints(&mut nodos, &subject, firstLocation)?;
        // Praat vuelve a marcar el sujeto, no el que recorta.
        let firstLocation = Polygon_getLocationOfPoint(me, thee.x[0], thee.y[0], eps);
        Vertices_markEntryPoints(&mut nodos, &subject, firstLocation)?;
        if depurando() {
            escribe(Vertices_print(&nodos, &subject, &clip));
            require(false, || "Bail out of Polygons_findClippings.".into())?;
        }
        let pgs = if !use_myinterior && !use_thyinterior { Verticeses_connectClippingPathsUnion(&mut nodos, &subject, &clip)? }
            else { Verticeses_connectClippingPaths(&mut nodos, &subject, &clip)? };
        Vertices_to_Polygons(&nodos, &pgs)
    })().context(|| format!("{}: no union Polygon created.", messageName(me)))
}
pub fn Polygons_clip(subject: &Polygon, clipper: &Polygon) -> R<Vec<Polygon>> {
    Polygons_findClippings(subject, true, clipper, true).context(|| format!("{}: no union created.", messageName(subject)))
}
pub fn Polygons_union(me: &Polygon, thee: &Polygon) -> R<Polygon> {
    (|| Ok(Polygons_findClippings(me, false, thee, false)?.swap_remove(0)))().context(|| format!("{}: no union created.", messageName(me)))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn puntos(p: &Polygon) -> Vec<(f64, f64)> { p.x.iter().copied().zip(p.y.iter().copied()).collect() }
    #[test]
    fn cruces_de_segmentos() {
        let c = |v| LineSegments_getIntersection(v, 1e-15);
        assert_eq!(c([0.0, 0.0, 2.0, 2.0, 0.0, 2.0, 2.0, 0.0]), (INTERSECTION_PROPER, 0.5, 0.5));
        assert_eq!(c([0.0, 0.0, 1.0, 0.0, 2.0, 0.0, 3.0, 0.0]).0, INTERSECTION_OUTSIDE);
        assert_eq!(c([0.0, 0.0, 2.0, 0.0, 1.0, 0.0, 3.0, 0.0]), (INTERSECTION_COPLANAR + INTERSECTION_AT_VERTEX, 1.0, 0.5));
        assert_eq!(c([0.0, 0.0, 1.0, 0.0, 1.0, -1.0, 1.0, 1.0]), (INTERSECTION_AT_EDGE, 1.0, 0.5));
        assert_eq!(get_collinearIntersectionPoint(3.0, 1.0, 4.0, 0.0), (INTERSECTION_AT_VERTEX, 4.0));
    }
    #[test]
    fn union_de_dos_cuadrados() {
        let a = haz(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]);
        let b = haz(&[(1.0, 1.0), (3.0, 1.0), (3.0, 3.0), (1.0, 3.0)]);
        let u = Polygons_union(&a, &b).unwrap();
        // Sacado a mano del C++: como marca dos veces el sujeto, la «unión» sale sin la parte propia del primero.
        assert_eq!(puntos(&u), [(2.0, 2.0), (1.0, 2.0), (1.0, 3.0), (3.0, 3.0), (3.0, 1.0), (2.0, 1.0)]);
        // sin cruces Praat se cierra: aquí es un error
        let lejos = haz(&[(5.0, 5.0), (6.0, 5.0), (6.0, 6.0)]);
        assert!(Polygons_union(&a, &lejos).is_err());
        assert!(Polygons_clip(&a, &lejos).is_err());
        // Sacado a mano del C++: sale un solo polígono que recorre ida y vuelta la parte propia del primero.
        let r = Polygons_clip(&a, &b).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(puntos(&r[0]), [(2.0, 1.0), (2.0, 0.0), (0.0, 0.0), (0.0, 2.0), (1.0, 2.0), (0.0, 2.0), (0.0, 0.0), (2.0, 0.0), (2.0, 1.0)]);
        // con Melder_debug -1 escribe los vértices y abandona
        praat_interprete::gsl_fdistinv::MELDER_DEBUG.set(-1);
        assert!(Polygons_clip(&a, &b).is_err());
        praat_interprete::gsl_fdistinv::MELDER_DEBUG.set(0);
        let mut n = V::new();
        let mut s = Polygon_to_Vertices(&mut n, &a, true).unwrap();
        let mut c = Polygon_to_Vertices(&mut n, &b, true).unwrap();
        Vertices_addIntersections(&mut n, &mut s, &mut c).unwrap();
        assert_eq!((s.numberOfNodes, c.numberOfNodes), (7, 7));
        println!("{}", Vertices_print(&n, &s, &c));
    }
}

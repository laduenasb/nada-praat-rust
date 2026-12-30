// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/DTW.cpp (David Weenink 1993-2023). Sin los dibujos.
use crate::comun::*;
use crate::dwtools::Polygon_extensions::*;
use crate::fon::*;
use crate::fon2::*;
use crate::fon3::*;
use praat_melder::progreso::{self, Progreso};
use praat_numeros::*;
use praat_objetos::clases::{DTW_Path, Matrix, Pitch, Polygon, RealTier, Spectrogram, DTW};

const UNREACHABLE: i64 = -1;
const FORBIDDEN: i64 = -2;
const START: i64 = 3;
pub const DTW_XANDY: i64 = 2;
pub const DTW_X: i64 = 4;
pub const DTW_Y: i64 = 6;
const BIG: f64 = 1e308;
const SLOPES: [f64; 5] = [BIG, BIG, 3.0, 2.0, 1.5];

fn enTier(t: &Option<Box<RealTier>>, x: f64) -> f64 { t.as_ref().map_or(undefined, |t| RealTier_getValueAtTime(t, x)) }
pub fn DTW_getYTimeFromXTime(me: &DTW, tx: f64) -> f64 { if tx > me.xmin && tx < me.xmax { enTier(&me.pathQuery.yfromx, tx) } else { tx } }
pub fn DTW_getXTimeFromYTime(me: &DTW, ty: f64) -> f64 { if ty > me.ymin && ty < me.ymax { enTier(&me.pathQuery.xfromy, ty) } else { ty } }
pub fn DTW_Path_recode(me: &mut DTW) -> R<()> {
    let s = messageName(me);
    (|| {
        let (mut nsc_x, mut nsc_y) = (me.path[0].x, me.path[0].y);
        let mut nd = 0;
        let (mut yDirection, mut xDirection) = (false, false);
        let (mut ixp, mut iyp) = (nsc_x - 1, nsc_y - 1);
        let mut t = vec![(0.0, 0.0); (me.nx + me.ny + 3) as usize];   // t[0] no se usa
        t[1] = (me.xmin, me.ymin);
        t[2] = (fma(nsc_x as f64 - 1.0 - 0.5, me.dx, me.x1), fma(nsc_y as f64 - 1.0 - 0.5, me.dy, me.y1));
        let mut nxy = 2;
        for j in 0..me.pathLength as usize {
            let (ix, iy) = (me.path[j].x, me.path[j].y);
            let xright = fma(ix as f64 - 1.0 + 0.5, me.dx, me.x1);
            let ytop = fma(iy as f64 - 1.0 + 0.5, me.dy, me.y1);
            if iy == iyp {
                xDirection = true;
                if yDirection { nsc_x = 1; yDirection = false }
                nsc_x += 1;
                if nsc_y > 1 || nd > 1 {
                    let f = (nsc_y as f64 - 1.0) / (nsc_x * nsc_y - 1) as f64;
                    let nx = nsc_x as f64;
                    let p = (fma(nx * me.dx, f, fma(-nx, me.dx, xright)), fma(me.dy, f, ytop - me.dy));
                    if nsc_x == 2 { nxy += 1 }
                    t[nxy - 1] = p;
                }
                nd = 0;
            } else if ix == ixp {
                yDirection = true;
                if xDirection { nsc_y = 1; xDirection = false }
                nsc_y += 1;
                if nsc_x > 1 || nd > 1 {
                    let f = (nsc_x as f64 - 1.0) / (nsc_x * nsc_y - 1) as f64;
                    let ny = nsc_y as f64;
                    let p = (fma(me.dx, f, xright - me.dx), fma(ny * me.dy, f, fma(-ny, me.dy, ytop)));
                    if nsc_y == 2 { nxy += 1 }
                    t[nxy - 1] = p;
                }
                nd = 0;
            } else if ix == ixp + 1 && iy == iyp + 1 {
                nd += 1;
                if nd == 1 { nxy += 1 }
                nsc_x = 1;
                nsc_y = 1;
            } else { return throw("The path goes back in time.") }
            t[nxy] = (xright, ytop);
            ixp = ix;
            iyp = iy;
        }
        if me.xmax > t[nxy].0 || me.ymax > t[nxy].1 { nxy += 1; t[nxy] = (me.xmax, me.ymax) }
        me.pathQuery.nxy = nxy as i64;
        let (mut y, mut x) = (RealTier_create(me.xmin, me.xmax), RealTier_create(me.ymin, me.ymax));
        for (a, b) in &t[1..=nxy] { RealTier_addPoint(&mut y, *a, *b); RealTier_addPoint(&mut x, *b, *a) }
        me.pathQuery.yfromx = Some(Box::new(y));
        me.pathQuery.xfromy = Some(Box::new(x));
        Ok(())
    })().context(|| format!("{s}: not recoded."))
}
pub fn DTW_pathRemoveRedundantNodes(me: &mut DTW) {
    let p = &mut me.path;
    let igual = |a: &DTW_Path, b: &DTW_Path| a.y == b.y || a.x == b.x;
    let (mut i, mut skip) = (0, 0);
    for j in 1..me.pathLength as usize {
        if igual(&p[j], &p[i]) { skip += 1 } else {
            if skip > 0 { i += 1; p[i] = p[j - 1].clone() }
            skip = 0;
            if igual(&p[j], &p[i]) { skip += 1 } else { i += 1; p[i] = p[j].clone() }
        }
    }
    if skip > 0 { i += 1; p[i] = p[me.pathLength as usize - 1].clone() }
    p.truncate(i + 1);
    me.pathLength = i as i64 + 1;
}
/// Las x del DTW son el segundo objeto (los candidatos) y las y, el primero (el modelo).
pub fn DTW_create(tminp: f64, tmaxp: f64, ntp: integer, dtp: f64, t1p: f64, tminc: f64, tmaxc: f64, ntc: integer, dtc: f64, t1c: f64) -> DTW {
    let mut me = DTW::default();
    Matrix_init(&mut me, tminc, tmaxc, ntc, dtc, t1c, tminp, tmaxp, ntp, dtp, t1p);
    // Praat reserva nx + ny - 1 puntos; aquí `path` tiene siempre pathLength elementos.
    me.pathQuery.ny = ntp;
    me.pathQuery.nx = ntc;
    me.pathQuery.nxy = 2 * ntp.max(ntc) + 2;
    me.pathQuery.xfromy = Some(Box::default());
    me.pathQuery.yfromx = Some(Box::default());
    (me.wx, me.wy, me.wd) = (1.0, 1.0, 2.0);
    me
}
pub fn DTW_setWeights(me: &mut DTW, wx: f64, wy: f64, wd: f64) { (me.wx, me.wy, me.wd) = (wx, wy, wd) }
/// Como en el original, no se recalculan pathQuery ni la distancia.
pub fn DTW_swapAxes(me: &DTW) -> DTW {
    let mut thee = DTW_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1);
    for i in 1..=me.ny as usize { for j in 1..=me.nx as usize { thee.z[(j, i)] = me.z[(i, j)] } }
    thee.pathLength = me.pathLength;
    thee.path = me.path.iter().map(|p| DTW_Path { x: p.y, y: p.x }).collect();
    thee
}
pub fn DTW_getPathY(me: &DTW, tx: f64) -> R<f64> {
    if tx < me.xmin { return Ok(me.ymin - (me.xmin - tx)) }
    if tx > me.xmax { return Ok(me.ymax + (tx - me.xmax)) }
    let p = |i: integer| &me.path[i as usize - 1];
    let ix = (ifloor((tx - me.x1) / me.dx)? + 1).max(1).min(me.nx);
    let mut i = ix + p(1).x - 1;
    while i <= me.pathLength && p(i).x != ix { i += 1 }
    if i > me.pathLength { return Ok(undefined) }
    let iy = p(i).y;
    let mut ileft = i - 1;
    while ileft >= 1 && p(ileft).y == iy { ileft -= 1 }
    ileft += 1;
    if ileft == 1 && ix > 1 && p(ileft).y > 1 { ileft += 1 }
    let mut iright = i + 1;
    while iright <= me.pathLength && p(iright).y == iy { iright += 1 }
    iright -= 1;
    if iright == me.pathLength && ix < me.nx && p(iright).y < me.ny { iright -= 1 }
    let nxx = iright - ileft + 1;
    let (mut ibottom, mut itop) = (i, i);
    if nxx == 1 {
        ibottom -= 1;
        while ibottom >= 1 && p(ibottom).x == ix { ibottom -= 1 }
        ibottom += 1;
        itop += 1;
        while itop <= 1 && p(itop).x == ix { itop -= 1 }
        itop += 1;
    }
    let boxx = nxx as f64 * me.dx;
    let boxy = (itop - ibottom + 1) as f64 * me.dy;
    Ok(if ix == me.nx {
        let boxx = me.xmax - (fma((ix - 1) as f64, me.dx, me.x1) - me.dx / 2.0);
        let boxy = me.ymax - (fma((iy - 1) as f64, me.dy, me.y1) - me.dy / 2.0);
        me.ymax - (boxy - (boxx - (me.xmax - tx)) * boxy / boxx)
    } else if ix == 1 {
        let boxx = me.x1 + me.dx / 2.0 - me.xmin;
        let boxy = fma((itop - 1) as f64, me.dy, me.y1) + me.dy / 2.0 - me.ymin;
        (tx - me.xmin) * boxy / boxx + me.ymin
    } else {
        let ty0 = (tx - (fma(p(ileft).x as f64 - 1.0, me.dx, me.x1) - me.dx / 2.0)) * boxy / boxx;
        fma(p(ibottom).y as f64 - 1.0, me.dy, me.y1) - me.dy / 2.0 + ty0
    })
}
pub fn DTW_getMaximumConsecutiveSteps(me: &DTW, direction: i64) -> integer {
    let (mut nglobal, mut nlocal) = (1, 1);
    let n = me.pathLength as usize;
    for i in 1..n {
        let (a, b) = (&me.path[i], &me.path[i - 1]);
        let local = if a.y == b.y { DTW_X } else if a.x == b.x { DTW_Y } else { DTW_XANDY };
        if local == direction { nlocal += 1 }
        if direction != local || i == n - 1 { nglobal = nglobal.max(nlocal); nlocal = 1 }
    }
    nglobal
}
pub fn DTW_to_Matrix_distances(me: &DTW) -> Matrix {
    let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1);
    thee.z = me.z.clone();
    thee
}
pub fn Matrices_to_DTW(me: &Matrix, thee: &Matrix, matchStart: bool, matchEnd: bool, slope: integer, metric: f64) -> R<DTW> {
    (|| {
        require(thee.ny == me.ny, || "Column sizes should be equal.".into())?;
        let mut him = DTW_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, thee.xmin, thee.xmax, thee.nx, thee.dx, thee.x1);
        let _progreso = Progreso::nuevo("Matrices to DTW: Calculate distances...")?;
        for i in 1..=me.nx as usize {
            for j in 1..=thee.nx as usize {
                let dif = |k: usize| fabs(me.z[(k, i)] - thee.z[(k, j)]);
                let (mut dmax, mut d) = (0.0, 0.0);
                for k in 1..=me.ny as usize { if dif(k) > dmax { dmax = dif(k) } }
                if dmax > 0.0 { for k in 1..=me.ny as usize { d += pow(dif(k) / dmax, metric) } }
                d = dmax * pow(d, 1.0 / metric);
                him.z[(i, j)] = d / me.ny as f64;
            }
            if i % 10 == 1 {
                progreso::avisa(0.999 * i as f64 / me.nx as f64,
                    &format!("Calculate distances: column {i} from {}.", me.nx))?;
            }
        }
        DTW_findPath(&mut him, matchStart, matchEnd, slope)?;
        Ok(him)
    })().context(|| "DTW not created from matrices.".into())
}
pub fn Spectrograms_to_DTW(me: &Spectrogram, thee: &Spectrogram, matchStart: bool, matchEnd: bool, slope: integer, metric: f64) -> R<DTW> {
    (|| {
        require(me.xmin == thee.xmin && me.ymax == thee.ymax && me.ny == thee.ny, || "The number of frequencies and/or frequency ranges should be equal.".into())?;
        let db = |x: &Spectrogram| { let mut m = Matrix_create(x.xmin, x.xmax, x.nx, x.dx, x.x1, x.ymin, x.ymax, x.ny, x.dy, x.y1); for (a, b) in m.z.cells.iter_mut().zip(&x.z.cells) { *a = 10.0 * log10(*b) } m };
        Matrices_to_DTW(&db(me), &db(thee), matchStart, matchEnd, slope, metric)
    })().context(|| "DTW not created from Spectrograms.".into())
}
fn dePitch(me: &Pitch, thee: &Pitch, vuv_costs: f64, time_weight: f64, matchStart: bool, matchEnd: bool, slope: integer, sgc: bool) -> R<DTW> {
    (|| {
        require(vuv_costs >= 0.0, || "Voiced-unvoiced costs should not be negative.".into())?;
        require(time_weight >= 0.0, || "Time costs weight should not be negative.".into())?;
        let hay = |p: &Pitch| (1..=p.nx).any(|i| isdefined(Pitch_getValueInFrame(p, i)));
        if sgc { require(hay(me) && hay(thee), || "No voiced frames.".into())? }
        let mut him = DTW_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, thee.xmin, thee.xmax, thee.nx, thee.dx, thee.x1);
        let px: Vec<f64> = (1..=thee.nx).map(|j| Pitch_semitonos_100(thee, j)).collect();
        for i in 1..=me.nx {
            let py = Pitch_semitonos_100(me, i);
            let t1 = Sampled_indexToX(me, i);
            for j in 1..=thee.nx {
                let dt = fabs(t1 - Sampled_indexToX(thee, j));
                let x = px[j as usize - 1];
                let df = match (isundef(py), isundef(x)) { (true, true) => 0.0, (false, false) => fabs(py - x), _ => vuv_costs };
                him.z[(i as usize, j as usize)] = sqrt(fma(df, df, time_weight * dt * dt));
            }
        }
        DTW_findPath(&mut him, matchStart, matchEnd, slope)?;
        Ok(him)
    })().context(|| "DTW not created from Pitches.".into())
}
pub fn Pitches_to_DTW_sgc(me: &Pitch, thee: &Pitch, vuv_costs: f64, time_weight: f64, matchStart: bool, matchEnd: bool, slope: integer) -> R<DTW> { dePitch(me, thee, vuv_costs, time_weight, matchStart, matchEnd, slope, true) }
pub fn Pitches_to_DTW(me: &Pitch, thee: &Pitch, vuv_costs: f64, time_weight: f64, matchStart: bool, matchEnd: bool, slope: integer) -> R<DTW> { dePitch(me, thee, vuv_costs, time_weight, matchStart, matchEnd, slope, false) }
pub fn DTW_Matrix_replace(me: &mut DTW, thee: &Matrix) -> R<()> {
    (|| {
        require(me.xmin == thee.xmin && me.xmax == thee.xmax && me.ymin == thee.ymin && me.ymax == thee.ymax, || "The X and Y domains of the matrix and the DTW must be equal.".into())?;
        require(me.nx == thee.nx && me.dx == thee.dx && me.ny == thee.ny && me.dy == thee.dy, || "The sampling of the matrix and the DTW should be equal.".into())?;
        // Praat comprueba el mínimo del DTW, no el de la matriz nueva
        require(me.z.cells.iter().copied().fold(f64::INFINITY, f64::min) >= 0.0, || "Distances should not be negative.".into())
    })().context(|| format!("{}: distances not replaced.", messageName(me)))?;
    me.z = thee.z.clone();
    Ok(())
}
/// matchStart y matchEnd no se usan en el original.
pub fn DTW_findPath(me: &mut DTW, _matchStart: bool, _matchEnd: bool, slope: integer) -> R<()> {
    let s = messageName(me);
    (|| { let p = DTW_to_Polygon(me, 0.0, slope)?; DTW_Polygon_findPathInside(me, &p, slope).map(|_| ()) })().context(|| format!("{s}: cannot find path."))
}
pub fn DTW_to_Matrix_cumulativeDistances(me: &mut DTW, sakoeChibaBand: f64, slope: integer) -> R<Matrix> {
    let s = messageName(me);
    DTW_findPath_bandAndSlope(me, sakoeChibaBand, slope).context(|| format!("{s}: cumulative costs matrix not created."))
}
fn DTW_checkSlopeConstraints(me: &DTW, band: f64, slope: integer) -> R<()> {
    (|| {
        let mut dtw_slope = (me.ymax - me.ymin - band) / (me.xmax - me.xmin - band);
        require(slope > 0 && slope < 5, || "Invalid slope constraint.".into())?;
        require(!(dtw_slope == 0.0 && slope != 1), || "Band too wide.".into())?;
        if dtw_slope < 1.0 { dtw_slope = 1.0 / dtw_slope }
        require(dtw_slope <= SLOPES[slope as usize], || format!("There is a conflict between the chosen slope constraint and the relative duration. The duration ratio of the longest and the shortest object is {}. This implies that the largest slope in the constraint must have a value greater than or equal to this ratio.", d(dtw_slope)))
    })().context(|| "Slope constraints cannot be met.".into())
}
type Psi = Vec<Vec<i64>>;   // psi [fila] [columna], desde 1
fn DTW_Polygon_setUnreachableParts(me: &DTW, thee: &Polygon, psi: &mut Psi) -> R<()> {
    (|| {
        let eps = me.dx / 100.0;
        let dtw_slope = (me.ymax - me.ymin) / (me.xmax - me.xmin);
        let (xmin, xmax, ymin, ymax) = Polygon_getExtrema(thee)?;
        require(!(xmax <= me.xmin || xmin >= me.xmax || ymax <= me.ymin || ymin >= me.ymax), || "DTW and Polygon don't overlap.".into())?;
        let fuera = |ix: integer, iy: integer| Polygon_getLocationOfPoint(thee, fma((ix - 1) as f64, me.dx, me.x1), fma((iy - 1) as f64, me.dy, me.y1), eps) == Polygon_OUTSIDE;
        for ix in 1..=me.nx {
            let iystart = ifloor(dtw_slope * ix as f64 * (me.dx / me.dy))? + 1;
            if let Some(iy) = (iystart + 1..=me.ny).find(|iy| fuera(ix, *iy)) { for k in iy..=me.ny { psi[k as usize][ix as usize] = UNREACHABLE } }
        }
        for ix in 2..=me.nx {
            let iystart = ifloor(dtw_slope * ix as f64 * (me.dx / me.dy))?.min(me.ny);
            if let Some(iy) = (1..iystart).rev().find(|iy| fuera(ix, *iy)) { for k in 1..=iy { psi[k as usize][ix as usize] = UNREACHABLE } }
        }
        Ok(())
    })().context(|| format!("{} cannot set unreachable parts.", messageName(me)))
}
fn getIntersectionPoint(x1: f64, y1: f64, x2: f64, y2: f64, a: f64) -> (f64, f64) {
    let x3 = (fma(a, x1, y2 - y1) - x2 / a) / (a - 1.0 / a);
    (x3, fma(-a, x1, fma(a, x3, y1)))
}
pub fn DTW_to_Polygon(me: &DTW, mut band: f64, mut slope: integer) -> R<Polygon> {
    if let Err(e) = DTW_checkSlopeConstraints(me, band, slope) {
        (band, slope) = (0.0, 1);   // DTW_relaxConstraints
        eprintln!("Error: {}\n", e.to_string().trim_end());   // Melder_flushError: Praat lo dice y sigue
    }
    let (x1, x2, y1, y2) = (me.xmin, me.xmax, me.ymin, me.ymax);
    let corte = |xa: f64, ya: f64, xb: f64, yb: f64, a: f64| {
        let (mut x, mut y) = getIntersectionPoint(xa, ya, xb, yb, a);
        if x < x1 { x = x1 } if x > x2 { x = x2 } if y < y1 { y = y1 } if y > y2 { y = y2 }
        (x, y)
    };
    let a = SLOPES[slope as usize];
    let v = if band <= 0.0 {
        if slope == 1 { vec![(x1, y1), (x1, y2), (x2, y2), (x2, y1)] } else { vec![(x1, y1), corte(x1, y1, x2, y2, a), (x2, y2), corte(x1, y1, x2, y2, 1.0 / a)] }
    } else if slope == 1 { vec![(x1, y1), (x1, y1 + band), (x2 - band, y2), (x2, y2), (x2, y2 - band), (x1 + band, y1)] } else {
        vec![(x1, y1), (x1, y1 + band), corte(x1, y1 + band, x2 - band, y2, a), (x2 - band, y2), (x2, y2), (x2, y2 - band), corte(x1 + band, y1, x2, y2 - band, 1.0 / a), (x1 + band, y1)]
    };
    let mut thee = Polygon_create(v.len() as integer);
    for (i, p) in v.iter().enumerate() { (thee.x[i], thee.y[i]) = *p }
    Ok(thee)
}
pub fn DTW_Polygon_to_Matrix_cumulativeDistances(me: &mut DTW, thee: &Polygon, localSlope: integer) -> R<Matrix> {
    let s = messageName(me);
    DTW_Polygon_findPathInside(me, thee, localSlope).context(|| format!("{s}: cumulative costs matrix not created from DTW and Polygon."))
}
/// Devuelve también las distancias acumuladas.
pub fn DTW_findPath_bandAndSlope(me: &mut DTW, sakoeChibaBand: f64, localSlope: integer) -> R<Matrix> {
    let s = messageName(me);
    (|| { let p = DTW_to_Polygon(me, sakoeChibaBand, localSlope)?; DTW_Polygon_findPathInside(me, &p, localSlope) })().context(|| format!("{s} cannot determine the path."))
}
/// Devuelve las distancias acumuladas. Con menos cuadros que los del comienzo libre, Praat escribe fuera de la matriz; aquí se recorta.
pub fn DTW_Polygon_findPathInside(me: &mut DTW, thee: &Polygon, localSlope: integer) -> R<Matrix> {
    let s = messageName(me);
    (|| {
        let (nx, ny) = (me.nx as usize, me.ny as usize);
        require(localSlope > 0 && localSlope < 5, || format!("Local slope parameter {localSlope} not supported."))?;
        let z = me.z.clone();
        let mut delta = z.clone();
        let mut psi: Psi = vec![vec![0; nx + 1]; ny + 1];
        for j in 1..=nx { psi[1][j] = UNREACHABLE }
        for f in &mut psi[1..] { f[1] = UNREACHABLE }
        let hasta = if localSlope != 1 { SLOPES[localSlope as usize].floor() as usize + 1 } else { nx.min(ny) / 10 };
        for iy in 2..=hasta.min(ny) { psi[iy][1] = if localSlope != 1 { delta[(iy, 1)] = delta[(iy - 1, 1)] + z[(iy, 1)]; DTW_Y } else { START } }
        for ix in 2..=hasta.min(nx) { psi[1][ix] = if localSlope != 1 { delta[(1, ix)] = delta[(1, ix - 1)] + z[(1, ix)]; DTW_X } else { START } }
        DTW_Polygon_setUnreachableParts(me, thee, &mut psi)?;
        let _progreso = Progreso::nuevo("DTW & Polygon: Find path...")?;
        for j in 2..=nx {
            for i in 2..=ny {
                let ok = |y: usize, x: usize| psi[y][x] != UNREACHABLE && psi[y][x] != FORBIDDEN;
                if !ok(i, j) { continue }
                let c = z[(i, j)];
                let (mut gmin, mut dir) = if ok(i - 1, j - 1) { (delta[(i - 1, j - 1)] + 2.0 * c, DTW_XANDY) } else if ok(i, j - 1) { (delta[(i, j - 1)] + c, DTW_X) } else if ok(i - 1, j) { (delta[(i - 1, j)] + c, DTW_Y) } else { continue };
                let mut prueba = |g: f64, k: i64| if g < gmin { gmin = g; dir = k };
                match localSlope {
                    1 => {
                        if ok(i, j - 1) { prueba(delta[(i, j - 1)] + c, DTW_X) }
                        if ok(i - 1, j) { prueba(delta[(i - 1, j)] + c, DTW_Y) }
                    }
                    2 | 3 => {
                        if localSlope == 2 && j >= 4 && ok(i - 1, j - 3) && psi[i][j - 1] == DTW_X && psi[i][j - 2] == DTW_XANDY { prueba(delta[(i - 1, j - 3)] + 2.0 * z[(i, j - 2)] + z[(i, j - 1)] + c, DTW_X) }
                        if j >= 3 && ok(i - 1, j - 2) && psi[i][j - 1] == DTW_XANDY { prueba(delta[(i - 1, j - 2)] + 2.0 * z[(i, j - 1)] + c, DTW_X) }
                        if i >= 3 && ok(i - 2, j - 1) && psi[i - 1][j] == DTW_XANDY { prueba(delta[(i - 2, j - 1)] + 2.0 * z[(i - 1, j)] + c, DTW_Y) }
                        if localSlope == 2 && i >= 4 && ok(i - 3, j - 1) && psi[i - 1][j] == DTW_Y && psi[i - 2][j] == DTW_XANDY { prueba(delta[(i - 3, j - 1)] + 2.0 * z[(i - 2, j)] + z[(i - 1, j)] + c, DTW_Y) }
                    }
                    _ => {
                        if i >= 3 && j >= 4 && ok(i - 2, j - 3) && psi[i][j - 1] == DTW_XANDY && psi[i - 1][j - 2] == DTW_XANDY { prueba(delta[(i - 2, j - 3)] + 2.0 * z[(i - 1, j - 2)] + 2.0 * z[(i, j - 1)] + c, DTW_X) }
                        if i >= 4 && j >= 3 && ok(i - 3, j - 2) && psi[i - 1][j] == DTW_XANDY && psi[i - 2][j - 1] == DTW_XANDY { prueba(delta[(i - 3, j - 2)] + 2.0 * z[(i - 2, j - 1)] + 2.0 * z[(i - 1, j)] + c, DTW_Y) }
                    }
                }
                psi[i][j] = dir;
                delta[(i, j)] = gmin;
            }
            if j % 10 == 2 {
                progreso::avisa(0.999 * j as f64 / nx as f64,
                    &format!("Calculate time warp: frame {j} from {nx}."))?;
            }
        }
        let mut iy = ny;
        let mut minimum = delta[(iy, nx)];
        for i in (1..ny).rev() {
            if psi[i][nx] == UNREACHABLE || psi[i][nx] == FORBIDDEN { break }
            if delta[(i, nx)] < minimum { iy = i; minimum = delta[(i, nx)] }
        }
        let mut pathIndex = nx + ny - 1;
        me.weightedDistance = minimum / (nx + ny) as f64;
        me.path.resize(pathIndex, DTW_Path::default());
        me.path[pathIndex - 1] = DTW_Path { x: nx as i64, y: iy as i64 };
        let mut ix = nx;
        while ix > 1 {
            match psi[iy][ix] { DTW_XANDY => { ix -= 1; iy -= 1 } DTW_X => ix -= 1, DTW_Y => iy -= 1, START => break, _ => {} }
            if pathIndex < 2 || iy < 1 { break }
            pathIndex -= 1;
            me.path[pathIndex - 1] = DTW_Path { x: ix as i64, y: iy as i64 };
        }
        me.path.drain(..pathIndex - 1);
        me.pathLength = me.path.len() as i64;
        DTW_Path_recode(me)?;
        let mut him = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1);
        him.z = delta;
        Ok(him)
    })().context(|| format!("{s}: cannot find path."))
}

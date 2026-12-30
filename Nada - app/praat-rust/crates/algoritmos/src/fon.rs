// SPDX-License-Identifier: GPL-3.0-or-later
//! Piezas de fon/ que necesitan los algoritmos: Function.cpp, Sampled.cpp/.h, Matrix.cpp, Vector.cpp y Sound.cpp
//! (Paul Boersma 1992-2026; Sound_extensions.cpp, David Weenink). Solo lo que hace falta aquí; las órdenes de fon van en otro crate.
use crate::comun::*;
use crate::opciones;
use praat_numeros::*;
use praat_objetos::clases::*;

opciones!(kVector_valueInterpolation, LINEAR, 0 NEAREST "nearest", 1 LINEAR "linear", 2 CUBIC "cubic", 3 SINC70 "sinc70", 4 SINC700 "sinc700");
opciones!(kVector_peakInterpolation, PARABOLIC, 0 NONE "none", 1 PARABOLIC "parabolic", 2 CUBIC "cubic", 3 SINC70 "sinc70", 4 SINC700 "sinc700");
opciones!(kSound_windowShape, RECTANGULAR, 0 RECTANGULAR "rectangular", 1 TRIANGULAR "triangular", 2 PARABOLIC "parabolic", 3 HANNING "Hanning", 4 HAMMING "Hamming",
    5 GAUSSIAN_1 "Gaussian1", 6 GAUSSIAN_2 "Gaussian2", 7 GAUSSIAN_3 "Gaussian3", 8 GAUSSIAN_4 "Gaussian4", 9 GAUSSIAN_5 "Gaussian5", 10 KAISER_1 "Kaiser1", 11 KAISER_2 "Kaiser2");

// ---- Function.cpp
pub fn Function_unidirectionalAutowindow(me: &Function, xmin: &mut f64, xmax: &mut f64) { if *xmin >= *xmax { *xmin = me.xmin; *xmax = me.xmax; } }
pub fn Function_bidirectionalAutowindow(me: &Function, x1: &mut f64, x2: &mut f64) { if *x1 == *x2 { *x1 = me.xmin; *x2 = me.xmax; } }
pub fn Function_intersectRangeWithDomain(me: &Function, x1: &mut f64, x2: &mut f64) -> bool {
    if *x1 == *x2 { return false }
    if *x1 < *x2 {
        if *x1 < me.xmin { *x1 = me.xmin }
        if *x2 > me.xmax { *x2 = me.xmax }
        *x2 > *x1
    } else {
        if *x2 < me.xmin { *x2 = me.xmin }
        if *x1 > me.xmax { *x1 = me.xmax }
        *x1 > *x2
    }
}
// ---- Sampled
#[inline] pub fn Sampled_indexToX(me: &Sampled, i: integer) -> f64 { fma((i - 1) as f64, me.dx, me.x1) }
#[inline] pub fn Sampled_xToIndex(me: &Sampled, x: f64) -> f64 { (x - me.x1) / me.dx + 1.0 }
pub fn Sampled_xToLowIndex(me: &Sampled, x: f64) -> R<integer> { ifloor((x - me.x1) / me.dx + 1.0) }
pub fn Sampled_xToHighIndex(me: &Sampled, x: f64) -> R<integer> { iceiling((x - me.x1) / me.dx + 1.0) }
pub fn Sampled_xToNearestIndex(me: &Sampled, x: f64) -> R<integer> { iround((x - me.x1) / me.dx + 1.0) }
/// Devuelve (número, ixmin, ixmax).
pub fn Sampled_getWindowSamples(me: &Sampled, xmin: f64, xmax: f64) -> (integer, integer, integer) {
    let ixmin_real = 1.0 + ((xmin - me.x1) / me.dx).ceil();
    let ixmax_real = 1.0 + ((xmax - me.x1) / me.dx).floor();
    let ixmin = if ixmin_real < 1.0 { 1 } else { ixmin_real as integer };
    let ixmax = if ixmax_real > me.nx as f64 { me.nx } else { ixmax_real as integer };
    (if ixmin > ixmax { 0 } else { ixmax - ixmin + 1 }, ixmin, ixmax)
}
pub fn Sampled_init(me: &mut Sampled, xmin: f64, xmax: f64, nx: integer, dx: f64, x1: f64) { me.xmin = xmin; me.xmax = xmax; me.nx = nx; me.dx = dx; me.x1 = x1; }
/// Devuelve (número de cuadros, primer tiempo).
pub fn Sampled_shortTermAnalysis(me: &Sampled, nombre: &str, windowDuration: f64, timeStep: f64) -> R<(integer, f64)> {
    let myDuration = me.dx * me.nx as f64;
    if windowDuration > myDuration { return throw(format!("{nombre}: shorter than window length.")) }
    let numberOfFrames = ifloor((myDuration - windowDuration) / timeStep)? + 1;
    let ourMidTime = fma(0.5, myDuration, fma(-0.5, me.dx, me.x1));
    let thyDuration = numberOfFrames as f64 * timeStep;
    Ok((numberOfFrames, fma(0.5, timeStep, fma(-0.5, thyDuration, ourMidTime))))
}
pub fn Sampled_listAllXValues(me: &Sampled) -> VEC { (1..=me.nx).map(|i| Sampled_indexToX(me, i)).collect() }
pub fn Sampleds_requireEqualDomains(me: &Sampled, n1: &str, thee: &Sampled, n2: &str) -> R<()> {
    require(me.xmin == thee.xmin && me.xmax == thee.xmax, || format!("The domains of {n1} and {n2} should be equal."))
}
pub fn Sampleds_requireEqualDomainsAndSampling(me: &Sampled, n1: &str, thee: &Sampled, n2: &str) -> R<()> {
    Sampleds_requireEqualDomains(me, n1, thee, n2)?;
    require(me.x1 == thee.x1 && me.nx == thee.nx && me.dx == thee.dx, || format!("The sampling of {n1} and {n2} should be equal."))
}
/// Sampled_getMean y Sampled_getStandardDeviation: `valor` hace de v_getValueAtSample.
struct SumaRango { sum: Largo, rango: Largo }
fn suma_y_rango(me: &Sampled, mut xmin: f64, mut xmax: f64, valor: &dyn Fn(integer) -> f64, media: Option<f64>, interpolate: bool) -> R<(f64, f64)> {
    let mut a = SumaRango { sum: 0.0.into(), rango: 0.0.into() };
    // en la versión de los cuadrados cada valor pasa antes por (x - media)^2
    let v = |i: integer| -> f64 { let x = if i < 1 || i > me.nx { undefined } else { valor(i) }; match media { Some(m) if isdefined(x) => { let y = x - m; y * y } _ => x } };
    let mas = |a: &mut SumaRango, r: f64, s: f64| { a.rango += Largo::from(r); a.sum += Largo::from(s); };
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    if Function_intersectRangeWithDomain(me, &mut xmin, &mut xmax) {
        if interpolate {
            let (n, imin, imax) = Sampled_getWindowSamples(me, xmin, xmax);
            if n > 0 {
                let leftEdge = fma(-0.5, me.dx, me.x1);
                let rightEdge = fma(me.nx as f64, me.dx, leftEdge);
                for i in imin..=imax { let x = v(i); if isdefined(x) { mas(&mut a, 1.0, x) } }
                let mut borde = |mut phase: f64, dentro: f64, fuera: f64| {
                    if isdefined(dentro) {
                        mas(&mut a, -0.5, -(0.5 * dentro));
                        if isdefined(fuera) { mas(&mut a, phase, phase * fma(0.5 * phase, fuera - dentro, dentro)) }
                        else { if phase > 0.5 { phase = 0.5 } mas(&mut a, phase, phase * dentro) }
                    } else if isdefined(fuera) && phase > 0.5 { mas(&mut a, phase - 0.5, (phase - 0.5) * fuera) }
                };
                if xmin > leftEdge { borde((fma((imin - 1) as f64, me.dx, me.x1) - xmin) / me.dx, v(imin), v(imin - 1)) }
                if xmax < rightEdge { borde((xmax - fma((imax - 1) as f64, me.dx, me.x1)) / me.dx, v(imax), v(imax + 1)) }
            } else {
                let (leftValue, rightValue) = (v(imax), v(imin));
                let mut phase1 = (xmin - fma((imax - 1) as f64, me.dx, me.x1)) / me.dx;
                let mut phase2 = (xmax - fma((imax - 1) as f64, me.dx, me.x1)) / me.dx;
                if imin == imax + 1 {
                    if isdefined(leftValue) {
                        if isdefined(rightValue) { mas(&mut a, phase2 - phase1, (phase2 - phase1) * fma(0.5 * (phase1 + phase2), rightValue - leftValue, leftValue)) }
                        else if phase1 < 0.5 { if phase2 > 0.5 { phase2 = 0.5 } mas(&mut a, phase2 - phase1, (phase2 - phase1) * leftValue) }
                    } else if isdefined(rightValue) && phase2 > 0.5 { if phase1 < 0.5 { phase1 = 0.5 } mas(&mut a, phase2 - phase1, (phase2 - phase1) * rightValue) }
                }
            }
        } else {
            let (rimin, rimax) = (Sampled_xToIndex(me, xmin), Sampled_xToIndex(me, xmax));
            let n = me.nx as f64;
            if rimax >= 0.5 && rimin < n + 0.5 {
                let imin = if rimin < 0.5 { 0 } else { iround(rimin)? };
                let imax = if rimax >= n + 0.5 { me.nx + 1 } else { iround(rimax)? };
                for i in imin + 1..imax { let x = v(i); if isdefined(x) { mas(&mut a, 1.0, x) } }
                let mut trozo = |i: integer, phase: f64| { let x = v(i); if isdefined(x) { mas(&mut a, phase, phase * x) } };
                if imin == imax { trozo(imin, rimax - rimin) } else {
                    if imin >= 1 { trozo(imin, imin as f64 - rimin + 0.5) }
                    if imax <= me.nx { trozo(imax, rimax - imax as f64 + 0.5) }
                }
            }
        }
    }
    Ok((a.sum.into(), a.rango.into()))
}
pub fn Sampled_getMean(me: &Sampled, xmin: f64, xmax: f64, valor: &dyn Fn(integer) -> f64, interpolate: bool) -> R<f64> {
    let (sum, rango) = suma_y_rango(me, xmin, xmax, valor, None, interpolate)?;
    Ok(if rango <= 0.0 { undefined } else { sum / rango })
}
pub fn Sampled_getStandardDeviation(me: &Sampled, xmin: f64, xmax: f64, valor: &dyn Fn(integer) -> f64, interpolate: bool) -> R<f64> {
    let (sum, rango) = suma_y_rango(me, xmin, xmax, valor, None, interpolate)?;
    if rango < 2.0 { return Ok(undefined) }
    let (sum2, rango2) = suma_y_rango(me, xmin, xmax, valor, Some(sum / rango), interpolate)?;
    Ok(sqrt(sum2 / (rango2 - 1.0)))
}
// ---- Matrix.cpp
pub fn Matrix_init(me: &mut Matrix, xmin: f64, xmax: f64, nx: integer, dx: f64, x1: f64, ymin: f64, ymax: f64, ny: integer, dy: f64, y1: f64) {
    Sampled_init(me, xmin, xmax, nx, dx, x1);
    me.ymin = ymin; me.ymax = ymax; me.ny = ny; me.dy = dy; me.y1 = y1;
    me.z = MAT::zero(ny as usize, nx as usize);
}
pub fn Matrix_create(xmin: f64, xmax: f64, nx: integer, dx: f64, x1: f64, ymin: f64, ymax: f64, ny: integer, dy: f64, y1: f64) -> Matrix {
    let mut me = Matrix::default();
    Matrix_init(&mut me, xmin, xmax, nx, dx, x1, ymin, ymax, ny, dy, y1);
    me
}
pub fn Matrix_createSimple(numberOfRows: integer, numberOfColumns: integer) -> Matrix {
    Matrix_create(0.5, numberOfColumns as f64 + 0.5, numberOfColumns, 1.0, 1.0, 0.5, numberOfRows as f64 + 0.5, numberOfRows, 1.0, 1.0)
}
#[inline] pub fn Matrix_rowToY(me: &Matrix, row: f64) -> f64 { fma(row - 1.0, me.dy, me.y1) }
#[inline] pub fn Matrix_columnToX(me: &Matrix, column: f64) -> f64 { fma(column - 1.0, me.dx, me.x1) }
#[inline] pub fn Matrix_yToRow(me: &Matrix, y: f64) -> f64 { (y - me.y1) / me.dy + 1.0 }
// ---- Vector.cpp
/// `structVector :: v_getValueAtSample` con nivel 0: media de los canales.
pub fn Vector_media(me: &Matrix, isamp: integer) -> f64 {
    let i = isamp as usize;
    let value = if me.ny == 1 { me.z[(1, i)] } else if me.ny == 2 { 0.5 * (me.z[(1, i)] + me.z[(2, i)]) } else {
        let mut sum = Largo::from(0.0);
        for c in 1..=me.ny as usize { sum += Largo::from(me.z[(c, i)]) }
        (sum / Largo::from(me.ny as f64)).into()
    };
    if isdefined(value) { value } else { undefined }
}
pub fn kVector_valueInterpolation_to_interpolationDepth(t: kVector_valueInterpolation) -> integer { match t.0 { 0 => 0, 2 => 2, 3 => 70, 4 => 700, _ => 1 } }
pub fn kVector_peakInterpolation_to_interpolationDepth(t: kVector_peakInterpolation) -> integer { if t.0 < 0 { 1 } else { t.0 as integer } }
pub fn Vector_getValueAtX(me: &Vector, x: f64, ilevel: integer, tipo: kVector_valueInterpolation) -> f64 {
    let leftEdge = fma(-0.5, me.dx, me.x1);
    let rightEdge = fma(me.nx as f64, me.dx, leftEdge);
    if x < leftEdge || x > rightEdge { return undefined }
    let depth = kVector_valueInterpolation_to_interpolationDepth(tipo);
    let index_real = (x - me.x1) / me.dx + 1.0;
    if ilevel > 0 { return NUM_interpolate_sinc(me.z.row(ilevel as usize), index_real, depth) }
    let mut sum = Largo::from(0.0);
    for c in 1..=me.ny as usize { sum += Largo::from(NUM_interpolate_sinc(me.z.row(c), index_real, depth)) }
    (sum / Largo::from(me.ny as f64)).into()
}
/// Vector_getMaximumAndX (`maximo`) o Vector_getMinimumAndX: (valor, x).
pub fn Vector_getExtremumAndX(me: &Vector, mut xmin: f64, mut xmax: f64, canal: integer, tipo: kVector_peakInterpolation, maximo: bool) -> (f64, f64) {
    let y = S1(me.z.row(canal as usize));
    let gana = |a: f64, b: f64| if maximo { a > b } else { a < b };
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    let (n, mut imin, mut imax) = Sampled_getWindowSamples(me, xmin, xmax);
    if n == 0 {
        let t = if tipo > kVector_peakInterpolation::NONE { kVector_valueInterpolation::LINEAR } else { kVector_valueInterpolation::NEAREST };
        let (yleft, yright) = (Vector_getValueAtX(me, xmin, canal, t), Vector_getValueAtX(me, xmax, canal, t));
        let e = if maximo { max(yleft, yright) } else { min(yleft, yright) };
        return (e, if yleft == yright { (xmin + xmax) / 2.0 } else if gana(yleft, yright) { xmin } else { xmax });
    }
    let (mut e, mut x) = (y[imin], imin as f64);
    if gana(y[imax], e) { e = y[imax]; x = imax as f64; }
    if imin == 1 { imin += 1 }
    if imax == me.nx { imax -= 1 }
    for i in imin..=imax {
        if gana(y[i], y[i - 1]) && !gana(y[i + 1], y[i]) && !y[i + 1].is_nan() {
            let (local, i_real) = NUMimproveExtremum(y.0, i, kVector_peakInterpolation_to_interpolationDepth(tipo), maximo);
            if gana(local, e) { e = local; x = i_real; }
        }
    }
    (e, clip(xmin, fma(x - 1.0, me.dx, me.x1), xmax))
}
pub fn Vector_getExtremumAndXAndChannel(me: &Vector, xmin: f64, xmax: f64, tipo: kVector_peakInterpolation, maximo: bool) -> (f64, f64, integer) {
    let (mut e, mut x, mut c) = { let (e, x) = Vector_getExtremumAndX(me, xmin, xmax, 1, tipo, maximo); (e, x, 1) };
    for canal in 2..=me.ny {
        let (e1, x1) = Vector_getExtremumAndX(me, xmin, xmax, canal, tipo, maximo);
        if if maximo { e1 > e } else { e1 < e } { e = e1; x = x1; c = canal; }
    }
    (e, x, c)
}
// ---- Sound.cpp
pub fn Sound_create(numberOfChannels: integer, xmin: f64, xmax: f64, nx: integer, dx: f64, x1: f64) -> Sound {
    let mut me = Sound::default();
    Matrix_init(&mut me, xmin, xmax, nx, dx, x1, 1.0, numberOfChannels as f64, numberOfChannels, 1.0, 1.0);
    me
}
pub fn Sound_computeEmphasisFactor(me: &Sound, cutoffFrequency: f64) -> f64 { exp(-NUM2pi * cutoffFrequency * me.dx) }
pub fn Sound_preEmphasize_inplace(me: &mut Sound, cutoffFrequency: f64) {
    let f = Sound_computeEmphasisFactor(me, cutoffFrequency);
    if f != 0.0 {
        for c in 1..=me.ny as usize { let s = me.z.row_mut(c); for i in (1..s.len()).rev() { s[i] = fma(-f, s[i - 1], s[i]) } }
    }
}
pub fn Sound_deEmphasize_inplace(me: &mut Sound, cutoffFrequency: f64) {
    let f = Sound_computeEmphasisFactor(me, cutoffFrequency);
    if f != 0.0 {
        for c in 1..=me.ny as usize { let s = me.z.row_mut(c); for i in 1..s.len() { s[i] = fma(f, s[i - 1], s[i]) } }
    }
}
const antiTurnAround: usize = 1000;
pub fn Sound_upsample(me: &Sound) -> R<Sound> {
    let nx = me.nx as usize;
    let nfft = Melder_iroundUpToPowerOfTwo(me.nx + 2000) as usize;
    let newDx = me.dx / 2.0;
    let mut thee = Sound_create(me.ny, me.xmin, me.xmax, me.nx * 2, newDx, fma(-0.5, me.dx - newDx, me.x1));
    for ichan in 1..=me.ny as usize {
        let mut data = vec![0.0; 2 * nfft];
        data[antiTurnAround..antiTurnAround + nx].copy_from_slice(me.z.row(ichan));
        NUMrealft(&mut data[..nfft], 1);
        let imin = (nfft as f64 * 0.95).floor() as usize;
        for i in imin + 1..=nfft { data[i - 1] *= (nfft - i) as f64 / (nfft - imin) as f64 }
        data[1] = 0.0;
        NUMrealft(&mut data, -1);
        let factor = 1.0 / nfft as f64;
        for (i, v) in thee.z.row_mut(ichan).iter_mut().enumerate() { *v = data[i + 2 * antiTurnAround] * factor }
    }
    Ok(thee)
}
pub fn Sound_resample(me: &Sound, samplingFrequency: f64, precision: integer) -> R<Sound> {
    let upfactor = samplingFrequency * me.dx;
    if fabs(upfactor - 2.0) < 1e-6 { return Sound_upsample(me) }
    if fabs(upfactor - 1.0) < 1e-6 { return Ok(copia(me)) }
    (|| {
        let numberOfSamples = iround((me.xmax - me.xmin) * samplingFrequency)?;
        if numberOfSamples < 1 { return throw("The resampled Sound would have no samples.") }
        let nx = me.nx as usize;
        let filtered;
        let mut origen = me;
        if upfactor < 1.0 {
            let nfft = Melder_iroundUpToPowerOfTwo(me.nx + 2000) as usize;
            let mut f = Sound_create(me.ny, me.xmin, me.xmax, me.nx, me.dx, me.x1);
            for ichan in 1..=me.ny as usize {
                let mut data = vec![0.0; nfft];
                data[antiTurnAround..antiTurnAround + nx].copy_from_slice(me.z.row(ichan));
                NUMrealft(&mut data, 1);
                for i in ifloor(upfactor * nfft as f64)?..=nfft as integer { data[(i - 1).max(0) as usize] = 0.0 }
                data[1] = 0.0;
                NUMrealft(&mut data, -1);
                let factor = 1.0 / nfft as f64;
                for (i, v) in f.z.row_mut(ichan).iter_mut().enumerate() { *v = data[i + antiTurnAround] * factor }
            }
            filtered = f;
            origen = &filtered;
        }
        let me = origen;
        let mut thee = Sound_create(me.ny, me.xmin, me.xmax, numberOfSamples, 1.0 / samplingFrequency,
            0.5 * (me.xmin + me.xmax - (numberOfSamples - 1) as f64 / samplingFrequency));
        let (t1, tdx) = (thee.x1, thee.dx);
        for ichan in 1..=me.ny as usize {
            let y = me.z.row(ichan);
            for (k, v) in thee.z.row_mut(ichan).iter_mut().enumerate() {
                let index = (fma(k as f64, tdx, t1) - me.x1) / me.dx + 1.0;
                *v = if precision <= 1 {
                    let leftSample = ifloor(index)?;
                    let fraction = index - leftSample as f64;
                    if leftSample < 1 || leftSample >= me.nx { 0.0 } else { fma(1.0 - fraction, y[leftSample as usize - 1], fraction * y[leftSample as usize]) }
                } else { NUM_interpolate_sinc(y, index, precision) };
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not resampled.", messageName(me)))
}
pub fn Sound_resampleAndOrPreemphasize(me: &Sound, maximumFrequency: f64, depth: integer, preEmphasisFrequency: f64) -> R<Sound> {
    let nyquistFrequency = 0.5 / me.dx;
    let mut sound = if maximumFrequency <= 0.0 || fabs(maximumFrequency / nyquistFrequency - 1.0) < 1.0e-12 { copia(me) }
        else { Sound_resample(me, maximumFrequency * 2.0, depth).context(|| format!("{}: could not resample.", messageName(me)))? };
    Sound_preEmphasize_inplace(&mut sound, preEmphasisFrequency);
    Ok(sound)
}
pub fn Sound_createSimple(numberOfChannels: integer, duration: f64, samplingFrequency: f64) -> R<Sound> {
    let n = (duration * samplingFrequency).round();
    if n > i32::MAX as f64 { return throw("Cannot create sounds with more than 2,147,483,647 samples, because they cannot be saved to disk.") }
    Ok(Sound_create(numberOfChannels, 0.0, duration, n as integer, 1.0 / samplingFrequency, 0.5 / samplingFrequency))
}
// ---- Spectrum.cpp y Sound_and_Spectrum.cpp
pub fn Spectrum_create(fmax: f64, nf: integer) -> Spectrum {
    let mut me = Spectrum::default();
    Matrix_init(&mut me, 0.0, fmax, nf, fmax / (nf - 1) as f64, 0.0, 1.0, 2.0, 2, 1.0, 1.0);
    me
}
/// Vale para cualquier matriz con los campos de un Sound.
pub fn Sound_to_Spectrum(me: &Matrix, fast: bool) -> R<Spectrum> {
    let n = if fast { Melder_iroundUpToPowerOfTwo(me.nx) } else { me.nx } as usize;
    let nf = n / 2 + 1;
    let mut data = columnMeans_VEC(&me.z);
    data.resize(n, 0.0);
    NUMfft_forward(&NUMFourierTable_create(n as integer), &mut data);
    let mut thee = Spectrum_create(0.5 / me.dx, nf as integer);
    thee.dx = 1.0 / (me.dx * n as f64);
    let s = me.dx;
    thee.z[(1, 1)] = data[0] * s;
    for i in 2..nf { thee.z[(1, i)] = data[2 * i - 3] * s; thee.z[(2, i)] = data[2 * i - 2] * s; }
    if n % 2 == 1 { if n > 1 { thee.z[(1, nf)] = data[n - 2] * s; thee.z[(2, nf)] = data[n - 1] * s; } }
    else { thee.z[(1, nf)] = data[n - 1] * s; thee.z[(2, nf)] = 0.0; }
    Ok(thee)
}
pub fn Spectrum_to_Sound(me: &Spectrum) -> R<Sound> {
    let nx = me.nx as usize;
    let lastFrequency = fma((me.nx - 1) as f64, me.dx, me.x1);
    let impar = me.z[(2, nx)] != 0.0 || me.xmax - lastFrequency > 0.25 * me.dx;
    if me.x1 != 0.0 {
        return throw(format!("A Fourier-transformable Spectrum must have a first frequency of 0 Hz, not {} Hz.", d(me.x1))).context(|| format!("{}: not converted to Sound.", messageName(me)))
    }
    let n = 2 * nx - if impar { 1 } else { 2 };
    let mut thee = Sound_createSimple(1, 1.0 / me.dx, n as f64 * me.dx)?;
    let s = me.dx;
    let (re, im) = (S1(me.z.row(1)), S1(me.z.row(2)));
    let amp = thee.z.row_mut(1);
    { let mut amp = M1(amp);
      amp[1] = re[1] * s;
      for i in 2..me.nx { amp[2 * i - 1] = re[i] * s; amp[2 * i] = im[i] * s; }
      if impar { amp[n as integer] = re[me.nx] * s; if n > 1 { amp[2] = im[me.nx] * s } } else { amp[2] = re[me.nx] * s } }
    NUMrealft(amp, -1);
    Ok(thee)
}
pub fn Spectrum_getValueAtSample(me: &Spectrum, isamp: integer, which: integer, units: i32) -> f64 {
    let i = isamp as usize;
    if units == 0 { return if which == 1 || which == 2 { me.z[(which as usize, i)] } else { undefined } }
    let energyDensity = 2.0 * (me.z[(1, i)] * me.z[(1, i)] + me.z[(2, i)] * me.z[(2, i)]);
    if units == 1 { return energyDensity }
    let powerDensity = energyDensity * me.dx;
    if units == 2 { if powerDensity == 0.0 { -300.0 } else { 10.0 * log10(powerDensity / 4.0e-10) } } else { undefined }
}
// ---- Matrix.cpp y Matrix_extensions.cpp
/// Devuelve (número, imin, imax), como Matrix_getWindowSamplesX.
pub fn Matrix_getWindowSamplesX(me: &Matrix, xmin: f64, xmax: f64) -> R<(integer, integer, integer)> { ventana(xmin, xmax, me.x1, me.dx, me.nx) }
pub fn Matrix_getWindowSamplesY(me: &Matrix, ymin: f64, ymax: f64) -> R<(integer, integer, integer)> { ventana(ymin, ymax, me.y1, me.dy, me.ny) }
fn ventana(a: f64, b: f64, x1: f64, dx: f64, nx: integer) -> R<(integer, integer, integer)> {
    let imin = (1 + iceiling((a - x1) / dx)?).max(1);
    let imax = (1 + ifloor((b - x1) / dx)?).min(nx);
    Ok((if imin > imax { 0 } else { imax - imin + 1 }, imin, imax))
}
pub fn SampledXY_unidirectionalAutowindowY(me: &Matrix, ymin: &mut f64, ymax: &mut f64) { if *ymin >= *ymax { *ymin = me.ymin; *ymax = me.ymax; } }
pub fn Matrix_part(me: &Matrix, xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> R<Option<MAT>> {
    let (mut xmin, mut xmax, mut ymin, mut ymax) = (xmin, xmax, ymin, ymax);
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    SampledXY_unidirectionalAutowindowY(me, &mut ymin, &mut ymax);
    let (nx, x0, _) = Matrix_getWindowSamplesX(me, xmin, xmax)?;
    let (ny, y0, _) = Matrix_getWindowSamplesY(me, ymin, ymax)?;
    if nx == 0 || ny == 0 { return Ok(None) }
    let mut m = MAT::zero(ny as usize, nx as usize);
    for r in 0..ny as usize { m.row_mut(r + 1).copy_from_slice(&me.z.row(y0 as usize + r)[x0 as usize - 1..(x0 - 1 + nx) as usize]) }
    Ok(Some(m))
}
pub fn Matrix_getMean(me: &Matrix, xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> R<f64> { Ok(Matrix_part(me, xmin, xmax, ymin, ymax)?.map_or(undefined, |m| NUMmean_MAT(&m))) }
pub fn Matrix_getStandardDeviation(me: &Matrix, xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> R<f64> {
    Ok(match Matrix_part(me, xmin, xmax, ymin, ymax)? { Some(m) if m.nrow * m.ncol > 1 => NUMmeanStdev_MAT(&m).stdev, _ => undefined })
}
// ---- Pitch.cpp
pub fn Pitch_util_frequencyIsVoiced(frequency: f64, ceiling: f64) -> bool { frequency > 0.0 && frequency < ceiling }
/// `structPitch :: v_getValueAtSample` de la frecuencia en Hz.
pub fn Pitch_getValueInFrame(me: &Pitch, iframe: integer) -> f64 {
    if iframe < 1 || iframe > me.nx { return undefined }
    let f = me.frames[iframe as usize - 1].candidates[0].frequency;
    if Pitch_util_frequencyIsVoiced(f, me.ceiling) { f } else { undefined }
}
pub fn Sampled_getValueAtX(me: &Sampled, x: f64, valor: &dyn Fn(integer) -> f64, interpolate: bool) -> R<f64> {
    if x < me.xmin || x > me.xmax { return Ok(undefined) }
    let valor = |i: integer| if i < 1 || i > me.nx { undefined } else { valor(i) };
    if !interpolate { return Ok(valor(Sampled_xToNearestIndex(me, x)?)) }
    let ireal = Sampled_xToIndex(me, x);
    let ileft = ifloor(ireal)?;
    let phase = ireal - ileft as f64;
    let (inear, ifar, phase) = if phase < 0.5 { (ileft, ileft + 1, phase) } else { (ileft + 1, ileft, 1.0 - phase) };
    let fnear = valor(inear);
    if isundef(fnear) { return Ok(undefined) }
    let ffar = valor(ifar);
    Ok(if isundef(ffar) { fnear } else { fma(phase, ffar - fnear, fnear) })
}
pub fn Pitch_isVoiced_t(me: &Pitch, time: f64) -> R<bool> { Ok(isdefined(Sampled_getValueAtX(me, time, &|i| Pitch_getValueInFrame(me, i), false)?)) }

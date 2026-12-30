// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/FilterBank.cpp. Copyright (C) 1993-2017, 2023 David Weenink, Paul Boersma 2017
use crate::comun::*;

pub fn scaleFrequency(mut f: f64, scale_from: i64, scale_to: i64) -> f64 {
    let mut fhz = undefined;
    if scale_from == scale_to {
        return f;
    }
    if scale_from == FilterBank_HERTZ {
        fhz = f;
    } else if scale_from == FilterBank_BARK {
        fhz = NUMbarkToHertz(f);
    } else if scale_from == FilterBank_MEL {
        fhz = MELTOHZ(f);
    }
    if scale_to == FilterBank_HERTZ || isundef(fhz) {
        return fhz;
    }
    if scale_to == FilterBank_BARK {
        f = NUMhertzToBark(fhz);
    } else if scale_to == FilterBank_MEL {
        f = HZTOMEL(fhz);
    } else {
        return undefined;
    }
    f
}
pub fn GetFreqScaleText(scale: i64) -> &'static str {
    let hertz = "Frequency (Hz)";
    let bark = "Frequency (Bark)";
    let mel = "Frequency (mel)";
    let error = "Frequency (undefined)";
    if scale == FilterBank_HERTZ {
        return hertz;
    } else if scale == FilterBank_BARK {
        return bark;
    } else if scale == FilterBank_MEL {
        return mel;
    }
    error
}
pub fn checkLimits(me: &Matrix, fromFreqScale: i64, toFreqScale: i64, fromFilter: &mut i64, toFilter: &mut i64, zmin: &mut f64, zmax: &mut f64, dbScale: i64, ymin: &mut f64, ymax: &mut f64) -> i64 {
    if *fromFilter == 0 {
        *fromFilter = 1;
    }
    if *toFilter == 0 {
        *toFilter = me.ny;
    }
    if *toFilter < *fromFilter {
        *fromFilter = 1;
        *toFilter = me.ny;
    }
    if *fromFilter < 1 {
        *fromFilter = 1;
    }
    if *toFilter > me.ny {
        *toFilter = me.ny;
    }
    if *fromFilter > *toFilter {
        Melder_warning(&format!("Filter numbers should be in range [1, {}]", me.ny));
        return 0;
    }
    if *zmin < 0.0 || *zmax < 0.0 {
        Melder_warning("Frequencies should be positive.");
        return 0;
    }
    if *zmax <= *zmin {
        *zmin = scaleFrequency(me.ymin, fromFreqScale, toFreqScale);
        *zmax = scaleFrequency(me.ymax, fromFreqScale, toFreqScale);
    }
    if *ymax <= *ymin {
        *ymax = 1.0;
        *ymin = 0.0;
        if dbScale != 0 {
            *ymax = 0.0;
            *ymin = -60.0;
        }
    }
    1
}
pub fn to_dB(mut a: f64, factor: f64, ref_dB: f64) -> f64 {
    if a <= 0.0 {
        return ref_dB;
    }
    a = factor * log10(a);
    if a < ref_dB {
        a = ref_dB;
    }
    a
}
pub fn setDrawingLimits(a: &mut [f64], n: i64, amin: f64, amax: f64, ibegin: &mut i64, iend: &mut i64) {
    *ibegin = 0;
    *iend = n + 1;
    let mut lower = 1;
    for i in 1..=n {
        if isundef(a[u(i)]) {
            if lower == 0 {
                *iend = i;
                break;
            }
            *ibegin = i;
            continue;
        }
        lower = 0;
        if a[u(i)] < amin {
            a[u(i)] = amin;
        } else if a[u(i)] > amax {
            a[u(i)] = amax;
        }
    }
    (*ibegin) += 1;
    (*iend) -= 1;
}
pub fn FilterBank_getFrequencyScale(me: &dyn FiltroDibujable) -> i64 {
    me.v_getFrequencyScale()
}
pub fn FilterBank_drawFrequencyScales(me: &dyn FiltroDibujable, g: &mut Graphics, horizontalScale: i64, mut xmin: f64, mut xmax: f64, verticalScale: i64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    let myFreqScale = FilterBank_getFrequencyScale(me);
    if xmin < 0.0 || xmax < 0.0 || ymin < 0.0 || ymax < 0.0 {
        Melder_warning("Frequencies should be >= 0.");
        return Ok(());
    }
    if xmin >= xmax {
        let mut xmint = me.ymin;
        let mut xmaxt = me.ymax;
        if ymin < ymax {
            xmint = scaleFrequency(ymin, verticalScale, myFreqScale);
            xmaxt = scaleFrequency(ymax, verticalScale, myFreqScale);
        }
        xmin = scaleFrequency(xmint, myFreqScale, horizontalScale);
        xmax = scaleFrequency(xmaxt, myFreqScale, horizontalScale);
    }
    if ymin >= ymax {
        ymin = scaleFrequency(xmin, horizontalScale, verticalScale);
        ymax = scaleFrequency(xmax, horizontalScale, verticalScale);
    }
    let n = 2000;
    let mut a = vec![0.0; (n) as usize];
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let df = (xmax - xmin) / (n - 1) as f64;
    for i in 1..=n {
        let f = fma((i - 1) as f64, df, xmin);
        a[u(i)] = scaleFrequency(f, horizontalScale, verticalScale);
    }
    let mut ibegin = 0;
    let mut iend = 0;
    setDrawingLimits(&mut a, n, ymin, ymax, &mut ibegin, &mut iend);
    if ibegin <= iend {
        let fmin = fma((ibegin - 1) as f64, df, xmin);
        let fmax = fma(-((n - iend) as f64), df, xmax);
        g.Graphics_function(&a, (ibegin) as usize, (iend) as usize, fmin, fmax)?;
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, &format!("{}", GetFreqScaleText(verticalScale)));
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_textBottom(true, &format!("{}", GetFreqScaleText(horizontalScale)));
    }
    Ok(())
}
pub fn FilterBank_paint(me: &dyn FiltroDibujable, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, mut minimum: f64, mut maximum: f64, garnish: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    SampledXY_unidirectionalAutowindowY(me, &mut ymin, &mut ymax);
    let mut ixmin = 0;
    let mut ixmax = 0;
    let mut iymin = 0;
    let mut iymax = 0;
    Matrix_getWindowSamplesX(me, fma(-0.49999, me.dx, xmin), fma(0.49999, me.dx, xmax), &mut ixmin, &mut ixmax)?;
    Matrix_getWindowSamplesY(me, fma(-0.49999, me.dy, ymin), fma(0.49999, me.dy, ymax), &mut iymin, &mut iymax)?;
    if maximum <= minimum {
        Matrix_getWindowExtrema(me, ixmin, ixmax, iymin, iymax, &mut minimum, &mut maximum);
    }
    if maximum <= minimum {
        minimum -= 1.0;
        maximum += 1.0;
    }
    if xmin >= xmax || ymin >= ymax {
        return Ok(());
    }
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_image(&filas(&part_MAT(&me.z, iymin, iymax, ixmin, ixmax)), Sampled_indexToX(me, ixmin as f64 - 0.5), Sampled_indexToX(me, ixmax as f64 + 0.5), SampledXY_indexToY(me, iymin as f64 - 0.5), SampledXY_indexToY(me, iymax as f64 + 0.5), minimum, maximum)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, &format!("{}", GetFreqScaleText(me.v_getFrequencyScale())));
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_textBottom(true, "Time (s)");
    }
    Ok(())
}
pub fn BarkFilter_drawSekeyHansonFilterFunctions(me: &BarkFilter, g: &mut Graphics, toFreqScale: i64, mut fromFilter: i64, mut toFilter: i64, mut zmin: f64, mut zmax: f64, dbScale: i64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    if !(checkLimits(me, FilterBank_BARK, toFreqScale, &mut fromFilter, &mut toFilter, &mut zmin, &mut zmax, dbScale, &mut ymin, &mut ymax) != 0) {
        return Ok(());
    }
    let n = 1000;
    let mut a = vec![0.0; (n) as usize];
    g.Graphics_setInner();
    g.Graphics_setWindow(zmin, zmax, ymin, ymax)?;
    for j in fromFilter..=toFilter {
        let df = (zmax - zmin) / (n - 1) as f64;
        let zMid = Matrix_rowToY(me, j);
        for i in 1..=n {
            let f = fma((i - 1) as f64, df, zmin);
            let mut z = scaleFrequency(f, toFreqScale, FilterBank_BARK);
            if isundef(z) {
                a[u(i)] = undefined;
            } else {
                z -= zMid + 0.215;
                a[u(i)] = fma(-17.5, sqrt(fma(z, z, 0.196)), fma(-7.5, z, 7.0));
                if !(dbScale != 0) {
                    a[u(i)] = pow(10.0, a[u(i)]);
                }
            }
        }
        let mut ibegin = 0;
        let mut iend = 0;
        setDrawingLimits(&mut a, n, ymin, ymax, &mut ibegin, &mut iend);
        if ibegin <= iend {
            let fmin = fma((ibegin - 1) as f64, df, zmin);
            let fmax = fma(-((n - iend) as f64), df, zmax);
            g.Graphics_function(&a, (ibegin) as usize, (iend) as usize, fmin, fmax)?;
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        let distance = (if dbScale != 0 { 10.0 } else { 1.0 });
        let ytext = (if dbScale != 0 { "Amplitude (dB)" } else { "Amplitude" });
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeftEvery(1.0, distance, true, true, false)?;
        g.Graphics_textLeft(true, ytext);
        g.Graphics_textBottom(true, &format!("{}", GetFreqScaleText(toFreqScale)));
    }
    Ok(())
}
pub fn FilterBank_drawTimeSlice(me: &FilterBank, g: &mut Graphics, t: f64, fmin: f64, fmax: f64, min: f64, max: f64, xlabel: &str, garnish: bool) -> R<()> {
    Matrix_drawSliceY(me, g, t, fmin, fmax, min, max)?;
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
        if true {
            g.Graphics_textBottom(false, xlabel);
        }
    }
    Ok(())
}
pub fn MelFilter_drawFilterFunctions(me: &MelFilter, g: &mut Graphics, toFreqScale: i64, mut fromFilter: i64, mut toFilter: i64, mut zmin: f64, mut zmax: f64, dbScale: i64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    if !(checkLimits(me, FilterBank_MEL, toFreqScale, &mut fromFilter, &mut toFilter, &mut zmin, &mut zmax, dbScale, &mut ymin, &mut ymax) != 0) {
        return Ok(());
    }
    let n = 1000;
    let mut a = vec![0.0; (n) as usize];
    g.Graphics_setInner();
    g.Graphics_setWindow(zmin, zmax, ymin, ymax)?;
    for j in fromFilter..=toFilter {
        let df = (zmax - zmin) / (n - 1) as f64;
        let fc_mel = fma((j - 1) as f64, me.dy, me.y1);
        let fc_hz = MELTOHZ(fc_mel);
        let fl_hz = MELTOHZ(fc_mel - me.dy);
        let fh_hz = MELTOHZ(fc_mel + me.dy);
        let mut ibegin = 0;
        let mut iend = 0;
        for i in 1..=n {
            let f = fma((i - 1) as f64, df, zmin);
            let z = scaleFrequency(f, toFreqScale, FilterBank_HERTZ);
            if isundef(z) {
                a[u(i)] = undefined;
            } else {
                a[u(i)] = NUMtriangularfilter_amplitude(fl_hz, fc_hz, fh_hz, z);
                if dbScale != 0 {
                    a[u(i)] = to_dB(a[u(i)], 10.0, ymin);
                }
            }
        }
        setDrawingLimits(&mut a, n, ymin, ymax, &mut ibegin, &mut iend);
        if ibegin <= iend {
            let fmin = fma((ibegin - 1) as f64, df, zmin);
            let fmax = fma(-((n - iend) as f64), df, zmax);
            g.Graphics_function(&a, (ibegin) as usize, (iend) as usize, fmin, fmax)?;
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        let distance = (if dbScale != 0 { 10.0 } else { 1.0 });
        let ytext = (if dbScale != 0 { "Amplitude (dB)" } else { "Amplitude" });
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeftEvery(1.0, distance, true, true, false)?;
        g.Graphics_textLeft(true, ytext);
        g.Graphics_textBottom(true, &format!("{}", GetFreqScaleText(toFreqScale)));
    }
    Ok(())
}
pub fn FormantFilter_drawFilterFunctions(me: &FormantFilter, g: &mut Graphics, bandwidth: f64, toFreqScale: i64, mut fromFilter: i64, mut toFilter: i64, mut zmin: f64, mut zmax: f64, dbScale: i64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    if !(checkLimits(me, FilterBank_HERTZ, toFreqScale, &mut fromFilter, &mut toFilter, &mut zmin, &mut zmax, dbScale, &mut ymin, &mut ymax) != 0) {
        return Ok(());
    }
    if bandwidth <= 0.0 {
        Melder_warning("Bandwidth should be greater than zero.");
    }
    let n = 1000;
    let mut a = vec![0.0; (n) as usize];
    g.Graphics_setInner();
    g.Graphics_setWindow(zmin, zmax, ymin, ymax)?;
    for j in fromFilter..=toFilter {
        let df = (zmax - zmin) / (n - 1) as f64;
        let fc = fma((j - 1) as f64, me.dy, me.y1);
        for i in 1..=n {
            let f = fma((i - 1) as f64, df, zmin);
            let z = scaleFrequency(f, toFreqScale, FilterBank_HERTZ);
            if isundef(z) {
                a[u(i)] = undefined;
            } else {
                a[u(i)] = NUMformantfilter_amplitude(fc, bandwidth, z);
                if dbScale != 0 {
                    a[u(i)] = to_dB(a[u(i)], 10.0, ymin);
                }
            }
        }
        let mut ibegin = 0;
        let mut iend = 0;
        setDrawingLimits(&mut a, n, ymin, ymax, &mut ibegin, &mut iend);
        if ibegin <= iend {
            let fmin = fma((ibegin - 1) as f64, df, zmin);
            let fmax = fma(-((n - iend) as f64), df, zmax);
            g.Graphics_function(&a, (ibegin) as usize, (iend) as usize, fmin, fmax)?;
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        let distance = (if dbScale != 0 { 10.0 } else { 1.0 });
        let ytext = (if dbScale != 0 { "Amplitude (dB)" } else { "Amplitude" });
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeftEvery(1.0, distance, true, true, false)?;
        g.Graphics_textLeft(true, ytext);
        g.Graphics_textBottom(true, &format!("{}", GetFreqScaleText(toFreqScale)));
    }
    Ok(())
}
pub fn FilterBank_equalizeIntensities(me: &mut FilterBank, intensity_db: f64) {
    for j in 1..=me.nx {
        let mut suma = Largo::from(0.0);
        for i in 1..=me.ny {
            suma += Largo::from(FilterBank_DBREF * exp(NUMln10 * me.z[p(i, j)] / 10.0));
        }
        let delta_db = fma(-10.0, log10((suma / Largo::from(FilterBank_DBREF)).f64()), intensity_db);
        for i in 1..=me.ny { me.z[p(i, j)] += delta_db; }
    }
}
pub fn FilterBank_PCA_drawComponent(me: &FilterBank, thee: &PCA, g: &mut Graphics, component: i64, dblevel: f64, frequencyOffset: f64, scale: f64, tmin: f64, tmax: f64, fmin: f64, fmax: f64) -> R<()> {
    if !(component > 0 && component <= thee.numberOfEigenvalues) { return throw(format!("Component should be in the range [1, {}].", thee.numberOfEigenvalues)); }
    let mut fcopy = copia(me);
    FilterBank_equalizeIntensities(&mut fcopy, dblevel);
    let mut him = alg::Eigen_Matrix_to_Matrix_projectColumns(thee, &fcopy, component)?;
    for j in 1..=me.nx {
        fcopy.z[p(component, j)] = fma(scale, fcopy.z[p(component, j)], frequencyOffset);
    }
    Matrix_drawRows(&fcopy, g, tmin, tmax, component as f64 - 0.5, component as f64 + 0.5, fmin, fmax)?;
    Ok(())
}
/// Las clases de FilterBank con sus métodos virtuales.
pub trait FiltroDibujable: Data { fn f(&self) -> &FilterBank; fn v_getFrequencyScale(&self) -> i64; }
macro_rules! filtros { ($($c:ident $e:expr;)*) => { $(impl FiltroDibujable for $c { fn f(&self) -> &FilterBank { self } fn v_getFrequencyScale(&self) -> i64 { $e } })* } }
filtros! { FilterBank FilterBank_HERTZ; BarkFilter FilterBank_BARK; MelFilter FilterBank_MEL; FormantFilter FilterBank_HERTZ; }
impl<'a> std::ops::Deref for dyn FiltroDibujable + 'a { type Target = FilterBank; fn deref(&self) -> &FilterBank { self.f() } }
pub fn filtro_dibujable(x: &dyn Data) -> &dyn FiltroDibujable {
    let a = x.as_any();
    if let Some(y) = a.downcast_ref::<BarkFilter>() { y } else if let Some(y) = a.downcast_ref::<MelFilter>() { y } else if let Some(y) = a.downcast_ref::<FormantFilter>() { y } else { a.downcast_ref::<FilterBank>().expect("no es un FilterBank") }
}

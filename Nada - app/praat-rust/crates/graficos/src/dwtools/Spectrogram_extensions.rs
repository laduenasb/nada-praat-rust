// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Spectrogram_extensions.cpp. Copyright (C) 2014-2024 David Weenink
use crate::comun::*;

pub fn BandFilterSpectrogram_drawFrequencyScale(me: &dyn BandaDibujable, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    if xmin < 0.0 || xmax < 0.0 || ymin < 0.0 || ymax < 0.0 {
        Melder_warning("Frequencies should be >= 0.");
        return Ok(());
    }
    if xmin >= xmax {
        xmin = 0.0;
        xmax = me.v_frequencyToHertz(me.ymax);
    }
    if ymin >= ymax {
        ymin = me.ymin;
        ymax = me.ymax;
    }
    let n = 2000;
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let mut clipper = LineSegmentClipper_create(xmin, xmax, ymin, ymax);
    let dx = (xmax - xmin) / (n - 1) as f64;
    let mut x1 = xmin;
    let mut y1 = me.v_hertzToFrequency(x1);
    for i in 2..=n {
        let x2 = x1 + dx;
        let y2 = me.v_hertzToFrequency(x2);
        if isdefined(y1) && isdefined(y2) {
            let mut x1c = x1;
            let mut y1c = y1;
            let mut x2c = x2;
            let mut y2c = y2;
            if clipper.clip(&mut x1c, &mut y1c, &mut x2c, &mut y2c) {
                g.Graphics_line(x1c, y1c, x2c, y2c);
            }
        }
        x1 = x2;
        y1 = y2;
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, &format!("{}", format!("Frequency ({})", me.v_getFrequencyUnit())));
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_textBottom(true, "Frequency (Hz)");
    }
    Ok(())
}
pub fn BandFilterSpectrogram_paintImage(me: &dyn BandaDibujable, g: &mut Graphics, mut xmin: f64, mut xmax: f64, mut ymin: f64, mut ymax: f64, mut minimum: f64, mut maximum: f64, garnish: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut xmin, &mut xmax);
    SampledXY_unidirectionalAutowindowY(me, &mut ymin, &mut ymax);
    let mut ixmin = 0;
    let mut ixmax = 0;
    let mut iymin = 0;
    let mut iymax = 0;
    Matrix_getWindowSamplesX(me, fma(-0.49999, me.dx, xmin), fma(0.49999, me.dx, xmax), &mut ixmin, &mut ixmax)?;
    Matrix_getWindowSamplesY(me, fma(-0.49999, me.dy, ymin), fma(0.49999, me.dy, ymax), &mut iymin, &mut iymax)?;
    let mut thee = alg::Spectrogram_to_Matrix_dB(&como_espectrograma(me), 4e-10, 10.0, -100.0)?;
    if maximum <= minimum {
        Matrix_getWindowExtrema(&thee, ixmin, ixmax, iymin, iymax, &mut minimum, &mut maximum);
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
    g.Graphics_image(&filas(&part_MAT(&thee.z, iymin, iymax, ixmin, ixmax)), Sampled_indexToX(&thee, ixmin as f64 - 0.5), Sampled_indexToX(&thee, ixmax as f64 + 0.5), SampledXY_indexToY(&thee, iymin as f64 - 0.5), SampledXY_indexToY(&thee, iymax as f64 + 0.5), minimum, maximum)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, &format!("{}", format!("Frequency ({})", me.v_getFrequencyUnit())));
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_textBottom(true, "Time (s)");
    }
    Ok(())
}
pub fn BandFilterSpectrogram_drawSpectrumAtNearestTimeSlice(me: &dyn BandaDibujable, g: &mut Graphics, time: f64, mut fmin: f64, mut fmax: f64, mut dBmin: f64, mut dBmax: f64, garnish: bool) -> R<()> {
    if time < me.xmin || time > me.xmax {
        return Ok(());
    }
    if fmin == 0.0 && fmax == 0.0 {
        fmin = me.ymin;
        fmax = me.ymax;
    }
    if fmax <= fmin {
        fmin = me.ymin;
        fmax = me.ymax;
    }
    let mut icol = Matrix_xToNearestColumn(me, time)?;
    if icol < 1 {
        icol = 1;
    }
    if icol > me.nx {
        icol = me.nx;
    }
    let mut spectrum = vec![0.0; (me.ny) as usize];
    for i in 1..=me.ny {
        spectrum[u(i)] = me.v_getValueAtSample(icol, i, 1);
    }
    let mut iymin = 0;
    let mut iymax = 0;
    if Matrix_getWindowSamplesY(me, fmin, fmax, &mut iymin, &mut iymax)? < 2 {
        return Ok(());
    }
    if dBmin == dBmax {
        dBmin = spectrum[u(iymin)];
        dBmax = dBmin;
        for i in iymin + 1..=iymax {
            if spectrum[u(i)] < dBmin {
                dBmin = spectrum[u(i)];
            } else if spectrum[u(i)] > dBmax {
                dBmax = spectrum[u(i)];
            }
        }
        if dBmin == dBmax {
            dBmin -= 1.0;
            dBmax += 1.0;
        }
    }
    g.Graphics_setWindow(fmin, fmax, dBmin, dBmax)?;
    g.Graphics_setInner();
    let mut clipper = LineSegmentClipper_create(fmin, dBmin, fmax, dBmax);
    let mut x1 = fma((iymin - 1) as f64, me.dy, me.y1);
    let mut y1 = spectrum[u(iymin)];
    for i in iymin + 1..=iymax - 1 {
        let x2 = fma((i - 1) as f64, me.dy, me.y1);
        let y2 = spectrum[u(i)];
        let mut x1c = x1;
        let mut y1c = y1;
        let mut x2c = x2;
        let mut y2c = y2;
        if clipper.clip(&mut x1c, &mut y1c, &mut x2c, &mut y2c) {
            g.Graphics_line(x1c, y1c, x2c, y2c);
        }
        x1 = x2;
        y1 = y2;
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, "Power (dB)");
        g.Graphics_textBottom(true, &format!("{}", format!("Frequency ({})", me.v_getFrequencyUnit())));
    }
    Ok(())
}
pub fn BarkSpectrogram_drawSekeyHansonFilterFunctions(me: &BarkSpectrogram, g: &mut Graphics, xIsHertz: bool, mut fromFilter: i64, mut toFilter: i64, mut zmin: f64, mut zmax: f64, yscale_dB: bool, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    let mut xmin = zmin;
    let mut xmax = zmax;
    if zmin >= zmax {
        zmin = me.ymin;
        zmax = me.ymax;
        xmin = (if xIsHertz { me.v_frequencyToHertz(zmin) } else { zmin });
        xmax = (if xIsHertz { me.v_frequencyToHertz(zmax) } else { zmax });
    }
    if xIsHertz {
        zmin = me.v_hertzToFrequency(xmin);
        zmax = me.v_hertzToFrequency(xmax);
    }
    if ymin >= ymax {
        ymin = (if yscale_dB { -60.0 } else { 0.0 });
        ymax = (if yscale_dB { 0.0 } else { 1.0 });
    }
    fromFilter = if fromFilter <= 0 { 1 } else { fromFilter };
    if toFilter <= 0 || toFilter > me.ny {
        toFilter = me.ny;
    }
    if fromFilter > toFilter {
        fromFilter = 1;
        toFilter = me.ny;
    }
    let n = if xIsHertz { 1000 } else { 500 };
    let mut xz = vec![0.0; (n) as usize];
    let mut xhz = vec![0.0; (n) as usize];
    let mut y = vec![0.0; (n) as usize];
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let dz = (zmax - zmin) / (n - 1) as f64;
    for iz in 1..=n {
        let f = fma((iz - 1) as f64, dz, zmin);
        xz[u(iz)] = f;
        xhz[u(iz)] = me.v_frequencyToHertz(f);
    }
    let mut clipper = LineSegmentClipper_create(xmin, xmax, ymin, ymax);
    for ifilter in fromFilter..=toFilter {
        let zMid = Matrix_rowToY(me, ifilter);
        for iz in 1..=n {
            let z = xz[u(iz)] - (zMid - 0.215);
            let amp = fma(-17.5, sqrt(fma(z, z, 0.196)), fma(-7.5, z, 7.0));
            y[u(iz)] = (if yscale_dB { amp } else { pow(10.0, amp / 10.0) });
        }
        let mut x1 = (if xIsHertz { xhz[u(1)] } else { xz[u(1)] });
        let mut y1 = y[u(1)];
        for iz in 2..=n {
            let x2 = (if xIsHertz { xhz[u(iz)] } else { xz[u(iz)] });
            let y2 = y[u(iz)];
            if isdefined(x1) && isdefined(x2) {
                let mut x1c = x1;
                let mut y1c = y1;
                let mut x2c = x2;
                let mut y2c = y2;
                if clipper.clip(&mut x1c, &mut y1c, &mut x2c, &mut y2c) {
                    g.Graphics_line(x1c, y1c, x2c, y2c);
                }
            }
            x1 = x2;
            y1 = y2;
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        let distance = if yscale_dB { 10.0 } else { 0.5 };
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeftEvery(1.0, distance, true, true, false)?;
        g.Graphics_textLeft(true, if yscale_dB { "Amplitude (dB)" } else { "Amplitude" });
        g.Graphics_textBottom(true, &format!("{}", format!("Frequency ({})", if xIsHertz { "Hz" } else { me.v_getFrequencyUnit() })));
    }
    Ok(())
}
pub fn BandFilterSpectrogram_drawTimeSlice(me: &dyn BandaDibujable, g: &mut Graphics, t: f64, fmin: f64, fmax: f64, min: f64, max: f64, xlabel: &str, garnish: bool) -> R<()> {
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
pub fn MelSpectrogram_drawTriangularFilterFunctions(me: &MelSpectrogram, g: &mut Graphics, xIsHertz: bool, mut fromFilter: i64, mut toFilter: i64, mut zmin: f64, mut zmax: f64, yscale_dB: bool, mut ymin: f64, mut ymax: f64, garnish: bool) -> R<()> {
    let mut xmin = zmin;
    let mut xmax = zmax;
    if zmin >= zmax {
        zmin = me.ymin;
        zmax = me.ymax;
        xmin = if xIsHertz { me.v_frequencyToHertz(zmin) } else { zmin };
        xmax = if xIsHertz { me.v_frequencyToHertz(zmax) } else { zmax };
    }
    if xIsHertz {
        zmin = me.v_hertzToFrequency(xmin);
        zmax = me.v_hertzToFrequency(xmax);
    }
    if ymin >= ymax {
        ymin = if yscale_dB { -60.0 } else { 0.0 };
        ymax = if yscale_dB { 0.0 } else { 1.0 };
    }
    if fromFilter <= 0 {
        fromFilter = 1;
    }
    if toFilter <= 0 || toFilter > me.ny {
        toFilter = me.ny;
    }
    if fromFilter > toFilter {
        fromFilter = 1;
        toFilter = me.ny;
    }
    let n = (if xIsHertz { 1000 } else { 500 });
    let mut xz = vec![0.0; (n) as usize];
    let mut xhz = vec![0.0; (n) as usize];
    let mut y = vec![0.0; (n) as usize];
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    let dz = (zmax - zmin) / (n - 1) as f64;
    for iz in 1..=n {
        let f = fma((iz - 1) as f64, dz, zmin);
        xz[u(iz)] = f;
        xhz[u(iz)] = me.v_frequencyToHertz(f);
    }
    let mut clipper = LineSegmentClipper_create(xmin, xmax, ymin, ymax);
    for ifilter in fromFilter..=toFilter {
        let zc = Matrix_rowToY(me, ifilter);
        let zl = zc - me.dy;
        let zh = zc + me.dy;
        let mut xo1 = 0.0;
        let mut yo1 = 0.0;
        let mut xo2 = 0.0;
        let mut yo2 = 0.0;
        if yscale_dB {
            for iz in 1..=n {
                let z = xz[u(iz)];
                let amp = NUMtriangularfilter_amplitude(zl, zc, zh, z);
                y[u(iz)] = if yscale_dB { (if amp > 0.0 { 20.0 * log10(amp) } else { ymin - 10.0 }) } else { amp };
            }
            let mut x1 = (if xIsHertz { xhz[u(1)] } else { xz[u(1)] });
            let mut y1 = y[u(1)];
            if isdefined(y1) {
                for iz in 1..=n {
                    let mut x2 = (if xIsHertz { xhz[u(iz)] } else { xz[u(iz)] });
                    let y2 = y[u(iz)];
                    if isdefined(y2) {
                        let mut x1c = x1;
                        let mut y1c = y1;
                        let mut x2c = x2;
                        let mut y2c = y2;
                        if clipper.clip(&mut x1c, &mut y1c, &mut x2c, &mut y2c) {
                            g.Graphics_line(x1c, y1c, x2c, y2c);
                        }
                    }
                    x1 = x2;
                    y1 = y2;
                }
            }
        } else {
            let x1 = if xIsHertz { me.v_frequencyToHertz(zl) } else { zl };
            let x2 = if xIsHertz { me.v_frequencyToHertz(zc) } else { zc };
            let mut x1c = x1;
            let mut y1c = 0.0;
            let mut x2c = x2;
            let mut y2c = 1.0;
            if clipper.clip(&mut x1c, &mut y1c, &mut x2c, &mut y2c) {
                g.Graphics_line(x1c, y1c, x2c, y2c);
            }
            let x3 = if xIsHertz { me.v_frequencyToHertz(zh) } else { zh };
            x1c = x2;
            y1c = 1.0;
            x2c = x3;
            y2c = 0.0;
            if clipper.clip(&mut x1c, &mut y1c, &mut x2c, &mut y2c) {
                g.Graphics_line(x1c, y1c, x2c, y2c);
            }
        }
    }
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeftEvery(1.0, if yscale_dB { 10.0 } else { 0.5 }, true, true, false)?;
        g.Graphics_textLeft(true, if yscale_dB { "Amplitude (dB)" } else { "Amplitude" });
        g.Graphics_textBottom(true, &format!("{}", format!("Frequency ({})", (if xIsHertz { "Hz" } else { me.v_getFrequencyUnit() }))));
    }
    Ok(())
}
pub fn BandFilterSpectrogram_PCA_drawComponent(me: &BandFilterSpectrogram, thee: &PCA, g: &mut Graphics, component: i64, dblevel: f64, frequencyOffset: f64, scale: f64, tmin: f64, tmax: f64, fmin: f64, fmax: f64) -> R<()> {
    if !(component > 0 && component <= thee.numberOfEigenvalues) { return throw("Component too large."); }
    let mut fcopy = copia(me);
    alg::BandFilterSpectrogram_equalizeIntensities(&mut fcopy, dblevel);
    let mut mdb = alg::Spectrogram_to_Matrix_dB(&como_espectrograma(&fcopy), BandFilterSpectrogram_DBREF, BandFilterSpectrogram_DBFAC, BandFilterSpectrogram_DBFLOOR)?;
    let mut him = alg::Eigen_Matrix_to_Matrix_projectColumns(thee, &mdb, component)?;
    for j in 1..=me.nx {
        him.z[p(component, j)] = fma(scale, him.z[p(component, j)], frequencyOffset);
    }
    Matrix_drawRows(&him, g, tmin, tmax, component as f64 - 0.5, component as f64 + 0.5, fmin, fmax)?;
    Ok(())
}
pub fn Spectrogram_drawLongTermFlatness(me: &mut Spectrogram, g: &mut Graphics, mut tmin: f64, mut tmax: f64, minimumFlatness_db: f64, longtimeWindow: f64, shorttimeWindow: f64, fmin: f64, fmax: f64, garnish: bool) -> R<()> {
    if !(minimumFlatness_db < 0.0) { return throw("The minimum flatness should be a negative number."); }
    let mut thee = alg::Spectrogram_getLongtermSpectralFlatness(me, longtimeWindow, shorttimeWindow, fmin, fmax)?;
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    let mut itmin = 0;
    let mut itmax = 0;
    Matrix_getWindowSamplesX(me, tmin, tmax, &mut itmin, &mut itmax)?;
    let ymax = 0.0;
    let ymin = minimumFlatness_db;
    g.Graphics_setInner();
    g.Graphics_setWindow(tmin, tmax, ymin, ymax)?;
    g.Graphics_function(thee.z.row(1 as usize), (itmin) as usize, (itmax) as usize, Matrix_columnToX(me, itmin), Matrix_columnToX(&thee, itmax))?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_markLeft(ymin, true, true, false, None);
        g.Graphics_markLeft(ymax, true, true, false, None);
    }
    Ok(())
}
/// Las clases de BandFilterSpectrogram con sus métodos virtuales.
pub trait BandaDibujable: Data { fn f(&self) -> &BandFilterSpectrogram; fn v_frequencyToHertz(&self, f: f64) -> f64 { f } fn v_hertzToFrequency(&self, hertz: f64) -> f64 { hertz } fn v_getFrequencyUnit(&self) -> &'static str { "Hz" } }
impl BandaDibujable for BandFilterSpectrogram { fn f(&self) -> &BandFilterSpectrogram { self } }
impl BandaDibujable for BarkSpectrogram { fn f(&self) -> &BandFilterSpectrogram { self } fn v_frequencyToHertz(&self, f: f64) -> f64 { NUMbarkToHertz(f) } fn v_hertzToFrequency(&self, hertz: f64) -> f64 { NUMhertzToBark(hertz) } fn v_getFrequencyUnit(&self) -> &'static str { "bark" } }
impl BandaDibujable for MelSpectrogram { fn f(&self) -> &BandFilterSpectrogram { self } fn v_frequencyToHertz(&self, f: f64) -> f64 { NUMmelToHertz2(f) } fn v_hertzToFrequency(&self, hertz: f64) -> f64 { NUMhertzToMel2(hertz) } fn v_getFrequencyUnit(&self) -> &'static str { "mel" } }
impl<'a> std::ops::Deref for dyn BandaDibujable + 'a { type Target = BandFilterSpectrogram; fn deref(&self) -> &BandFilterSpectrogram { self.f() } }
/// El molde `(Spectrogram) me` de Praat: las dos clases son una Matrix.
fn como_espectrograma(me: &Matrix) -> Spectrogram { Spectrogram { base: me.clone(), ..Default::default() } }
/// El objeto con sus métodos virtuales, desde cualquier `&dyn Data`.
pub fn banda_dibujable(x: &dyn Data) -> &dyn BandaDibujable {
    let a = x.as_any();
    if let Some(y) = a.downcast_ref::<BarkSpectrogram>() { y } else if let Some(y) = a.downcast_ref::<MelSpectrogram>() { y } else { a.downcast_ref::<BandFilterSpectrogram>().expect("no es un BandFilterSpectrogram") }
}

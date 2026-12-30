// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Spectrogram.cpp. Copyright (C) 1992-2008,2011,2012,2015-2020,2022-2024,2026 Paul Boersma, 2026 yjzxkxdn (colour schemes)
use crate::comun::*;

pub fn Spectrogram_paintInside(me: &Spectrogram, g: &mut Graphics, mut tmin: f64, mut tmax: f64, mut fmin: f64, mut fmax: f64, mut maximum: f64, autoscaling: bool, dynamic: f64, preemphasis_dbPerOctave: f64, dynamicCompression: f64, colourMap: kSpectrogram_colourMap, invertColours: bool) -> R<()> {
    Function_unidirectionalAutowindow(me, &mut tmin, &mut tmax);
    SampledXY_unidirectionalAutowindowY(me, &mut fmin, &mut fmax);
    let mut itmin = 0;
    let mut itmax = 0;
    let mut ifmin = 0;
    let mut ifmax = 0;
    let nt = Matrix_getWindowSamplesX(me, fma(-0.49999, me.dx, tmin), fma(0.49999, me.dx, tmax), &mut itmin, &mut itmax)?;
    let nf = Matrix_getWindowSamplesY(me, fma(-0.49999, me.dy, fmin), fma(0.49999, me.dy, fmax), &mut ifmin, &mut ifmax)?;
    if nt == 0 || nf == 0 {
        return Ok(());
    }
    g.Graphics_setWindow(tmin, tmax, fmin, fmax)?;
    let mut dynamicFactors = vec![0.0; (nt) as usize];
    let mut part = part_MAT(&me.z, ifmin, ifmax, itmin, itmax);
    let ifshift = ifmin - 1;
    for ifreq in 1..=nf {
        let frequency = Matrix_rowToY(me, ifreq + ifshift);
        let preemphasisTerm_db = (preemphasis_dbPerOctave / NUMln2) * log(Melder_clippedLeft(0.0, frequency) / 1000.0 + 1e-308);
        for itime in 1..=nt {
            let psd_pascal2PerHz = part[p(ifreq, itime)];
            let oneByReferencePsd_pascal2 = 1.0 / 4.0e-10;
            let psd_db = fma((10.0 / NUMln10), log(fma(oneByReferencePsd_pascal2, psd_pascal2PerHz, 1e-308)), preemphasisTerm_db);
            if psd_db > dynamicFactors[u(itime)] {
                dynamicFactors[u(itime)] = psd_db;
            }
            part[p(ifreq, itime)] = psd_db;
        }
    }
    if autoscaling {
        maximum = 0.0;
        for itime in 1..=nt {
            if dynamicFactors[u(itime)] > maximum {
                maximum = dynamicFactors[u(itime)];
            }
        }
    }
    for itime in 1..=nt {
        dynamicFactors[u(itime)] = dynamicCompression * (maximum - dynamicFactors[u(itime)]);
        for ifreq in 1..=nf {
            part[p(ifreq, itime)] += dynamicFactors[u(itime)];
        }
    }
    let min_val = maximum - dynamic;
    let max_val = maximum;
    let mut range_val = max_val - min_val;
    if range_val <= 0.0 {
        range_val = 1.0;
    }
    if colourMap == kSpectrogram_colourMap::GREY {
        g.Graphics_image(&filas(&part), Matrix_columnToX(me, itmin as f64 - 0.5), Matrix_columnToX(me, itmax as f64 + 0.5), Matrix_rowToY(me, ifmin as f64 - 0.5), Matrix_rowToY(me, ifmax as f64 + 0.5), min_val, max_val)?;
    } else {
        // invertColours no lo usa el C++ de esta versión.
        let colourMatrix: Vec<Vec<[f64; 4]>> = (1..=nf).map(|ifreq| (1..=nt).map(|itime| {
            let [r, v, a] = getColour(colourMap, max(0.0, min(1.0, (part[p(ifreq, itime)] - min_val) / range_val)));
            [r, v, a, 0.0]
        }).collect()).collect();
        let colourMatrix: Vec<&[[f64; 4]]> = colourMatrix.iter().map(|x| &x[..]).collect();
        g.Graphics_image_colour(&colourMatrix, Matrix_columnToX(me, itmin as f64 - 0.5), Matrix_columnToX(me, itmax as f64 + 0.5), Matrix_rowToY(me, ifmin as f64 - 0.5), Matrix_rowToY(me, ifmax as f64 + 0.5), min_val, max_val)?;
    }
    Ok(())
}
pub fn SpectrogramList_paintInside(me: &SpectrogramList, g: &mut Graphics, mut tmin: f64, mut tmax: f64, mut fmin: f64, mut fmax: f64, mut maximum: f64, autoscaling: bool, dynamic: f64, preemphasis_dbPerOctave: f64, dynamicCompression: f64, colourMap: kSpectrogram_colourMap, invertColours: bool) -> R<()> {
    let thee = como::<Spectrogram>(&*me.items[u(1)]);
    if me.items.len() as i64 != 3 {
        Spectrogram_paintInside(thee, g, tmin, tmax, fmin, fmax, maximum, autoscaling, dynamic, preemphasis_dbPerOctave, dynamicCompression, colourMap, invertColours)?;
        return Ok(());
    }
    Function_unidirectionalAutowindow(thee, &mut tmin, &mut tmax);
    SampledXY_unidirectionalAutowindowY(thee, &mut fmin, &mut fmax);
    let mut itmin = 0;
    let mut itmax = 0;
    let mut ifmin = 0;
    let mut ifmax = 0;
    let nt = Matrix_getWindowSamplesX(thee, fma(-0.49999, thee.dx, tmin), fma(0.49999, thee.dx, tmax), &mut itmin, &mut itmax)?;
    let nf = Matrix_getWindowSamplesY(thee, fma(-0.49999, thee.dy, fmin), fma(0.49999, thee.dy, fmax), &mut ifmin, &mut ifmax)?;
    if nt == 0 || nf == 0 {
        return Ok(());
    }
    g.Graphics_setWindow(tmin, tmax, fmin, fmax)?;
    let mut dynamicFactors = vec![0.0; (nt) as usize];
    let mut part: Vec<MAT> = vec![Default::default(); (1 + 3) as usize];
    if autoscaling {
        maximum = 0.0;
    }
    for ichan in 1..=3 {
        let she = como::<Spectrogram>(&*me.items[u(ichan)]);
        part[u(ichan)] = part_MAT(&she.z, ifmin, ifmax, itmin, itmax);
        let ifshift = ifmin - 1;
        for ifreq in 1..=nf {
            let frequency = Matrix_rowToY(she, ifreq + ifshift);
            let preemphasisTerm_db = (preemphasis_dbPerOctave / NUMln2) * log(Melder_clippedLeft(0.0, frequency) / 1000.0 + 1e-308);
            for itime in 1..=nt {
                let psd_pascal2PerHz = part[u(ichan)][p(ifreq, itime)];
                let oneByReferencePsd_pascal2 = 1.0 / 4.0e-10;
                let psd_db = fma((10.0 / NUMln10), log(fma(oneByReferencePsd_pascal2, psd_pascal2PerHz, 1e-308)), preemphasisTerm_db);
                if psd_db > dynamicFactors[u(itime)] {
                    dynamicFactors[u(itime)] = psd_db;
                }
                part[u(ichan)][p(ifreq, itime)] = psd_db;
            }
        }
        if autoscaling {
            for itime in 1..=nt {
                if dynamicFactors[u(itime)] > maximum {
                    maximum = dynamicFactors[u(itime)];
                }
            }
        }
    }
    for itime in 1..=nt {
        dynamicFactors[u(itime)] = dynamicCompression * (maximum - dynamicFactors[u(itime)]);
    }
    for ichan in 1..=3 {
        for itime in 1..=nt {
            for ifreq in 1..=nf {
                part[u(ichan)][p(ifreq, itime)] += dynamicFactors[u(itime)];
            }
        }
    }
    let color = |c: i64, irow, icol| 1.0 - (part[u(c)][p(irow, icol)] - (maximum - dynamic)) / dynamic;
    let colourMatrix: Vec<Vec<[f64; 4]>> = (1..=nf).map(|i| (1..=nt).map(|j| [color(1, i, j), color(2, i, j), color(3, i, j), 0.0]).collect()).collect();
    let colourMatrix: Vec<&[[f64; 4]]> = colourMatrix.iter().map(|x| &x[..]).collect();
    g.Graphics_image_colour(&colourMatrix, Matrix_columnToX(thee, itmin as f64 - 0.5), Matrix_columnToX(thee, itmax as f64 + 0.5), Matrix_rowToY(thee, ifmin as f64 - 0.5), Matrix_rowToY(thee, ifmax as f64 + 0.5), maximum - dynamic, maximum)?;
    Ok(())
}
pub fn Spectrogram_paint(me: &Spectrogram, g: &mut Graphics, tmin: f64, tmax: f64, fmin: f64, fmax: f64, maximum: f64, autoscaling: bool, dynamic: f64, preemphasis: f64, dynamicCompression: f64, colourMap: kSpectrogram_colourMap, invertColours: bool, garnish: bool) -> R<()> {
    g.Graphics_setInner();
    Spectrogram_paintInside(me, g, tmin, tmax, fmin, fmax, maximum, autoscaling, dynamic, preemphasis, dynamicCompression, colourMap, invertColours)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, "Frequency (Hz)");
    }
    Ok(())
}
pub fn SpectrogramList_paint(me: &SpectrogramList, g: &mut Graphics, tmin: f64, tmax: f64, fmin: f64, fmax: f64, maximum: f64, autoscaling: bool, dynamic: f64, preemphasis: f64, dynamicCompression: f64, colourMap: kSpectrogram_colourMap, invertColours: bool, garnish: bool) -> R<()> {
    g.Graphics_setInner();
    SpectrogramList_paintInside(me, g, tmin, tmax, fmin, fmax, maximum, autoscaling, dynamic, preemphasis, dynamicCompression, colourMap, invertColours)?;
    g.Graphics_unsetInner();
    if garnish {
        g.Graphics_drawInnerBox();
        g.Graphics_textBottom(true, "Time (s)");
        g.Graphics_marksBottom(2, true, true, false);
        g.Graphics_marksLeft(2, true, true, false);
        g.Graphics_textLeft(true, "Frequency (Hz)");
    }
    Ok(())
}

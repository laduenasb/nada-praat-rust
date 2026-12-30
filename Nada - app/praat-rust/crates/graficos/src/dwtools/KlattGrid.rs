// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/KlattGrid.cpp. Copyright (C) 2008-2023 David Weenink, 2015,2017,2022-2026 Paul Boersma
use crate::comun::*;

pub fn scaleRelativeAndAccumulatedWidths(relativeWidths: &mut [f64], accumulatedWidths: &mut [f64], totalWidth: f64) {
    let rsum = NUMsum(relativeWidths);
    if rsum == 0.0 {
        return;
    }
    let widthUnit = totalWidth / rsum;
    let mut accumulatedWidth = 0.0;
    for i in 1..=relativeWidths.len() as i64 {
        relativeWidths[u(i)] *= widthUnit;
        accumulatedWidth += relativeWidths[u(i)];
        accumulatedWidths[u(i)] = accumulatedWidth;
    }
}
pub fn connections_create(numberOfConnections: i64) -> R<connections> {
    Ok(connections { numberOfConnections, x: vec![0.0; numberOfConnections as usize], y: vec![0.0; numberOfConnections as usize] })
}
pub fn NUMcircle_radial_intersection_sq(x: f64, y: f64, r: f64, xp: f64, yp: f64, xi: &mut f64, yi: &mut f64) {
    let dx = xp - x;
    let dy = yp - y;
    let d = hypot(dx, dy);
    if d > 0.0 {
        *xi = x + dx * r / d;
        *yi = y + dy * r / d;
    } else {
        *yi = undefined;
        *xi = *yi;
    }
}
pub fn summer_draw(g: &mut Graphics, x: f64, mut y: f64, r: f64, alternating: bool) {
    g.Graphics_setLineWidth(2.0);
    g.Graphics_circle(x, y, r);
    let dy = 3.0 * r / 4.0;
    if alternating {
        y += r / 4.0;
    }
    g.Graphics_line(x, y + r / 2.0, x, y - r / 2.0);
    g.Graphics_line(x - r / 2.0, y, x + r / 2.0, y);
    if alternating {
        g.Graphics_line(x - r / 2.0, y - dy, x + r / 2.0, y - dy);
    }
}
pub fn _summer_drawConnections(g: &mut Graphics, x: f64, y: f64, r: f64, thee: &connections, arrow: bool, alternating: bool, horizontalFraction: f64) {
    summer_draw(g, x, y, r, alternating);
    for i in 1..=thee.numberOfConnections {
        let yp = thee.y[u(i)];
        let mut xto = 0.0;
        let mut yto = 0.0;
        let mut xp = thee.x[u(i)];
        if horizontalFraction > 0.0 {
            let dx = x - xp;
            if dx > 0.0 {
                xp = fma(horizontalFraction, dx, xp);
                g.Graphics_line(thee.x[u(i)], yp, xp, yp);
            }
        }
        NUMcircle_radial_intersection_sq(x, y, r, xp, yp, &mut xto, &mut yto);
        if isundef(xto) || isundef(yto) {
            continue;
        }
        if arrow {
            g.Graphics_arrow(xp, yp, xto, yto);
        } else {
            g.Graphics_line(xp, yp, xto, yto);
        }
    }
}
pub fn summer_drawConnections(g: &mut Graphics, x: f64, y: f64, r: f64, thee: &connections, arrow: bool, horizontalFraction: f64) {
    _summer_drawConnections(g, x, y, r, &thee, arrow, false, horizontalFraction);
}
pub fn alternatingSummer_drawConnections(g: &mut Graphics, x: f64, y: f64, r: f64, thee: &connections, arrow: bool, horizontalFraction: f64) {
    _summer_drawConnections(g, x, y, r, thee, arrow, true, horizontalFraction);
}
pub fn drawLinesInBox(g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, lines: &[Option<String>]) {
    g.Graphics_rectangle(xmin, xmax, ymin, ymax);
    let dy = (ymax - ymin) / (lines.len() as i64) as f64;
    let x = (xmax + xmin) / 2.0;
    let mut y = fma(-0.5, dy, ymax);
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    let mut iline = 1;
    while iline <= lines.len() as i64 {
        g.Graphics_text(x, y, s(&lines[u(iline)]));
        iline += 1; y -= dy;
    }
}
pub fn PhonationGrid_draw_inside(me: &PhonationGrid, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, mut dy: f64, mut out_y: Option<&mut f64>) -> R<()> {
    me;
    let mut relativeWidths = vec![1.0, 0.5, 1.0, 0.5, 0.5];
    let mut accumulatedWidths = vec![0.0; (5) as usize];
    let oldFontSize = g.Graphics_inqFontSize();
    let mut thee = connections_create(2)?;
    scaleRelativeAndAccumulatedWidths(&mut relativeWidths, &mut accumulatedWidths, xmax - xmin);
    dy = (ymax - ymin) / (1.0 + (if dy < 0.0 { 0.0 } else { dy }) + 1.0);
    let mut x1 = xmin;
    let mut x2 = x1 + relativeWidths[u(1)];
    let mut y2 = ymax;
    let mut y1 = y2 - dy;
    let mut voicingText = vec![Some("Voicing".to_string())];
    let newFontSize = Graphics_getFontSizeInsideBox(g, relativeWidths[u(1)], dy, 7.0, 1.5);
    if newFontSize < oldFontSize {
        g.Graphics_setFontSize(newFontSize);
    }
    drawLinesInBox(g, x1, x2, y1, y2, &voicingText);
    x1 = x2;
    x2 = x1 + relativeWidths[u(2)];
    let mut ymid = (y1 + y2) / 2.0;
    g.Graphics_line(x1, ymid, x2, ymid);
    x1 = x2;
    x2 = x1 + relativeWidths[u(3)];
    let mut tiltText = vec![Some("Tilt".to_string())];
    drawLinesInBox(g, x1, x2, y1, y2, &tiltText);
    thee.x[u(1)] = x2;
    thee.y[u(1)] = ymid;
    y2 = fma(-0.5, dy, y1);
    y1 = y2 - dy;
    ymid = (y1 + y2) / 2.0;
    x2 = xmin + accumulatedWidths[u(3)];
    x1 = fma(-1.5, relativeWidths[u(3)], x2);
    let mut aspirationText = vec![Some("Aspiration".to_string())];
    drawLinesInBox(g, x1, x2, y1, y2, &aspirationText);
    thee.x[u(2)] = x2;
    thee.y[u(2)] = ymid;
    let r = relativeWidths[u(5)] / 2.0;
    let xs = xmax - r;
    let ys = (ymax + ymin) / 2.0;
    let arrow = true;
    summer_drawConnections(g, xs, ys, r, &thee, arrow, 0.4);
    g.Graphics_setFontSize(oldFontSize);
    if let Some(out_y) = out_y.as_deref_mut() {
        *out_y = ys;
    }
    Ok(())
}
pub fn PhonationGrid_draw(me: &PhonationGrid, g: &mut Graphics) -> R<()> {
    let xmin = 0.0;
    let xmax2 = 0.9;
    let xmax = 1.0;
    let ymin = 0.0;
    let ymax = 1.0;
    let dy = 0.5;
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    let mut yout = 0.0;
    PhonationGrid_draw_inside(me, g, xmin, xmax2, ymin, ymax, dy, Some(&mut yout))?;
    g.Graphics_arrow(xmax2, yout, xmax, yout);
    g.Graphics_unsetInner();
    Ok(())
}
pub fn VocalTractGrid_CouplingGrid_drawCascade_inplace(me: &VocalTractGrid, thee: Option<&CouplingGrid>, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, mut out_yin: Option<&mut f64>, mut out_yout: Option<&mut f64>) {
    let numberOfOralFormants = me.oral_formants.as_ref().unwrap().formants.at.len() as i64;
    let numberOfNasalFormants = me.nasal_formants.as_ref().unwrap().formants.at.len() as i64;
    let numberOfNasalAntiFormants = me.nasal_antiformants.as_ref().unwrap().formants.at.len() as i64;
    let numberOfTrachealFormants = thee.map_or(0, |t| t.tracheal_formants.as_ref().unwrap().formants.at.len() as i64);
    let numberOfTrachealAntiFormants = thee.map_or(0, |t| t.tracheal_antiformants.as_ref().unwrap().formants.at.len() as i64);
    let ddx = 0.2;
    let ymid = (ymin + ymax) / 2.0;
    let mut text = vec![Some("TF".to_string()), Some("TAF".to_string()), Some("NF".to_string()), Some("NAF".to_string()), None];
    let mut nf = vec![numberOfTrachealFormants, numberOfTrachealAntiFormants, numberOfNasalFormants, numberOfNasalAntiFormants, numberOfOralFormants];
    let mut sectionText = vec![None; 3];
    let mut ff: String = Default::default();
    let mut fb: String = Default::default();
    let mut nsx = 0;
    if let Some(out_yin) = out_yin.as_deref_mut() {
        *out_yin = ymid;
    }
    if let Some(out_yout) = out_yout.as_deref_mut() {
        *out_yout = ymid;
    }
    let numberOfFilters = numberOfNasalFormants + numberOfNasalAntiFormants + numberOfTrachealFormants + numberOfTrachealAntiFormants + numberOfOralFormants;
    let mut x1 = 0.0;
    let mut x2 = 0.0;
    if numberOfFilters == 0 {
        g.Graphics_line(xmin, ymid, xmax, ymid);
        return;
    }
    for isection in 1..=nf.len() as i64 {
        if nf[u(isection)] > 0 {
            nsx += 1;
        }
    }
    let dx = (xmax - xmin) / (numberOfFilters + 1) as f64;
    let boxWidth = (xmax - xmin) / fma((nsx - 1) as f64, ddx, (numberOfFilters + 1) as f64);
    let oldFontSize = g.Graphics_inqFontSize();
    let newFontSize = Graphics_getFontSizeInsideBox(g, boxWidth, ymax - ymin, 4.0, 4.0);
    if newFontSize < oldFontSize {
        g.Graphics_setFontSize(newFontSize);
    }
    x1 = xmin;
    for isection in 1..=nf.len() as i64 {
        let numberOfFormants = nf[u(isection)];
        if numberOfFormants == 0 {
            continue;
        }
        sectionText[u(1)] = text[u(isection)].clone();
        for i in 1..=numberOfFormants {
            ff = format!("F{}", i);
            fb = format!("B{}", i);
            sectionText[u(2)] = Some(ff);
            sectionText[u(3)] = Some(fb);
            x2 = x1 + boxWidth;
            drawLinesInBox(g, x1, x2, ymin, ymax, &sectionText);
            x1 += dx;
        }
        x1 = fma(ddx, dx, x1);
        g.Graphics_line(x2, ymid, x1, ymid);
    }
    if x1 < xmax {
        g.Graphics_line(x1, ymid, xmax, ymid);
    }
    g.Graphics_setFontSize(oldFontSize);
}
pub fn VocalTractGrid_CouplingGrid_drawParallel_inplace(me: &VocalTractGrid, thee: Option<&CouplingGrid>, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, mut dy: f64, mut out_yin: Option<&mut f64>, mut out_yout: Option<&mut f64>) -> R<()> {
    let numberOfNasalFormants = me.nasal_formants.as_ref().unwrap().formants.at.len() as i64;
    let numberOfOralFormants = me.oral_formants.as_ref().unwrap().formants.at.len() as i64;
    let numberOfTrachealFormants = thee.map_or(0, |t| t.tracheal_formants.as_ref().unwrap().formants.at.len() as i64);
    let numberOfFormants = numberOfNasalFormants + numberOfOralFormants + numberOfTrachealFormants;
    let numberOfUpperPartFormants = numberOfNasalFormants + (if numberOfOralFormants > 0 { 1 } else { 0 });
    let numberOfLowerPartFormants = numberOfFormants - numberOfUpperPartFormants;
    let text = [Some("Nasal".to_string()), Some(String::new()), Some(String::new()), Some("Tracheal".to_string())];
    let mut nffrom = [1, 1, 2, 1];
    let mut nfto = [numberOfNasalFormants, (if numberOfOralFormants > 0 { 1 } else { 0 }), numberOfOralFormants, numberOfTrachealFormants];
    let mut relativeWidths = vec![0.3, 0.2, 1.5, 0.5, 0.5, 1.0, 0.5, 0.5];
    let mut accumulatedWidths = vec![0.0; (relativeWidths.len() as i64) as usize];
    let mut fba: String = Default::default();
    scaleRelativeAndAccumulatedWidths(&mut relativeWidths, &mut accumulatedWidths, xmax - xmin);
    let mut y1 = 0.0;
    let mut y2 = 0.0;
    if numberOfFormants == 0 {
        y2 = (ymin + ymax) / 2.0;
        y1 = y2;
        g.Graphics_line(xmin, y1, xmax, y1);
        if let Some(out_yin) = out_yin.as_deref_mut() {
            *out_yin = y1;
        }
        if let Some(out_yout) = out_yout.as_deref_mut() {
            *out_yout = y2;
        }
        return Ok(());
    }
    let ddy = (if dy < 0.0 { 0.0 } else { dy });
    dy = (ymax - ymin) / fma(numberOfFormants as f64, (1.0 + ddy), -ddy);
    let mut local_in = connections_create(numberOfFormants)?;
    let mut local_out = connections_create(numberOfFormants)?;
    let mut x1 = xmin + accumulatedWidths[u(5)];
    let mut x2 = x1 + relativeWidths[u(6)];
    y2 = ymax;
    let x3 = xmin + accumulatedWidths[u(4)];
    let mut ic = 0;
    let mut fbLines = vec![None; 2];
    let numberOfCharacters = 9.0 + (if numberOfOralFormants < 10 { 0 } else { 3 }) as f64;
    let oldFontSize = g.Graphics_inqFontSize();
    let fontSizeFormants = Graphics_getFontSizeInsideBox(g, relativeWidths[u(6)], dy, numberOfCharacters, 2.5);
    let fontSizePreEmphasis = Graphics_getFontSizeInsideBox(g, relativeWidths[u(3)], dy, 13.0, 1.5);
    let newFontSize = min(fontSizePreEmphasis, fontSizeFormants);
    if newFontSize < oldFontSize {
        g.Graphics_setFontSize(newFontSize);
    }
    for isection in 1..=nffrom.len() as i64 {
        let mut ifrom = nffrom[u(isection)];
        let ito = nfto[u(isection)];
        if ito < ifrom {
            continue;
        }
        fbLines[u(1)] = text[u(isection)].clone();
        for i in ifrom..=ito {
            y1 = y2 - dy;
            let ymid = (y1 + y2) / 2.0;
            let fi = &ftoa::integer(i);
            fba = format!("A{} F{} B{}", fi, fi, fi);
            fbLines[u(2)] = Some(fba);
            drawLinesInBox(g, x1, x2, y1, y2, &fbLines);
            g.Graphics_line(x3, ymid, x1, ymid);
            ic += 1;
            local_in.x[u(ic)] = x3;
            local_out.x[u(ic)] = x2;
            local_out.y[u(ic)] = ymid;
            local_in.y[u(ic)] = local_out.y[u(ic)];
            y2 = fma(-0.5, dy, y1);
        }
    }
    ic = 0;
    x1 = local_in.y[u(1)];
    if numberOfUpperPartFormants > 0 {
        x1 = local_in.x[u(numberOfUpperPartFormants)];
        y1 = local_in.y[u(numberOfUpperPartFormants)];
        if numberOfUpperPartFormants > 1 {
            g.Graphics_line(x1, y1, local_in.x[u(1)], local_in.y[u(1)]);
        }
        x2 = xmin;
        if numberOfLowerPartFormants > 0 {
            x2 += relativeWidths[u(1)];
        }
        g.Graphics_line(x1, y1, x2, y1);
    }
    if numberOfLowerPartFormants > 0 {
        let ifrom = numberOfUpperPartFormants + 1;
        x1 = local_in.x[u(ifrom)];
        y1 = local_in.y[u(ifrom)];
        if numberOfLowerPartFormants > 1 {
            g.Graphics_line(x1, y1, local_in.x[u(numberOfFormants)], local_in.y[u(numberOfFormants)]);
        }
        x2 = xmin + accumulatedWidths[u(3)];
        g.Graphics_line(x1, y1, x2, y1);
        x1 = xmin + accumulatedWidths[u(2)];
        let mut preEmphasisLine = vec![Some("Pre-emphasis".to_string())];
        drawLinesInBox(g, x1, x2, fma(0.5, dy, y1), fma(-0.5, dy, y1), &preEmphasisLine);
        x2 = x1;
        if numberOfUpperPartFormants > 0 {
            x2 = xmin + relativeWidths[u(1)];
            y2 = y1;
            g.Graphics_line(x1, y1, x2, y1);
            y1 = fma((1.0 + ddy), dy, y1);
            g.Graphics_line(x2, y2, x2, y1);
            y1 = fma(-(0.5 * (1.0 + ddy)), dy, y1);
        }
        g.Graphics_line(xmin, y1, x2, y1);
    }
    let r = relativeWidths[u(8)] / 2.0;
    x2 = xmax - r;
    y2 = (ymin + ymax) / 2.0;
    alternatingSummer_drawConnections(g, x2, y2, r, &local_out, true, 0.4);
    g.Graphics_setFontSize(oldFontSize);
    if let Some(out_yin) = out_yin.as_deref_mut() {
        *out_yin = y1;
    }
    if let Some(out_yout) = out_yout.as_deref_mut() {
        *out_yout = y2;
    }
    Ok(())
}
pub fn VocalTractGrid_CouplingGrid_draw_inside(me: &VocalTractGrid, thee: Option<&CouplingGrid>, g: &mut Graphics, filterModel: kKlattGridFilterModel, xmin: f64, xmax: f64, ymin: f64, ymax: f64, dy: f64, out_yin: &mut f64, out_yout: &mut f64) -> R<()> {
    if filterModel == kKlattGridFilterModel::CASCADE {
        VocalTractGrid_CouplingGrid_drawCascade_inplace(me, thee, g, xmin, xmax, ymin, ymax, Some(out_yin), Some(out_yout));
    } else if filterModel == kKlattGridFilterModel::PARALLEL {
        VocalTractGrid_CouplingGrid_drawParallel_inplace(me, thee, g, xmin, xmax, ymin, ymax, dy, Some(out_yin), Some(out_yout))?;
    } else {}
    Ok(())
}
pub fn VocalTractGrid_CouplingGrid_draw(me: &VocalTractGrid, thee: Option<&CouplingGrid>, g: &mut Graphics, filterModel: kKlattGridFilterModel) -> R<()> {
    let xmin = 0.0;
    let xmin1 = 0.05;
    let xmax1 = 0.95;
    let xmax = 1.0;
    let ymin = 0.0;
    let ymax = 1.0;
    let dy = 0.5;
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    g.Graphics_setLineWidth(2.0);
    let mut yin = 0.0;
    let mut yout = 0.0;
    VocalTractGrid_CouplingGrid_draw_inside(me, thee, g, filterModel, xmin1, xmax1, ymin, ymax, dy, &mut yin, &mut yout)?;
    g.Graphics_line(xmin, yin, xmin1, yin);
    g.Graphics_arrow(xmax1, yout, xmax, yout);
    g.Graphics_unsetInner();
    Ok(())
}
pub fn FricationGrid_draw_inside(me: &FricationGrid, g: &mut Graphics, xmin: f64, xmax: f64, ymin: f64, ymax: f64, mut dy: f64, mut yout: Option<&mut f64>) -> R<()> {
    let numberOfFormants = me.frication_formants.as_ref().unwrap().formants.at.len() as i64;
    let numberOfParts = numberOfFormants + (if numberOfFormants > 1 { 0 } else { 1 });
    let mut relativeWidths = vec![2.0, 0.6, 1.5, 0.6, 0.5];
    let mut accumulatedWidths = vec![0.0; (relativeWidths.len() as i64) as usize];
    let mut x1 = 0.0;
    let mut y1 = 0.0;
    let mut x2 = 0.0;
    let mut y2 = 0.0;
    let mut x3 = 0.0;
    let ymid = (ymin + ymax) / 2.0;
    let oldFontSize = g.Graphics_inqFontSize();
    scaleRelativeAndAccumulatedWidths(&mut relativeWidths, &mut accumulatedWidths, xmax - xmin);
    dy = max(dy, 0.0);
    dy = (ymax - ymin) / fma(numberOfParts as f64, (1.0 + dy), -dy);
    let mut conex = connections_create(numberOfParts)?;
    x1 = xmin;
    x2 = x1 + relativeWidths[u(1)];
    y1 = fma(-0.5, dy, ymid);
    y2 = y1 + dy;
    let fontSizeFrication = Graphics_getFontSizeInsideBox(g, relativeWidths[u(1)], dy, 10.0, 2.0);
    let fontSizeFormants = Graphics_getFontSizeInsideBox(g, relativeWidths[u(3)], dy, 9.0, 1.5);
    let newFontSize = min(fontSizeFrication, fontSizeFormants);
    if newFontSize < oldFontSize {
        g.Graphics_setFontSize(newFontSize);
    }
    let mut fricationNoise = vec![Some("Frication".to_string()), Some("noise".to_string())];
    drawLinesInBox(g, x1, x2, y1, y2, &fricationNoise);
    x1 = x2;
    x2 = x1 + relativeWidths[u(2)] / 2.0;
    g.Graphics_line(x1, ymid, x2, ymid);
    g.Graphics_line(x2, ymax - dy / 2.0, x2, ymin + dy / 2.0);
    x3 = x2;
    x1 = xmin + accumulatedWidths[u(2)];
    x2 = x1 + relativeWidths[u(3)];
    y2 = ymax;
    let mut fba: String = Default::default();
    let mut fbai = vec![None];
    for i in 1..=numberOfParts {
        let fi = &ftoa::integer(i + 1);
        y1 = y2 - dy;
        if i < numberOfParts {
            fba = format!("A{} F{} B{}", fi, fi, fi);
        } else {
            fba = "Bypass".to_string();
        }
        fbai[u(1)] = Some(fba);
        drawLinesInBox(g, x1, x2, y1, y2, &fbai);
        let ymidi = (y1 + y2) / 2.0;
        g.Graphics_line(x3, ymidi, x1, ymidi);
        conex.x[u(i)] = x2;
        conex.y[u(i)] = ymidi;
        y2 = fma(-0.5, dy, y1);
    }
    let r = relativeWidths[u(5)] / 2.0;
    let xs = xmax - r;
    let ys = ymid;
    if numberOfParts > 1 {
        alternatingSummer_drawConnections(g, xs, ys, r, &conex, true, 0.4);
    } else {
        g.Graphics_line(conex.x[u(1)], conex.y[u(1)], xs + r, ys);
    }
    g.Graphics_setFontSize(oldFontSize);
    if let Some(yout) = yout.as_deref_mut() {
        *yout = ys;
    }
    Ok(())
}
pub fn FricationGrid_draw(me: &FricationGrid, g: &mut Graphics) -> R<()> {
    let xmin = 0.0;
    let xmax = 1.0;
    let xmax2 = 0.9;
    let ymin = 0.0;
    let ymax = 1.0;
    let dy = 0.5;
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    g.Graphics_setLineWidth(2.0);
    let mut yout = 0.0;
    FricationGrid_draw_inside(me, g, xmin, xmax2, ymin, ymax, dy, Some(&mut yout))?;
    g.Graphics_arrow(xmax2, yout, xmax, yout);
    g.Graphics_unsetInner();
    Ok(())
}
pub fn _KlattGrid_queryParallelSplit(me: &KlattGrid, dy: f64, mut out_y: Option<&mut f64>, mut out_y1: Option<&mut f64>) {
    let ny = me.vocalTract.as_ref().unwrap().nasal_formants.as_ref().unwrap().formants.at.len() as i64 + me.vocalTract.as_ref().unwrap().oral_formants.as_ref().unwrap().formants.at.len() as i64 + me.coupling.as_ref().unwrap().tracheal_formants.as_ref().unwrap().formants.at.len() as i64;
    let n1 = me.vocalTract.as_ref().unwrap().nasal_formants.as_ref().unwrap().formants.at.len() as i64 + (if me.vocalTract.as_ref().unwrap().oral_formants.as_ref().unwrap().formants.at.len() as i64 > 0 { 1 } else { 0 });
    let n2 = ny - n1;
    let mut y = 0.0;
    let mut y1 = 0.0;
    if ny != 0 {
        y = fma((ny - 1) as f64, dy, ny as f64);
        if n1 == 0 {
            y1 = 0.5;
        } else if n2 == 0 {
            y1 = y - 0.5;
        } else {
            y1 = fma(0.5, dy, fma((n1 - 1) as f64, dy, n1 as f64));
        }
    }
    if let Some(out_y) = out_y.as_deref_mut() {
        *out_y = y;
    }
    if let Some(out_y1) = out_y1.as_deref_mut() {
        *out_y1 = y1;
    }
    return;
}
pub fn getYpositions(h1: f64, h2: f64, h3: f64, h4: f64, h5: f64, fractionOverlap: f64, mut out_dy: Option<&mut f64>, mut out_ymin1: Option<&mut f64>, mut out_ymax1: Option<&mut f64>, mut out_ymin2: Option<&mut f64>, mut out_ymax2: Option<&mut f64>, mut out_ymin3: Option<&mut f64>, mut out_ymax3: Option<&mut f64>) {
    let mut h = 0.0;
    let h13 = (if h1 > h3 { h1 } else { h3 });
    if h2 >= h4 {
        h = h13 + h2 + h5;
    } else {
        let mut maximumOverlap3 = fractionOverlap * h5;
        if maximumOverlap3 < h1 + h2 {
            maximumOverlap3 = 0.0;
        } else if maximumOverlap3 > h4 - h2 {
            maximumOverlap3 = h4 - h2;
        }
        h = h13 + h4 + h5 - maximumOverlap3;
    }
    let dy = 1.0 / (1.1 * h);
    let ymin1 = fma(-(h13 + h2), dy, 1.0);
    let ymax1 = fma((h1 + h2), dy, ymin1);
    let ymin2 = fma(-(h13 + h4), dy, 1.0);
    let ymax2 = fma((h3 + h4), dy, ymin2);
    let ymin3 = 0.0;
    let ymax3 = h5 * dy;
    if let Some(out_dy) = out_dy.as_deref_mut() {
        *out_dy = dy;
    }
    if let Some(out_ymin1) = out_ymin1.as_deref_mut() {
        *out_ymin1 = ymin1;
    }
    if let Some(out_ymax1) = out_ymax1.as_deref_mut() {
        *out_ymax1 = ymax1;
    }
    if let Some(out_ymin2) = out_ymin2.as_deref_mut() {
        *out_ymin2 = ymin2;
    }
    if let Some(out_ymax2) = out_ymax2.as_deref_mut() {
        *out_ymax2 = ymax2;
    }
    if let Some(out_ymin3) = out_ymin3.as_deref_mut() {
        *out_ymin3 = ymin3;
    }
    if let Some(out_ymax3) = out_ymax3.as_deref_mut() {
        *out_ymax3 = ymax3;
    }
}
pub fn KlattGrid_drawVocalTract(me: &KlattGrid, g: &mut Graphics, filterModel: kKlattGridFilterModel, withTrachea: i64) -> R<()> {
    VocalTractGrid_CouplingGrid_draw(me.vocalTract.as_ref().unwrap(), if withTrachea != 0 { me.coupling.as_deref() } else { None }, g, filterModel)?;
    Ok(())
}
pub fn KlattGrid_draw(me: &KlattGrid, g: &mut Graphics, filterModel: kKlattGridFilterModel) -> R<()> {
    let xmin = 0.0;
    let xmax = 1.0;
    let ymin = 0.0;
    let ymax = 1.0;
    let xmax2 = 0.90;
    let xmax3 = 0.95;
    let dy_phonation = 0.5;
    let dy_vocalTract_p = 0.5;
    let dy_frication = 0.5;
    let mut tf = connections_create(2)?;
    g.Graphics_setInner();
    g.Graphics_setWindow(xmin, xmax, ymin, ymax)?;
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    g.Graphics_setLineWidth(2.0);
    let nff = me.frication.as_ref().unwrap().frication_formants.as_ref().unwrap().formants.at.len() as i64 - 1 + 1;
    let yh_frication = (if nff > 0 { fma((nff - 1) as f64, dy_frication, nff as f64) } else { 1.0 });
    let yh_phonation = 1.0 + dy_phonation + 1.0;
    let mut yout_phonation = 0.0;
    let mut yout_frication = 0.0;
    let mut yout_vocalTract = 0.0;
    let mut height_phonation = 0.3;
    let mut dy = height_phonation / yh_phonation;
    let mut xs1 = 0.0;
    let mut xs2 = 0.0;
    let mut ys1 = 0.0;
    let mut ys2 = 0.0;
    let mut xf1 = 0.0;
    let mut xf2 = 0.0;
    let mut yf1 = 0.0;
    let mut yf2 = 0.0;
    let mut xp1 = 0.0;
    let mut xp2 = 0.0;
    let mut yp1 = 0.0;
    let mut yp2 = 0.0;
    let mut xc1 = 0.0;
    let mut xc2 = 0.0;
    let mut yc1 = 0.0;
    let mut yc2 = 0.0;
    let mut relativeWidths = vec![1.75, 0.125, 3.0, 0.25, 0.125];
    let mut accumulatedWidths = vec![0.0; (relativeWidths.len() as i64) as usize];
    scaleRelativeAndAccumulatedWidths(&mut relativeWidths, &mut accumulatedWidths, xmax2 - xmin);
    if filterModel == kKlattGridFilterModel::CASCADE {
        height_phonation = yh_phonation / (yh_phonation + yh_frication);
        if height_phonation < 0.3 {
            height_phonation = 0.3;
        }
        dy = height_phonation / yh_phonation;
        xs1 = xmin;
        xs2 = xs1 + relativeWidths[u(1)];
        ys2 = ymax;
        ys1 = ys2 - height_phonation;
        PhonationGrid_draw_inside(me.phonation.as_ref().unwrap(), g, xs1, xs2, ys1, ys2, dy_phonation, Some(&mut yout_phonation))?;
        xc1 = xmin + accumulatedWidths[u(2)];
        xc2 = xc1 + relativeWidths[u(3)];
        yc2 = yout_phonation + dy / 2.0;
        yc1 = yc2 - dy;
        let mut yin_vocalTract_cascade = 0.0;
        VocalTractGrid_CouplingGrid_drawCascade_inplace(me.vocalTract.as_ref().unwrap(), me.coupling.as_deref(), g, xc1, xc2, yc1, yc2, Some(&mut yin_vocalTract_cascade), Some(&mut yout_vocalTract));
        tf.x[u(1)] = xc2;
        tf.y[u(1)] = yout_vocalTract;
        g.Graphics_line(xs2, yout_phonation, xc1, yin_vocalTract_cascade);
        xf1 = xmin + accumulatedWidths[u(2)];
        xf2 = xf1 + relativeWidths[u(3)];
        yf2 = ymax - height_phonation;
        yf1 = 0.0;
        FricationGrid_draw_inside(me.frication.as_ref().unwrap(), g, xf1, xf2, yf1, yf2, dy_frication, Some(&mut yout_frication))?;
    } else {
        let mut yf_parallel = 0.0;
        let mut yh_parallel = 0.0;
        let mut yh_overlap = 0.3;
        let mut yin_vocalTract_parallel = 0.0;
        _KlattGrid_queryParallelSplit(me, dy_vocalTract_p, Some(&mut yh_parallel), Some(&mut yf_parallel));
        if yh_parallel == 0.0 {
            yh_parallel = yh_phonation;
            yf_parallel = yh_parallel / 2.0;
            yh_overlap = -0.1;
        }
        height_phonation = yh_phonation / (yh_phonation + yh_frication);
        if height_phonation < 0.3 {
            height_phonation = 0.3;
        }
        xs1 = xmin;
        xs2 = xs1 + relativeWidths[u(1)];
        let h1 = yh_phonation / 2.0;
        let h2 = h1;
        let h3 = yf_parallel;
        let h4 = yh_parallel - h3;
        let h5 = yh_frication;
        getYpositions(h1, h2, h3, h4, h5, yh_overlap, Some(&mut dy), Some(&mut ys1), Some(&mut ys2), Some(&mut yp1), Some(&mut yp2), Some(&mut yf1), Some(&mut yf2));
        PhonationGrid_draw_inside(me.phonation.as_ref().unwrap(), g, xs1, xs2, ys1, ys2, dy_phonation, Some(&mut yout_phonation))?;
        xp1 = xmin + accumulatedWidths[u(2)];
        xp2 = xp1 + relativeWidths[u(3)];
        VocalTractGrid_CouplingGrid_drawParallel_inplace(me.vocalTract.as_ref().unwrap(), me.coupling.as_deref(), g, xp1, xp2, yp1, yp2, dy_vocalTract_p, Some(&mut yin_vocalTract_parallel), Some(&mut yout_vocalTract))?;
        tf.x[u(1)] = xp2;
        tf.y[u(1)] = yout_vocalTract;
        g.Graphics_line(xs2, yout_phonation, xp1, yin_vocalTract_parallel);
        xf1 = xmin;
        xf2 = fma(0.55, (relativeWidths[u(2)] + accumulatedWidths[u(3)]), xf1);
        FricationGrid_draw_inside(me.frication.as_ref().unwrap(), g, xf1, xf2, yf1, yf2, dy_frication, Some(&mut yout_frication))?;
    }
    tf.x[u(2)] = xf2;
    tf.y[u(2)] = yout_frication;
    let r = (xmax3 - xmax2) / 2.0;
    let xs = xmax2 + r / 2.0;
    let ys = (yout_vocalTract + yout_frication) / 2.0;
    summer_drawConnections(g, xs, ys, r, &tf, true, 0.6);
    g.Graphics_arrow(xs + r, ys, xmax, ys);
    g.Graphics_unsetInner();
    Ok(())
}

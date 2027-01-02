// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/FormantModelerList.cpp. Copyright (C) 2020 David Weenink
use crate::comun::*;

pub fn getMatrixGridLayout(numberOfModels: i64, mut out_numberOfRows: Option<&mut i64>, mut out_numberOfColums: Option<&mut i64>) -> R<()> {
    let mut ncol = 1;
    let mut nrow = 3;
    if numberOfModels > 3 {
        nrow = 1 + Melder_ifloor(sqrt(numberOfModels as f64 - 0.5))?;
        ncol = 1 + Melder_ifloor(((numberOfModels - 1) / nrow) as f64)?;
    }
    if let Some(out_numberOfRows) = out_numberOfRows.as_deref_mut() {
        *out_numberOfRows = nrow;
    }
    if let Some(out_numberOfColums) = out_numberOfColums.as_deref_mut() {
        *out_numberOfColums = ncol;
    }
    Ok(())
}
pub fn FormantModelerList_getMatrixGridLayout(me: &FormantModelerList, out_numberOfRows: &mut i64, out_numberOfColums: &mut i64) -> R<()> {
    getMatrixGridLayout(me.drawingSpecification.as_ref().unwrap().numberOfModelersToDraw, Some(out_numberOfRows), Some(out_numberOfColums))?;
    Ok(())
}
/// Los colores son campos de FormantModelerListDrawingSpecification que `objetos` no tiene (no se guardan en archivo).
#[derive(Clone, Copy)]
pub struct ColoresModeler { pub oddFormantColour: Colour, pub evenFormantColour: Colour, pub selectedCandidateColour: Colour, pub midTopText_colour: Colour }
impl Default for ColoresModeler { fn default() -> Self { Self { oddFormantColour: Melder_RED, evenFormantColour: Melder_MAROON, selectedCandidateColour: Melder_RED, midTopText_colour: Melder_PURPLE } } }
pub fn FormantModelerListDrawingSpecification_setModelerColours(me: &mut ColoresModeler, oddFormantColour_string: &str, evenFormantColour_string: &str, selectedCandidateColour_string: &str) {
    me.oddFormantColour = MelderColour_fromColourNameOrNumberStringOrRGBString(oddFormantColour_string);
    me.evenFormantColour = MelderColour_fromColourNameOrNumberStringOrRGBString(evenFormantColour_string);
    me.selectedCandidateColour = MelderColour_fromColourNameOrNumberStringOrRGBString(selectedCandidateColour_string);
}
pub fn FormantModelerList_drawInMatrixGrid(me: &FormantModelerList, colores: ColoresModeler, g: &mut Graphics, mut nrow: i64, mut ncol: i64, origin: kGraphicsMatrixOrigin, spaceBetweenFraction_x: f64, spaceBetweenFraction_y: f64, fromFormant: i64, toFormant: i64, fmax: f64, yGridLineEvery_Hz: f64, xCursor: f64, yCursor: f64, numberOfParameters: i64, drawErrorBars: bool, barwidth_s: f64, drawEstimated: bool, garnish: bool) -> R<()> {
    if nrow <= 0 || ncol <= 0 {
        FormantModelerList_getMatrixGridLayout(me, &mut nrow, &mut ncol)?;
    }
    let fmin = 0.0;
    let mut x1NDC = 0.0;
    let mut x2NDC = 0.0;
    let mut y1NDC = 0.0;
    let mut y2NDC = 0.0;
    [x1NDC, x2NDC, y1NDC, y2NDC] = g.Graphics_inqViewport();
    let fontSize_old = g.Graphics_inqFontSize();
    let newFontSize = 8.0;
    let fillUp = (origin == kGraphicsMatrixOrigin::BOTTOM_LEFT || origin == kGraphicsMatrixOrigin::BOTTOM_RIGHT);
    let rightToLeft = (origin == kGraphicsMatrixOrigin::TOP_RIGHT || origin == kGraphicsMatrixOrigin::BOTTOM_RIGHT);
    let vp_width = x2NDC - x1NDC;
    let vp_height = y2NDC - y1NDC;
    let vpi_width = vp_width / fma((ncol - 1) as f64, spaceBetweenFraction_x, ncol as f64);
    let vpi_height = vp_height / fma((nrow - 1) as f64, spaceBetweenFraction_y, nrow as f64);
    for index in 1..=me.drawingSpecification.as_ref().unwrap().numberOfModelersToDraw {
        let irow1 = 1 + (index - 1) / ncol;
        let icol1 = 1 + (index - 1) % ncol;
        let icol = (if rightToLeft { ncol - icol1 + 1 } else { icol1 });
        let irow = (if fillUp { nrow - irow1 + 1 } else { irow1 });
        let vpi_x1 = fma((icol - 1) as f64 * vpi_width, (1.0 + spaceBetweenFraction_x), x1NDC);
        let vpi_x2 = vpi_x1 + vpi_width;
        let vpi_y2 = fma(-((irow - 1) as f64 * vpi_height), (1.0 + spaceBetweenFraction_y), y2NDC);
        let vpi_y1 = vpi_y2 - vpi_height;
        let imodel = me.drawingSpecification.as_ref().unwrap().drawingOrder[u(index)];
        let fm = &me.formantModelers.at[u(imodel)];
        g.Graphics_setViewport(vpi_x1, vpi_x2, vpi_y1, vpi_y2);
        g.Graphics_setWindow(fm.xmin, fm.xmax, 0.0, fmax)?;
        FormantModeler_speckle_inside(fm, g, fm.xmin, fm.xmax, fmax, fromFormant, toFormant, drawEstimated, 0.0 != 0.0, colores.oddFormantColour, colores.evenFormantColour)?;
        g.Graphics_setLineWidth(me.drawingSpecification.as_ref().unwrap().boxLineWidth);
        g.Graphics_setColour((if imodel == me.drawingSpecification.as_ref().unwrap().selectedCandidate { colores.selectedCandidateColour } else { Melder_BLACK }));
        g.Graphics_rectangle(fm.xmin, fm.xmax, fmin, fmax);
        g.Graphics_setLineType((0) as i32);
        g.Graphics_setColour(Melder_BLACK);
        g.Graphics_setLineWidth(1.0);
        g.Graphics_setTextAlignment(H::Right, V::Half);
        g.Graphics_text(fma(-0.05, (fm.xmax - fm.xmin), fm.xmax), fma(-0.05, fmax, fmax), s(&fm.name));
        let w = alg::FormantModeler_getStress(fm, fromFormant, toFormant, 0, me.varianceExponent)?;
        g.Graphics_setTextAlignment(H::Left, V::Half);
        g.Graphics_text(fma(0.05, (fm.xmax - fm.xmin), fm.xmin), fma(-0.05, fmax, fmax), &format!("{}", ftoa::fixed(w, 2)));
        g.Graphics_setTextAlignment(H::Centre, V::Half);
        let midTopText = s(&me.drawingSpecification.as_ref().unwrap().midTopText[u(imodel)]);
        if true && car(midTopText, 0) != '\0' {
            g.Graphics_setColour(colores.midTopText_colour);
            g.Graphics_text(fma(0.5, (fm.xmax - fm.xmin), fm.xmin), fma(-0.05, fmax, fmax), s(&me.drawingSpecification.as_ref().unwrap().midTopText[u(imodel)]));
            g.Graphics_setColour(Melder_BLACK);
        }
        if garnish {
            let xTick = getXtick(g, newFontSize) * (fm.xmax - fm.xmin);
            let yTick = getYtick(g, newFontSize) * (fmax - 0.0);
            if icol == 1 && irow % 2 == 1 {
                g.Graphics_setTextAlignment(H::Right, V::Half);
                g.Graphics_line(fm.xmin - xTick, fmax, fm.xmin, fmax);
                g.Graphics_text(fm.xmin - xTick, fmax, &format!("{}", Melder_iround(fmax)?));
                g.Graphics_line(fm.xmin - xTick, 0.0, fm.xmin, 0.0);
                g.Graphics_text(fm.xmin - xTick, 0.0, "0.0");
            } else if icol == ncol && irow % 2 == 0 {
                g.Graphics_setTextAlignment(H::Left, V::Half);
                g.Graphics_text(fm.xmax, fmax, &format!("{}", Melder_iround(fmax)?));
                g.Graphics_text(fm.xmax, 0.0, "0.0");
            }
            if irow == 1 && icol % 2 == 0 {
                g.Graphics_setTextAlignment(H::Centre, V::Bottom);
                g.Graphics_line(fm.xmin, fmax, fm.xmin, fmax + yTick);
                g.Graphics_text(fm.xmin, fmax + yTick, &format!("{}", ftoa::fixed(fm.xmin, 3)));
                g.Graphics_line(fm.xmax, fmax, fm.xmax, fmax + yTick);
                g.Graphics_text(fm.xmax, fmax + yTick, &format!("{}", ftoa::fixed(fm.xmax, 3)));
            } else if irow == nrow && icol % 2 == 1 {
                g.Graphics_setTextAlignment(H::Centre, V::Top);
                g.Graphics_line(fm.xmin, 0.0, fm.xmin, 0.0 - yTick);
                g.Graphics_text(fm.xmin, 0.0 - yTick, &format!("{}", ftoa::fixed(fm.xmin, 3)));
                g.Graphics_line(fm.xmax, 0.0, fm.xmax, 0.0 - yTick);
                g.Graphics_text(fm.xmax, 0.0 - yTick, &format!("{}", ftoa::fixed(fm.xmax, 3)));
            }
            let mut yGridLine_Hz = yGridLineEvery_Hz;
            g.Graphics_setLineType((1) as i32);
            while yGridLine_Hz < 0.95 * fmax {
                g.Graphics_line(fm.xmin, yGridLine_Hz, fm.xmax, yGridLine_Hz);
                yGridLine_Hz += yGridLineEvery_Hz;
            }
            g.Graphics_setColour(Melder_RED);
            g.Graphics_setLineType((2) as i32);
            if xCursor > fm.xmin && xCursor <= fm.xmax {
                g.Graphics_line(xCursor, 0.0, xCursor, fmax);
            }
            if yCursor > 0.0 && yCursor < fmax {
                g.Graphics_line(fm.xmin, yCursor, fm.xmax, yCursor);
            }
            g.Graphics_setColour(Melder_BLACK);
            g.Graphics_setLineType((0) as i32);
        }
    }
    g.Graphics_setFontSize(fontSize_old);
    g.Graphics_setViewport(x1NDC, x2NDC, y1NDC, y2NDC);
    Ok(())
}

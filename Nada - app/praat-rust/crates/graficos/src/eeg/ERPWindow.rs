// SPDX-License-Identifier: GPL-3.0-or-later
//! EEG/ERPWindow.cpp. Copyright (C) 2012-2022 Paul Boersma
use crate::comun::*;

/// (inclinación, azimut) de cada electrodo según BioSemi.
const biosemiCapCoordinates64: [(i32, i32); 64] = [(-92, -72), (-92, -54), (-74, -65), (-50, -68), (-60, -51), (-75, -41), (-92, -36), (-92, -18), (-72, -21), (-50, -28), (-32, -45), (-23, 0), (-46, 0), (-69, 0), (-92, 0), (-92, 18), (-72, 21), (-50, 28), (-32, 45), (-50, 68), (-60, 51), (-75, 41), (-92, 36), (-115, 40), (-92, 54), (-74, 65), (-92, 72), (115, -90), (92, -90), (69, -90), (46, -90), (23, -90), (92, 90), (92, 72), (92, 54), (74, 65), (69, 90), (46, 90), (50, 68), (60, 51), (75, 41), (92, 36), (92, 18), (72, 21), (50, 28), (32, 45), (23, 90), (0, 0), (23, 0), (46, 0), (69, 0), (92, 0), (92, -18), (72, -21), (50, -28), (32, -45), (50, -68), (60, -51), (75, -41), (92, -36), (115, -40), (92, -54), (74, -65), (92, -72)];
const biosemiCapCoordinates32: [(i32, i32); 32] = [(-92, -72), (-74, -65), (-92, -36), (-60, -51), (-32, -45), (-72, -21), (-92, 0), (-46, 0), (-32, 45), (-72, 21), (-92, 36), (-60, 51), (46, -90), (-74, 65), (-92, 72), (92, -90), (92, -72), (74, -65), (60, -51), (92, -36), (72, -21), (32, -45), (46, 0), (92, 0), (72, 21), (32, 45), (60, 51), (92, 36), (74, 65), (92, 72), (46, 90), (0, 0)];

pub fn ERP_drawScalp_garnish(graphics: &mut Graphics, vmin: f64, vmax: f64, colourScale: kGraphics_colourScale) -> R<()> {
    let n = 201;
    let mut legend = MAT::zero((n) as usize, (2) as usize);
    for irow in 1..=n {
        for icol in 1..=2 {
            legend[p(irow, icol)] = (irow - 1) as f64 / (n as f64 - 1.0);
        }
    }
    graphics.Graphics_setColourScale(colourScale.0 as i32);
    graphics.Graphics_image(&filas(&legend), 0.85, 0.98, -0.8, 0.8, 0.0, 1.0)?;
    graphics.Graphics_setColourScale(kGraphics_colourScale::GREY.0 as i32);
    graphics.Graphics_rectangle(0.85, 0.98, -0.8, 0.8);
    graphics.Graphics_setTextAlignment(H::Right, V::Top);
    graphics.Graphics_text(1.0, -0.8, &format!("{} μV", d(vmin * 1e6)));
    graphics.Graphics_setTextAlignment(H::Right, V::Bottom);
    graphics.Graphics_text(1.0, 0.8, &format!("{} μV", d(vmax * 1e6)));
    Ok(())
}
/// El valor en cada punto de la cabeza. `visor`: ERPWindow mide la distancia de otra manera que ERP_drawScalp.
fn imagen(me: &ERP, tmin: f64, tmax: f64, visor: bool) -> R<MAT> {
    let numberOfDrawableChannels = if me.ny >= 64 && s(&me.channelNames[u(64)]) == "O2" { 64 } else { if me.ny >= 32 && s(&me.channelNames[u(32)]) == "Cz" { 32 } else { 0 } };
    let coordenadas: &[(i32, i32)] = if numberOfDrawableChannels == 64 { &biosemiCapCoordinates64 } else { &biosemiCapCoordinates32 };
    let (mut topX, mut topY) = (vec![0.0; 64], vec![0.0; 64]);
    for ichan in 1..=numberOfDrawableChannels {
        let inclination = coordenadas[u(ichan)].0 as f64;
        let azimuth = coordenadas[u(ichan)].1 as f64;
        let rightHemisphere = (inclination >= 0.0);
        let r = fabs(inclination / 115.0);
        let theta = if rightHemisphere { azimuth * (NUMpi / 180.0) } else { (azimuth + 180.0) * (NUMpi / 180.0) };
        topX[u(ichan)] = r * cos(theta);
        topY[u(ichan)] = r * sin(theta);
    }
    let n = 201;
    let d = 2.0 / (n - 1) as f64;
    let mut mean = vec![0.0; (numberOfDrawableChannels) as usize];
    for ichan in 1..=numberOfDrawableChannels {
        mean[u(ichan)] = (if tmin == tmax { Sampled_getValueAtX(&me.base, tmin, ichan, 0, true)? } else { Vector_getMean(&me.base, tmin, tmax, ichan)? });
    }
    let mut image = MAT::zero((n) as usize, (n) as usize);
    for irow in 1..=n {
        let mut y = fma((irow - 1) as f64, d, -1.0);
        for icol in 1..=n {
            let mut x = fma((icol - 1) as f64, d, -1.0);
            if fma(x, x, y * y) <= 1.0 {
                let mut value = undefined;
                let mut sum = Largo::from(0.0);
                let mut weight = Largo::from(0.0);
                for ichan in 1..=numberOfDrawableChannels {
                    let dx = x - topX[u(ichan)];
                    let dy = y - topY[u(ichan)];
                    let mut distance = if visor { sqrt(fma(dx, dx, dy * dy)) } else { hypot(dx, dy) };
                    if distance < 1e-12 {
                        value = mean[u(ichan)];
                        break;
                    }
                    distance = distance * distance * distance * distance * distance * distance;
                    sum += Largo::from(mean[u(ichan)] / distance);
                    weight += Largo::from(1.0 / distance);
                }
                if isundef(value) {
                    value = (if sum == 0.0 { 0.0 } else { (sum / weight).f64() });
                }
                image[p(irow, icol)] = value;
            }
        }
    }
    Ok(image)
}
fn cabeza(graphics: &mut Graphics, mut image: MAT, vmin: f64, vmax: f64, blanco: f64, colourScale: kGraphics_colourScale) -> R<()> {
    let n = 201;
    let d = 2.0 / (n - 1) as f64;
    graphics.Graphics_setColourScale(colourScale.0 as i32);
    for irow in 1..=n {
        let mut y = fma((irow - 1) as f64, d, -1.0);
        for icol in 1..=n {
            let mut x = fma((icol - 1) as f64, d, -1.0);
            if fma(x, x, y * y) > 1.0 {
                image[p(irow, icol)] = blanco;
            }
        }
    }
    graphics.Graphics_image(&filas(&image), -1.0 - 0.5 / n as f64, 1.0 + 0.5 / n as f64, -1.0 - 0.5 / n as f64, 1.0 + 0.5 / n as f64, vmin, vmax)?;
    graphics.Graphics_setColourScale(kGraphics_colourScale::GREY.0 as i32);
    graphics.Graphics_setLineWidth(2.0);
    graphics.Graphics_setGrey(if colourScale == kGraphics_colourScale::BLUE_TO_RED { 1.0 } else { 0.5 });
    {
        let x = vec![-0.08, 0.0, 0.08];
        let y = vec![0.99, 1.18, 0.99];
        graphics.Graphics_fillArea((3) as usize, &x, &y)?;
    }
    graphics.Graphics_setColour(Melder_BLACK);
    graphics.Graphics_line(-0.08, 0.99, 0.0, 1.18);
    graphics.Graphics_line(0.08, 0.99, 0.0, 1.18);
    graphics.Graphics_setGrey(if colourScale == kGraphics_colourScale::BLUE_TO_RED { 1.0 } else { 0.5 });
    graphics.Graphics_fillRectangle(-1.09, -1.00, -0.08, 0.08);
    graphics.Graphics_fillRectangle(1.09, 1.00, -0.08, 0.08);
    graphics.Graphics_setColour(Melder_BLACK);
    graphics.Graphics_line(-0.99, 0.08, -1.09, 0.08);
    graphics.Graphics_line(-1.09, 0.08, -1.09, -0.08);
    graphics.Graphics_line(-1.09, -0.08, -0.99, -0.08);
    graphics.Graphics_line(0.99, 0.08, 1.09, 0.08);
    graphics.Graphics_line(1.09, 0.08, 1.09, -0.08);
    graphics.Graphics_line(1.09, -0.08, 0.99, -0.08);
    graphics.Graphics_ellipse(-1.0, 1.0, -1.0, 1.0);
    graphics.Graphics_setLineWidth(1.0);
    Ok(())
}
/// structERPWindow::v_drawSelectionViewer. `escala` da el mínimo y el máximo a partir de los de la imagen.
pub fn ERP_drawSelectionViewer(me: &ERP, graphics: &mut Graphics, tmin: f64, tmax: f64, colourScale: kGraphics_colourScale, escala: impl Fn(f64, f64) -> (f64, f64)) -> R<()> {
    let image = imagen(me, tmin, tmax, true)?;
    let (mut minimum, mut maximum) = (0.0, 0.0);
    for fila in filas(&image) { for &value in fila { if value < minimum { minimum = value } else if value > maximum { maximum = value } } }
    let (minimum, maximum) = escala(minimum, maximum);
    let blanco = fma(if colourScale == kGraphics_colourScale::BLUE_TO_RED { 0.46 } else { 0.1875 }, maximum - minimum, minimum);
    cabeza(graphics, image, minimum, maximum, blanco, colourScale)
}
pub fn ERP_drawScalp(me: &ERP, graphics: &mut Graphics, tmin: f64, tmax: f64, vmin: f64, vmax: f64, colourScale: kGraphics_colourScale, garnish: bool) -> R<()> {
    graphics.Graphics_setInner();
    graphics.Graphics_setWindow(-1.0, 1.0, -1.0, 1.0)?;
    let image = imagen(me, tmin, tmax, false)?;
    let whiteValue = (if colourScale == kGraphics_colourScale::BLUE_TO_RED { 0.5 * (vmin + vmax) } else { vmin });
    cabeza(graphics, image, vmin, vmax, whiteValue, colourScale)?;
    graphics.Graphics_unsetInner();
    if garnish {
        ERP_drawScalp_garnish(graphics, vmin, vmax, colourScale)?;
    }
    Ok(())
}

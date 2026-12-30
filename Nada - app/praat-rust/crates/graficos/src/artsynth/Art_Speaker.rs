// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/Art_Speaker.cpp. Copyright (C) 1992-2009,2011,2012,2014-2018,2021 Paul Boersma
use crate::comun::*;

pub fn Art_Speaker_draw(art: &Art, speaker: &Speaker, g: &mut Graphics) -> R<()> {
    let f = speaker.relativeSize * 1e-3;
    let mut intX: Vec<f64> = vec![Default::default(); (1 + 16) as usize];
    let mut intY: Vec<f64> = vec![Default::default(); (1 + 16) as usize];
    let mut extX: Vec<f64> = vec![Default::default(); (1 + 11) as usize];
    let mut extY: Vec<f64> = vec![Default::default(); (1 + 11) as usize];
    let mut bodyX = 0.0;
    let mut bodyY = 0.0;
    alg::Art_Speaker_toVocalTract(art, speaker, &mut intX, &mut intY, &mut extX, &mut extY, &mut bodyX, &mut bodyY);
    let previous = g.Graphics_insetViewport(0.1, 0.9, 0.1, 0.9);
    g.Graphics_setWindow(-0.05, 0.05, -0.05, 0.05)?;
    for i in 1..=5 {
        g.Graphics_line(intX[u(i)], intY[u(i)], intX[u(i + 1)], intY[u(i + 1)]);
    }
    g.Graphics_arc(bodyX, bodyY, 20.0 * f, atan2(intY[u(7)] - bodyY, intX[u(7)] - bodyX) * (180.0 / NUMpi), atan2(intY[u(6)] - bodyY, intX[u(6)] - bodyX) * (180.0 / NUMpi));
    for i in 7..=15 {
        g.Graphics_line(intX[u(i)], intY[u(i)], intX[u(i + 1)], intY[u(i + 1)]);
    }
    for i in 1..=5 {
        g.Graphics_line(extX[u(i)], extY[u(i)], extX[u(i + 1)], extY[u(i + 1)]);
    }
    g.Graphics_arc(0.0, 0.0, speaker.palate.radius, speaker.alveoli.a * (180.0 / NUMpi), speaker.velum.a * (180.0 / NUMpi));
    for i in 7..=10 {
        g.Graphics_line(extX[u(i)], extY[u(i)], extX[u(i + 1)], extY[u(i + 1)]);
    }
    g.Graphics_resetViewport(previous);
    Ok(())
}
pub fn Art_Speaker_fillInnerContour(art: &Art, speaker: &Speaker, g: &mut Graphics) -> R<()> {
    let f = speaker.relativeSize * 1e-3;
    let mut intX: Vec<f64> = vec![Default::default(); (1 + 16) as usize];
    let mut intY: Vec<f64> = vec![Default::default(); (1 + 16) as usize];
    let mut extX: Vec<f64> = vec![Default::default(); (1 + 11) as usize];
    let mut extY: Vec<f64> = vec![Default::default(); (1 + 11) as usize];
    let mut x: Vec<f64> = vec![Default::default(); (1 + 16) as usize];
    let mut y: Vec<f64> = vec![Default::default(); (1 + 16) as usize];
    let mut bodyX = 0.0;
    let mut bodyY = 0.0;
    alg::Art_Speaker_toVocalTract(art, speaker, &mut intX, &mut intY, &mut extX, &mut extY, &mut bodyX, &mut bodyY);
    let previous = g.Graphics_insetViewport(0.1, 0.9, 0.1, 0.9);
    g.Graphics_setWindow(-0.05, 0.05, -0.05, 0.05)?;
    for i in 1..=16 {
        x[u(i)] = intX[u(i)];
        y[u(i)] = intY[u(i)];
    }
    g.Graphics_setGrey(0.8);
    g.Graphics_fillArea((16) as usize, &x, &y)?;
    g.Graphics_fillCircle(bodyX, bodyY, 20.0 * f);
    g.Graphics_setGrey(0.0);
    g.Graphics_resetViewport(previous);
    Ok(())
}
pub fn Art_Speaker_drawMesh(art: &Art, speaker: &Speaker, graphics: &mut Graphics) -> R<()> {
    let mut xi: Vec<f64> = vec![Default::default(); (40) as usize];
    let mut yi: Vec<f64> = vec![Default::default(); (40) as usize];
    let mut xe: Vec<f64> = vec![Default::default(); (40) as usize];
    let mut ye: Vec<f64> = vec![Default::default(); (40) as usize];
    let mut xmm: Vec<f64> = vec![Default::default(); (40) as usize];
    let mut ymm: Vec<f64> = vec![Default::default(); (40) as usize];
    let mut closed: Vec<bool> = vec![Default::default(); (40) as usize];
    let oldLineType = graphics.Graphics_inqLineType();
    alg::Art_Speaker_meshVocalTract(art, speaker, &mut xi, &mut yi, &mut xe, &mut ye, &mut xmm, &mut ymm, &mut closed);
    let previous = graphics.Graphics_insetViewport(0.1, 0.9, 0.1, 0.9);
    graphics.Graphics_setWindow(-0.05, 0.05, -0.05, 0.05)?;
    for i in 1..=Art_Speaker_meshCount {
        graphics.Graphics_line(xi[u(i)], yi[u(i)], xe[u(i)], ye[u(i)]);
    }
    graphics.Graphics_setLineType((1) as i32);
    for i in 1..=Art_Speaker_meshCount {
        if xe[u(i)] <= 0.0 && ye[u(i)] >= 0.0 {
            graphics.Graphics_line(0.0, 0.0, 0.9 * xi[u(i)], 0.9 * yi[u(i)]);
        }
    }
    graphics.Graphics_setLineType((oldLineType) as i32);
    for i in 1..=Art_Speaker_meshCount {
        graphics.Graphics_line(xmm[u(i)], ymm[u(i)], xmm[u(i + 1)], ymm[u(i + 1)]);
    }
    for i in 1..=Art_Speaker_meshCount + 1 {
        graphics.Graphics_speckle(xmm[u(i)], ymm[u(i)]);
    }
    graphics.Graphics_setTextAlignment(H::Left, V::Half);
    graphics.Graphics_text(0.0, 0.0, "O");
    graphics.Graphics_resetViewport(previous);
    Ok(())
}

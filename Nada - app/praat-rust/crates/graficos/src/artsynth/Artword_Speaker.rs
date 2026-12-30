// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/Artword_Speaker.cpp. Copyright (C) 1992-2005,2011,2015-2017,2019-2021 Paul Boersma
use crate::comun::*;

pub fn Artword_Speaker_draw(artword: &mut Artword, speaker: &Speaker, graphics: &mut Graphics, numberOfSteps: i64) -> R<()> {
    let oldLineWidth = graphics.Graphics_inqLineWidth();
    let mut art = alg::Art_create();
    for i in 0..=numberOfSteps {
        alg::Artword_intoArt(artword, &mut art, i as f64 * artword.totalTime / numberOfSteps as f64);
        graphics.Graphics_setLineWidth((2 + i + i) as f64);
        Art_Speaker_draw(&art, speaker, graphics)?;
    }
    graphics.Graphics_setLineWidth(oldLineWidth);
    Ok(())
}

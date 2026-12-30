// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/SpectrogramArea.h y foned/SpectrogramArea.cpp: la zona de un Spectrogram.
//! Copyright (C) 1992-2005,2007-2012,2015,2016,2018,2020,2022 Paul Boersma (SpectrogramArea.h), 1992-2005,2007-2012,2014-2022,2026 Paul Boersma (SpectrogramArea.cpp).
use crate::*;
use praat_ordenes::fon::{Sampled_getWindowSamples, Sampled_xToNearestIndex};
use praat_graficos::fon::{Spectrogram_paintInside};
use praat_objetos::clases::Spectrogram;

editor! { structSpectrogramArea as SpectrogramArea : structFunctionArea => structFunctionArea, structDataGui ; { maximum: f64 = 10000.0, frequencyCursor: f64 = 5000.0 } }
impl structSpectrogramArea {
    pub fn spectrogram(&self) -> Yo<Spectrogram> { self.data().como() }
}
pub fn SpectrogramArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> SpectrogramArea { SoundArea_create_de(&cSpectrogramArea, structSpectrogramArea::default(), editable, optionalToCopy, boss) }
pub struct claseSpectrogramArea; pub const cSpectrogramArea: claseSpectrogramArea = claseSpectrogramArea;
impl Clase for claseSpectrogramArea {
    fn nombre(&self) -> &'static str { "SpectrogramArea" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionArea }
    fn v_drawInside(&self, dg: DataGui) { let mut me: SpectrogramArea = dg.como();
        let (mut itmin, mut itmax) = (0, 0);
        Sampled_getWindowSamples(&me.spectrogram(), me.startWindow(), me.endWindow(), &mut itmin, &mut itmax);
        me.maximum = me.spectrogram().ymax;
        Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), 0.0, me.maximum);
        let _ = con_graficos(me.graphics(), |g| Spectrogram_paintInside(&me.spectrogram(), g, me.startWindow(), me.endWindow(), 0.0, 0.0, 0.0, true, 60.0, 6.0, 0.0, ek::kSpectrogram_colourMap(kSpectrogram_colourMap::GREY), false));
        Graphics_setWindow(me.graphics(), 0.0, 1.0, 0.0, me.maximum);
        Graphics_setTextAlignment(me.graphics(), Graphics_RIGHT, Graphics_HALF);
        Graphics_setColour(me.graphics(), Melder_RED);
        Graphics_setLineType(me.graphics(), Graphics_DOTTED);
        let df: i64 = 1000;
        for f in (0..).step_by(df as usize).map(|f: i64| f as f64).take_while(|f| *f <= me.maximum) {
            if f != 0.0 && f != me.maximum { Graphics_line(me.graphics(), 0.0, f, 1.0, f); }
            Graphics_text(me.graphics(), 0.0, f, &cat!(f, " Hz"));
        }
        Graphics_setLineType(me.graphics(), Graphics_DRAWN);
        if me.frequencyCursor > 0.0 && me.frequencyCursor < me.maximum {
            Graphics_line(me.graphics(), 0.0, me.frequencyCursor, 1.0, me.frequencyCursor);
            Graphics_setTextAlignment(me.graphics(), Graphics_LEFT, Graphics_HALF);
            Graphics_text(me.graphics(), 1.0, me.frequencyCursor, &cat!(Melder_iround(me.frequencyCursor).unwrap_or(0), " Hz"));
        }
        Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), 0.0, me.maximum);
        if me.startSelection() > me.startWindow() && me.startSelection() < me.endWindow() { Graphics_line(me.graphics(), me.startSelection(), 0.0, me.startSelection(), me.maximum); }
        if me.endSelection() > me.startWindow() && me.endSelection() < me.endWindow() { Graphics_line(me.graphics(), me.endSelection(), 0.0, me.endSelection(), me.maximum); }
        Graphics_setColour(me.graphics(), Melder_BLACK);
    }
    fn v_mouse(&self, dg: DataGui, event: &GuiDrawingArea_MouseEvent, x_world: f64, localY_fraction: f64) -> R<bool> { let mut me: SpectrogramArea = dg.como();
        me.frequencyCursor = localY_fraction * me.maximum;
        let clickedFrame: i64 = Melder_clipped(1, Sampled_xToNearestIndex(&me.spectrogram(), x_world)?, me.spectrogram().nx);
        Ok(true)
    }
}

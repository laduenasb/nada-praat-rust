// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/MovieArea.h y foned/MovieArea.cpp: la zona de las imágenes de un Movie.
//! Copyright (C) 2011,2012,2014-2016,2018,2020,2022 Paul Boersma (MovieArea.h), 2011-2020,2022 Paul Boersma (MovieArea.cpp).
use crate::*;
use praat_graficos::fon::Movie_paintOneImageInside;
use praat_objetos::clases::Movie;
use praat_ordenes::fon::{Sampled_indexToX, Sampled_xToNearestIndex};

editor! { structMovieArea as MovieArea : structFunctionArea => structFunctionArea, structDataGui ; {} }
impl structMovieArea { pub fn movie(&self) -> Yo<Movie> { self.data().como() } }
pub fn MovieArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> MovieArea { SoundArea_create_de(&cMovieArea, structMovieArea::default(), editable, optionalToCopy, boss) }
pub struct claseMovieArea; pub const cMovieArea: claseMovieArea = claseMovieArea;
impl Clase for claseMovieArea {
    fn nombre(&self) -> &'static str { "MovieArea" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionArea }
    fn v_drawInside(&self, dg: DataGui) {
        let me: MovieArea = dg.como();
        Graphics_setWindow(me.graphics(), me.startWindow(), me.endWindow(), 0.0, 1.0);
        let m = me.movie();
        let firstFrame = Sampled_xToNearestIndex(&m, me.startWindow()).unwrap_or(1).max(1);
        let lastFrame = Sampled_xToNearestIndex(&m, me.endWindow()).unwrap_or(m.nx).min(m.nx);
        for iframe in firstFrame..=lastFrame {
            let time = Sampled_indexToX(&m, iframe);
            let timeLeft = Melder_clippedLeft(me.startWindow(), time - 0.5 * m.dx);
            let timeRight = Melder_clippedRight(time + 0.5 * m.dx, me.endWindow());
            let _ = con_graficos(me.graphics(), |g| Movie_paintOneImageInside(&m, g, iframe, timeLeft, timeRight, 0.0, 1.0));
        }
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/MovieWindow.h y foned/MovieWindow.cpp: la ventana de un Movie: imágenes, sonido y análisis.
//! Copyright (C) 2011,2012,2014-2016,2018,2020,2022 Paul Boersma (MovieWindow.h), 2011-2020,2022 Paul Boersma (MovieWindow.cpp).
use crate::*;
use praat_objetos::clases::Movie;

editor! { structMovieWindow as MovieWindow : structFunctionEditor => structFunctionEditor, structEditor, structDataGui ; {} }
impl structMovieWindow {
    pub fn movie(&self) -> Yo<Movie> { self.data().como() }
    pub fn videoArea(&self) -> MovieArea { self.functionAreas[1].como() }
    pub fn soundArea(&self) -> SoundArea { self.functionAreas[2].como() }
    pub fn soundAnalysisArea(&self) -> SoundAnalysisArea { self.functionAreas[3].como() }
}
pub fn MovieWindow_create(title: &str, data: Obj) -> R<MovieWindow> {
    (|| -> R<MovieWindow> {
        let mut me = MovieWindow::nuevo(Default::default());
        me.classInfo = &cMovieWindow;
        me.functionAreas[1] = MovieArea_create(true, None, me).into();
        if data.borrow().as_any().downcast_ref::<Movie>().is_some_and(|m| m.d_sound.is_some()) {
            me.functionAreas[2] = SoundArea_create(false, None, me).into();
            me.functionAreas[3] = SoundAnalysisArea_create(false, None, me).into();
        }
        FunctionEditor_init(me, title, data)?;
        Ok(me)
    })().context(|| "Movie window not created.".into())
}
pub struct claseMovieWindow; pub const cMovieWindow: claseMovieWindow = claseMovieWindow;
impl Clase for claseMovieWindow {
    fn nombre(&self) -> &'static str { "MovieWindow" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionEditor }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: MovieWindow = dg.como();
        cFunctionEditor.v1_dataChanged(dg, sender);
        me.videoArea().functionChanged(me.data());
        if me.soundArea().nulo() { return; } // sin sonido, Praat falla aquí con un puntero nulo
        let mut m = me.movie();
        let mut sonido = || m.d_sound.as_mut().map_or(Daata::default(), |x| Daata::de(&mut **x));
        me.soundArea().functionChanged(sonido());
        me.soundAnalysisArea().functionChanged(sonido());
    }
    fn v_distributeAreas(&self, dg: DataGui) {
        let me: MovieWindow = dg.como();
        me.videoArea().setGlobalYRange_fraction(0.0, 0.3);
        if me.soundArea().nulo() { return; }
        if me.soundAnalysisArea().hasContentToShow() {
            me.soundArea().setGlobalYRange_fraction(0.7, 1.0);
            me.soundAnalysisArea().setGlobalYRange_fraction(0.3, 0.7);
        } else {
            me.soundArea().setGlobalYRange_fraction(0.3, 1.0);
            me.soundAnalysisArea().setGlobalYRange_fraction(0.0, 0.0);
        }
    }
    fn v_draw(&self, dg: DataGui) {
        let me: MovieWindow = dg.como();
        if me.soundArea().si() { SoundEditor_dibuja(me.soundArea(), me.soundAnalysisArea()) }
        FunctionArea_drawOne(me.videoArea());
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        // Movie_play, de fon/Movie.cpp
        let me: MovieWindow = dg.como();
        if let Some(s) = &me.movie().d_sound { Sound_playPart(s, startTime, endTime, avisa(me)) }
        Ok(())
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Movie_create (fon/praat_Matrix.cpp) y Matrix_playMovie (fon/Matrix.cpp).
//! Dibujos articulatorios de artsynth/Artword_Speaker.cpp y artsynth/Artword_Speaker_Sound.cpp.
//! Copyright (C) 1992-2005,2007,2011-2024,2026 Paul Boersma (praat_Matrix.cpp).
//! Copyright (C) 1992-2025 Paul Boersma (Matrix.cpp).
//! Copyright (C) 1992-2005,2011,2015-2017,2019-2021 Paul Boersma (Artword_Speaker.cpp).
//! Copyright (C) 1992-2005,2006,2011,2015-2017,2019 Paul Boersma (Artword_Speaker_Sound.cpp).
use crate::*;
use praat_algoritmos::artsynth::{Art_create, Artword_intoArt};
use praat_graficos::artsynth::Art_Speaker_draw;
use praat_objetos::clases::{Art, Artword, Cochleagram, Matrix, Sound, Speaker, Spectrogram};
use praat_ordenes::{comun::messageName, fon::Matrix_getWindowExtrema};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use windows_sys::Win32::Graphics::Gdi::UpdateWindow;

thread_local! {
    static PELICULA: Cell<Option<(GuiDialog, GraphicsScreen)>> = const { Cell::new(None) };
    static NUMERO_PELICULA: Cell<u64> = const { Cell::new(0) };
}
const PASO: f64 = 0.03;

pub(crate) fn Movie_create(title: &str, width: i32, height: i32) -> GraphicsScreen {
    NUMERO_PELICULA.set(NUMERO_PELICULA.get().wrapping_add(1));
    let (dialog, graphics) = PELICULA.with(|pelicula| {
        if let Some(ventana) = pelicula.get() { return ventana; }
        let dialog = GuiDialog_create(topShell(), 100, 100, width + 2, height + 2,
            title, None, GuiDialog_Modality::MODELESS);
        let area = GuiDrawingArea_createShown(dialog, 0, width, 0, height, Avisos::default(), 0);
        GuiThing_show(dialog);
        let graphics = Graphics_create_xmdrawingarea(area);
        GuiDrawingArea_setExposeCallback(area, cb(move |_| {
            Graphics_play(graphics, graphics);
            Ok(())
        }));
        pelicula.set(Some((dialog, graphics)));
        (dialog, graphics)
    });
    GuiShell_setTitle(dialog, title);
    GuiControl_setSize(dialog, width + 2, height + 2);
    GuiControl_setSize(graphics.d_drawingArea, width, height);
    GuiThing_show(dialog);
    graphics
}

fn acaba_fotograma(graphics: GraphicsScreen, duracion: f64) {
    Graphics_endMovieFrame(graphics, duracion);
    // En Windows el vaciado del shell no repinta de inmediato su área hija.
    unsafe { UpdateWindow(graphics.d_winWindow); }
}

fn Matrix_playMovie(me: &Matrix, objeto: &dyn Data, graphics: GraphicsScreen) -> R<()> {
    if me.ny < 2 {
        return throw(format!("{}: cannot play a movie for a Matrix with less than 2 rows.", messageName(objeto)));
    }
    if me.xmin == me.xmax || me.ymin == me.ymax {
        return Ok(());
    }
    let (mut minimum, mut maximum) = (0.0, 1.0);
    Matrix_getWindowExtrema(me, 1, me.nx, 1, me.ny, &mut minimum, &mut maximum);
    if minimum == maximum {
        minimum -= 0.5;
        maximum += 0.5;
    }
    let mut column = vec![0.0; me.ny as usize];
    for icol in 1..=me.nx as usize {
        for (irow, value) in column.iter_mut().enumerate() {
            *value = me.z[(irow + 1, icol)];
        }
        Graphics_beginMovieFrame(graphics, Some(Melder_WHITE));
        Graphics_setWindow(graphics, me.ymin, me.ymax, minimum, maximum);
        Graphics_function(graphics, &column, me.ymin, me.ymax);
        acaba_fotograma(graphics, PASO);
    }
    Ok(())
}

pub(crate) fn reproduce(clase: &str, objeto: &dyn Data) -> R<()> {
    let data = objeto.as_any();
    let matrix = match clase {
        "Matrix" => data.downcast_ref::<Matrix>(),
        "Spectrogram" => data.downcast_ref::<Spectrogram>().map(|x| &x.base),
        "Cochleagram" => data.downcast_ref::<Cochleagram>().map(|x| &x.base),
        _ => None,
    };
    let Some(matrix) = matrix else { return throw(format!("No {clase} selected.")); };
    let graphics = Movie_create(&format!("{clase} movie"), 300, 300);
    Matrix_playMovie(matrix, objeto, graphics)
}

fn dibuja_articulacion(art: &Art, speaker: &Speaker, graphics: GraphicsScreen, duracion: f64) -> R<()> {
    Graphics_beginMovieFrame(graphics, Some(Melder_WHITE));
    Graphics_setWindow(graphics, 0.0, 1.0, 0.0, 1.0);
    let resultado = con_graficos(graphics, |g| Art_Speaker_draw(art, speaker, g));
    acaba_fotograma(graphics, duracion);
    resultado
}

pub(crate) fn reproduce_articulacion(mut artword: Artword, speaker: Speaker, sound: Option<&Sound>) -> R<()> {
    let titulo = if sound.is_some() { "Artword & Speaker & Sound movie" } else { "Artword & Speaker movie" };
    let graphics = Movie_create(titulo, 300, 300);
    let mut art = Art_create();
    if let Some(sound) = sound {
        let numero = NUMERO_PELICULA.get();
        let contexto = format!("{} & {}: movie not played.", messageName(&artword), messageName(&speaker));
        let estado = RefCell::new((artword, art));
        let contexto_del_aviso = contexto.clone();
        let aviso: Aviso = Rc::new(move |_, _, _, tiempo| {
            // Una película nueva puede usar la misma ventana antes de que termine el sonido anterior.
            if numero != NUMERO_PELICULA.get() { return 1; }
            let resultado = {
                let mut estado = estado.borrow_mut();
                let (artword, art) = &mut *estado;
                Artword_intoArt(artword, art, tiempo);
                dibuja_articulacion(art, &speaker, graphics, 0.0)
            };
            if let Err(e) = resultado.context(|| contexto_del_aviso.clone()) {
                Melder_flushError(&e, "");
                return 0;
            }
            1
        });
        crate::melder::Sound_play_con_aviso(sound, aviso).context(|| contexto)?;
    } else {
        let mut tiempo = 0.0;
        while tiempo < artword.totalTime {
            Artword_intoArt(&mut artword, &mut art, tiempo);
            dibuja_articulacion(&art, &speaker, graphics, PASO)?;
            tiempo += PASO;
        }
    }
    Ok(())
}

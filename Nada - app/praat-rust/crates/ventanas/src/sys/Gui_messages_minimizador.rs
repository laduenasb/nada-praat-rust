// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Minimizers.cpp. Copyright (C) 2001-2020 David Weenink.
use crate::*;
use praat_graficos::{Font, Graphics, Minimizer_drawHistory};
use praat_ordenes::alg::Minimizer;

pub(super) fn dibuja(pantalla: GraphicsScreen, me: &Minimizer) -> R<()> {
    if !pantalla.si() { return Ok(()) }

    let mut grafico = Graphics::Graphics_create(pantalla.resolution)?;
    grafico.Graphics_setWsViewport(Graphics_inqWsViewport(pantalla));
    let [x1, x2, y1, y2] = pantalla.wNDC;
    grafico.Graphics_setWsWindow(x1, x2, y1, y2)?;
    let [x1, x2, y1, y2] = pantalla.WC;
    grafico.Graphics_setWindow(x1, x2, y1, y2)?;
    grafico.Graphics_startRecording();
    let [x1, x2, y1, y2] = pantalla.NDC;
    grafico.Graphics_setViewport(x1, x2, y1, y2);
    grafico.Graphics_setFont(match pantalla.font {
        kGraphics_font_TIMES => Font::Times,
        kGraphics_font_COURIER => Font::Courier,
        kGraphics_font_PALATINO => Font::Palatino,
        _ => Font::Helvetica,
    });
    grafico.Graphics_setFontSize(pantalla.fontSize);
    let color = pantalla.colour;
    grafico.Graphics_setColour([color.red, color.green, color.blue]);
    grafico.Graphics_setLineWidth(pantalla.lineWidth);
    grafico.Graphics_setLineType(pantalla.lineType);

    let primer_coste = me.history.first().copied().unwrap_or_default();
    Minimizer_drawHistory(me, &mut grafico, 0, me.maximumNumberOfIterations, 0.0, 1.1 * primer_coste, true)?;
    grafico.Graphics_textTop(false, &format!("Dimension of search space: {}", me.numberOfParameters));

    // Cada fotograma vuelve a dibujar la historia completa.
    Graphics_beginMovieFrame(pantalla, None);
    Graphics_clearRecording(pantalla);
    Graphics_clearWs(pantalla);
    anade_grabacion(pantalla, &grafico);
    Graphics_endMovieFrame(pantalla, 0.0);
    Ok(())
}

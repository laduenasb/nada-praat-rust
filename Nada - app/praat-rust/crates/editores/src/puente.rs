// SPDX-License-Identifier: GPL-3.0-or-later
//! Los dibujos de objetos (Pitch_drawInside y los demás) están en praat-graficos, que dibuja en su propio Graphics. Aquí se llevan a una ventana.
use crate::*;

/// Dibuja con praat-graficos en `me`: mismas medidas, ventana y letra; lo dibujado se graba y se repite en la pantalla.
pub fn con_graficos(me: GraphicsScreen, dibuja: impl FnOnce(&mut praat_graficos::Graphics) -> R<()>) -> R<()> {
    let mut g = praat_graficos::Graphics::Graphics_create(me.resolution)?;
    g.Graphics_setWsViewport([me.d_x1DC, me.d_x2DC, me.d_y1DC, me.d_y2DC]);
    let [a, b, c, d] = me.wNDC;
    g.Graphics_setWsWindow(a, b, c, d);
    let [a, b, c, d] = me.NDC;
    g.Graphics_setViewport(a, b, c, d);
    let [a, b, c, d] = me.WC;
    g.Graphics_setWindow(a, b, c, d);
    g.Graphics_startRecording();
    // Con la letra de la ventana: los dibujos miden sus textos.
    g.Graphics_setFont(match me.font { kGraphics_font_TIMES => praat_graficos::Font::Times, kGraphics_font_COURIER => praat_graficos::Font::Courier, kGraphics_font_PALATINO => praat_graficos::Font::Palatino, _ => praat_graficos::Font::Helvetica });
    g.Graphics_setFontSize(me.fontSize);
    g.Graphics_setColour([me.colour.red, me.colour.green, me.colour.blue]);
    g.Graphics_setLineWidth(me.lineWidth);
    g.Graphics_setSpeckleSize(me.speckleSize);
    let r = dibuja(&mut g);
    let cinta = Graphics_create(me.resolution);
    anade_grabacion(cinta, &g);
    Graphics_play(cinta, me);
    cinta.borra();
    r
}

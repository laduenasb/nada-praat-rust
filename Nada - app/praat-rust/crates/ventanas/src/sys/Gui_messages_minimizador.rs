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

    dibuja_historia(&mut grafico, me)?;

    // Cada fotograma vuelve a dibujar la historia completa.
    Graphics_beginMovieFrame(pantalla, None);
    Graphics_clearRecording(pantalla);
    Graphics_clearWs(pantalla);
    anade_grabacion(pantalla, &grafico);
    Graphics_endMovieFrame(pantalla, 0.0);
    Ok(())
}

fn dibuja_historia(grafico: &mut Graphics, me: &Minimizer) -> R<()> {
    let primer_coste = me.history.first().copied().unwrap_or_default();
    Minimizer_drawHistory(me, grafico, 0, me.maximumNumberOfIterations, 0.0, 1.1 * primer_coste, true)?;
    grafico.Graphics_textTop(false, &format!("Dimension of search space: {}", me.numberOfParameters));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use praat_graficos::{Op, Shape};

    #[test]
    fn traza_costes_y_rotulos_del_monitor() {
        let mut grafico = Graphics::Graphics_create(96).unwrap();
        grafico.Graphics_setWsViewport([0, 500, 0, 300]);
        grafico.Graphics_startRecording();
        let me = Minimizer {
            numberOfParameters: 2, maximumNumberOfIterations: 10, iteration: 3,
            history: vec![10.0, 6.0, 4.0, 0.0], ..Default::default()
        };
        dibuja_historia(&mut grafico, &me).unwrap();
        let grabacion = grafico.recording();
        assert!(grabacion.iter().any(|op| matches!(op, Op::Window(limites) if *limites == [0.0, 10.0, 0.0, 11.0])));
        let curvas: Vec<_> = grabacion.iter().filter_map(|op| match op {
            Op::Draw(Shape::Function(y, inicio, fin)) => Some((y.as_slice(), *inicio, *fin)),
            _ => None,
        }).collect();
        assert_eq!(curvas, [([10.0, 6.0, 4.0].as_slice(), 1.0, 3.0)]);
        for rotulo in ["Number of iterations", "Dimension of search space: 2"] {
            assert!(grabacion.iter().any(|op| matches!(op, Op::Draw(Shape::Text(_, texto)) if texto == rotulo)));
        }
    }
}

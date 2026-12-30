// SPDX-License-Identifier: GPL-3.0-or-later
//! La salida a pantalla de Graphics, dibujada en memoria y leída píxel a píxel. No se compara con Praat.exe.
#![allow(non_snake_case)]
use praat_ventanas::*;

const N: usize = 200;
/// Un papel de 200 x 200 a 100 puntos por pulgada, sin archivo.
fn papel() -> GraphicsScreen {
    let mut g = Graphics_create_pngfile(std::path::Path::new("D:/Nada-pruebas/lead-ventanas/no-se-guarda.png"), 100, 0.0, 2.0, 0.0, 2.0);
    g.d_isPng = false;
    Graphics_setViewport(g, 0.0, 2.0, 0.0, 2.0);
    Graphics_setWindow(g, 0.0, 200.0, 0.0, 200.0);
    g
}
/// (x desde la izquierda, y desde arriba) -> 0xRRGGBB
fn foto(g: GraphicsScreen) -> impl Fn(usize, usize) -> u32 {
    let (w, h, b) = pixeles_de(g.d_gdiBitmap);
    assert_eq!((w, h), (N as i32, N as i32));
    move |x, y| { let p = ((N - 1 - y) * N + x) * 4; u32::from_le_bytes([b[p], b[p + 1], b[p + 2], 0]) }
}
/// Lo que ocupa lo que no es blanco: x1, x2, y1, y2, cuántos píxeles.
fn caja(g: GraphicsScreen) -> (usize, usize, usize, usize, usize) {
    let f = foto(g);
    let mut r = (N, 0, N, 0, 0);
    for y in 0..N { for x in 0..N { if f(x, y) != 0xFFFFFF { r = (r.0.min(x), r.1.max(x), r.2.min(y), r.3.max(y), r.4 + 1) } } }
    r
}
#[test]
fn formas() {
    let g = papel();
    assert_eq!(caja(g).4, 0);
    Graphics_setColour(g, colour(1.0, 0.0, 0.0));
    Graphics_fillRectangle(g, 50.0, 100.0, 20.0, 60.0);
    assert_eq!(caja(g), (50, 99, 140, 179, 50 * 40)); // sin pluma, GDI quita un píxel a la derecha y abajo
    assert_eq!(foto(g)(60, 150), 0xFF0000);
    let g = papel();
    Graphics_rectangle(g, 50.0, 100.0, 20.0, 60.0);
    assert_eq!(caja(g), (50, 100, 140, 180, 2 * 51 + 2 * 39));
    let g = papel();
    Graphics_line(g, 10.0, 100.0, 110.0, 100.0);
    assert_eq!((caja(g).2, caja(g).3), (100, 100));
    Graphics_setLineWidth(g, 5.0);
    Graphics_line(g, 10.0, 100.0, 110.0, 100.0);
    assert_eq!(caja(g).3 - caja(g).2, 4);
    let g = papel();
    Graphics_fillArea(g, &[10.0, 50.0, 50.0, 10.0], &[10.0, 10.0, 50.0, 50.0]);
    assert_eq!(caja(g), (10, 49, 150, 189, 1600));
    let g = papel();
    Graphics_fillCircle(g, 100.0, 100.0, 40.0);
    let c = caja(g);
    assert!((c.4 as f64 - std::f64::consts::PI * 39.5 * 39.5).abs() < 100.0 && c.0 == 60 && c.2 == 60, "{c:?}");
    assert_eq!((rayas(1, 1, 100), rayas(2, 1, 100), rayas(3, 4, 300)), (vec![1, 2], vec![5, 2], vec![24, 9, 9, 9]));
    // Resaltar multiplica: lo blanco pasa a rosa y lo negro sigue negro.
    let g = papel();
    Graphics_fillRectangle(g, 0.0, 100.0, 0.0, 200.0);
    Graphics_highlight(g, 50.0, 150.0, 50.0, 150.0);
    let f = foto(g);
    assert_eq!((f(75, 100), f(125, 100), f(175, 100)), (0, 0xFFD2D2, 0xFFFFFF));
    // XOR dos veces deja todo como estaba, también las letras.
    for _ in 0..2 { Graphics_xorOn(g, Melder_RED); Graphics_line(g, 0.0, 0.0, 200.0, 200.0); Graphics_text(g, 120.0, 100.0, "hola"); Graphics_xorOff(g) }
    let h = foto(g);
    assert!((0..N).all(|y| (0..N).all(|x| f(x, y) == h(x, y))));
}
#[test]
fn imagenes() {
    // Pocas celdas: rectángulos. La fila 1 va abajo; más valor, más oscuro.
    let g = papel();
    Graphics_cellArray(g, &[0.0, 1.0, 0.5, 0.0], 2, 2, 0.0, 200.0, 0.0, 200.0, 0.0, 1.0);
    let f = foto(g);
    assert_eq!((f(50, 150), f(150, 150), f(50, 50), f(150, 50)), (0xFFFFFF, 0, 0x7F7F7F, 0xFFFFFF));
    // Muchas celdas: mapa de bits.
    let z: Vec<f64> = (0..10000).map(|i| (i % 100) as f64).collect();
    let g = papel();
    Graphics_cellArray(g, &z, 100, 100, 0.0, 200.0, 0.0, 200.0, 0.0, 99.0);
    let f = foto(g);
    for x in 0..N { let k = 255 - ((x / 2) as f64 * 255.0 / 99.0).ceil() as i64; assert!((f(x, 77) as i64 & 255) - k <= 1, "{x}: {:x} {k}", f(x, 77)) }
    // Interpolada: rampa suave de blanco a negro; en color, los tres planos en su sitio.
    let g = papel();
    Graphics_image(g, &[0.0, 1.0], 1, 2, 0.0, 200.0, 0.0, 200.0, 0.0, 1.0);
    let f = foto(g);
    assert_eq!((f(10, 100), f(100, 100) & 255, f(190, 100)), (0xFFFFFF, 127, 0));
    let g = papel();
    Graphics_image_colour(g, &[1.0, 0.5, 0.0, 0.0, 1.0, 0.5, 0.0, 0.0], 2, 1, 0.0, 200.0, 0.0, 200.0, 0.0, 1.0);
    assert_eq!(foto(g)(100, 100), 0xFF7F00);
}
#[test]
fn textos() {
    let g = papel();
    Graphics_setFontSize(g, 20.0);
    Graphics_setTextAlignment(g, Graphics_LEFT, Graphics_BASELINE);
    Graphics_text(g, 20.0, 100.0, "H");
    let c = caja(g);
    assert!(c.0 >= 20 && c.0 <= 24 && (98..=100).contains(&c.3) && (18..=21).contains(&(c.3 - c.2)), "{c:?}");
    let ancho = |s: &str| Graphics_textWidth(g, s);
    assert!((ancho("HH") - 2.0 * ancho("H")).abs() < 1e-9);
    assert!((g.textX - (20.0 + 1.0 + 0.1 / 72.0 * 2000.0 + ancho("H"))).abs() < 1e-9);
    for (a, b) in [("\\ae", "æ"), ("\\sw", "ə"), ("%a", "a"), ("\"a\"", "“a”"), ("a\nb", "a b")] { let m = |s| parseTextIntoCellsLinesRuns(g, s).iter().map(|l| l.kar).collect::<Vec<_>>(); assert_eq!(m(a), m(b), "{a}") }
    let e = |s: &str| parseTextIntoCellsLinesRuns(g, s).iter().take_while(|l| l.kar != 0).map(|l| (char::from_u32(l.kar).unwrap(), l.style, l.baseline, l.size)).collect::<Vec<_>>();
    assert_eq!(e("%ab"), [('a', 2, 0, 100), ('b', 0, 0, 100)]);
    assert_eq!(e("%%ab%c"), [('a', 2, 0, 100), ('b', 2, 0, 100), ('c', 0, 0, 100)]);
    assert_eq!(e("x^2_i"), [('x', 0, 0, 100), ('2', 0, 34, 80), ('i', 0, -25, 80)]);
    assert_eq!(e("\\s{a}b"), [('a', 0, 0, 80), ('b', 0, 0, 100)]);
    // La letra 90 grados: alta en vez de ancha.
    let g = papel();
    Graphics_setTextRotation(g, 90.0);
    Graphics_text(g, 100.0, 50.0, "mmmmmmm");
    let c = caja(g);
    assert!(c.3 - c.2 > 4 * (c.1 - c.0), "{c:?}");
    assert_eq!(nombre_de_letra(g.d_gdiGraphicsContext, 2, 0), "Courier New");
}
#[test]
fn enlaces() {
    let g = papel();
    Graphics_setAtSignIsLink(g, true);
    Graphics_text(g, 10.0, 100.0, "ver @Pitch o @@To Pitch...|esto@ y @@A: ||B@");
    let l = Graphics_getLinks();
    println!("{l:?}");
    assert_eq!(l.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["Pitch", "To Pitch...", "A: B"]);
    assert!(l.windows(2).all(|p| p[0].x2 < p[1].x1) && l.iter().all(|x| x.x1 < x.x2 && x.y1 > x.y2));
    let texto: String = parseTextIntoCellsLinesRuns(g, "@@To Pitch...|esto@ x").iter().filter_map(|c| char::from_u32(c.kar)).filter(|c| *c != '\0').collect();
    assert_eq!(texto, "esto x");
}
#[test]
fn funciones() {
    let g = papel();
    Graphics_setWindow(g, 0.0, 1.0, -1.0, 1.0);
    let y: Vec<f64> = (0..10000).map(|i| (i as f64 * 0.7).sin()).collect();
    let p = puntos_de_funcion(g, |i| y[i as usize - 1], 1, 10000, 0.0, 1.0);
    assert_eq!((p[0][0], p.last().unwrap()[0]), (0.0, 200.0)); // una columna de más, como en C++
    assert!(p.iter().all(|q| q[1] >= 0.0 && q[1] <= 200.0));
    let q = puntos_de_funcion(g, |i| y[i as usize - 1], 1, 100, 0.0, 1.0);
    assert_eq!(q.len(), 100);
    // Lo que se sale de la ventana se queda en el borde.
    assert!(puntos_de_funcion(g, |i| i as f64 * 100.0, 1, 50, 0.0, 1.0).iter().all(|q| q[1] == 0.0));
}
#[test]
fn grabacion() {
    // Grabar y repetir da los mismos píxeles que dibujar.
    let dibuja = |g| {
        Graphics_setLineType(g, Graphics_DRAWN); // al grabar también cambia el estado: sin esto, la repetición empezaría a rayas
        Graphics_setFont(g, kGraphics_font_HELVETICA);
        Graphics_setInner(g);
        Graphics_setWindow(g, 0.0, 10.0, 0.0, 10.0);
        Graphics_setColour(g, Melder_BLUE);
        Graphics_arrow(g, 1.0, 1.0, 9.0, 9.0);
        Graphics_arcArrow(g, 5.0, 5.0, 3.0, 20.0, 160.0, true, true);
        Graphics_setLineType(g, Graphics_DASHED);
        Graphics_polyline(g, &[0.0, 5.0, 10.0], &[10.0, 0.0, 10.0]);
        Graphics_function(g, &[1.0, 4.0, 2.0, 8.0], 0.0, 10.0);
        Graphics_image(g, &[0.0, 1.0, 0.5, 0.2], 2, 2, 7.0, 9.0, 1.0, 3.0, 0.0, 1.0);
        Graphics_setFont(g, kGraphics_font_TIMES);
        Graphics_text(g, 2.0, 5.0, "%año \\al\\be^2 “x”");
        Graphics_rectangleText_wrapAndTruncate(g, 0.0, 4.0, 5.0, 10.0, "unas cuantas palabras");
        Graphics_roundedRectangle(g, 1.0, 3.0, 1.0, 3.0, 2.0);
        Graphics_unsetInner(g);
    };
    let a = papel();
    dibuja(a);
    let b = papel();
    Graphics_startRecording(b);
    dibuja(b);
    Graphics_markGroup(b);
    let marca = b.record.len() - 2;
    Graphics_line(b, 0.0, 0.0, 1.0, 1.0);
    Graphics_stopRecording(b);
    assert_eq!(caja(b).4, 0);
    Graphics_undoGroup(b);
    assert_eq!(b.record.len(), marca);
    Graphics_play(b, b);
    let (f, h) = (foto(a), foto(b));
    assert!(caja(a).4 > 500);
    assert!((0..N).all(|y| (0..N).all(|x| f(x, y) == h(x, y))));
    // Lo grabado en praat-graficos llega entero.
    let mut o = praat_graficos::Graphics::Graphics_create(100).unwrap();
    o.Graphics_startRecording();
    o.Graphics_setWindow(0.0, 1.0, -0.1, 1.0 / 3.0).unwrap();
    o.Graphics_image(&[&[0.1, 1e-300, 3.0], &[-0.0, 1e300, 1.0 / 3.0]], 0.0, 1.0, 0.0, 1.0, 0.1, 0.7).unwrap();
    o.Graphics_text(0.5, 0.25, "año");
    let c = papel();
    Graphics_startRecording(c);
    Graphics_clearRecording(c);
    Graphics_setWindow(c, 0.0, 1.0, -0.1, 1.0 / 3.0);
    Graphics_image(c, &[0.1, 1e-300, 3.0, -0.0, 1e300, 1.0 / 3.0], 2, 3, 0.0, 1.0, 0.0, 1.0, 0.1, 0.7);
    Graphics_text(c, 0.5, 0.25, "año");
    let d = Graphics_create(100);
    anade_grabacion(d, &o);
    let bits = |g: GraphicsScreen| g.record.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(c), bits(d));
}
#[test]
fn mas_formas() {
    let una = |f: &dyn Fn(GraphicsScreen)| { let g = papel(); f(g); let c = caja(g); ((c.0, c.1, c.2, c.3), c.4) };
    let lleno = |g: f64| std::f64::consts::PI * g * g;
    // Círculo de radio 40 en (100, 100), vacío: ocupa lo mismo que el lleno, con mucho menos.
    let (c, n) = una(&|g| Graphics_circle(g, 100.0, 100.0, 40.0));
    assert!(c == (60, 139, 60, 139) && n < 400, "{c:?} {n}");
    // 25.4 mm son 100 píxeles.
    let (c, _) = una(&|g| Graphics_circle_mm(g, 100.0, 100.0, 25.4));
    assert_eq!(c, (50, 149, 50, 149));
    let (_, n) = una(&|g| Graphics_fillCircle_mm(g, 100.0, 100.0, 25.4));
    assert!((n as f64 - lleno(49.5)).abs() < 150.0, "{n}");
    assert_eq!(una(&|g| Graphics_rectangle_mm(g, 100.0, 100.0, 25.4, 12.7)).0, (50, 150, 75, 125));
    assert_eq!(una(&|g| Graphics_fillRectangle_mm(g, 100.0, 100.0, 25.4, 12.7)), ((50, 149, 75, 124), 5000));
    let (c, n) = una(&|g| Graphics_fillEllipse(g, 20.0, 180.0, 60.0, 140.0));
    assert!(c.0 == 20 && c.2 == 60 && (n as f64 - lleno(1.0) * 80.0 * 40.0).abs() < 250.0, "{c:?} {n}");
    let (c, n) = una(&|g| Graphics_ellipse(g, 20.0, 180.0, 60.0, 140.0));
    assert!(c.0 == 20 && c.2 == 60 && n < 600, "{c:?} {n}");
    // Un cuarto de círculo, arriba a la derecha.
    let (c, _) = una(&|g| Graphics_arc(g, 100.0, 100.0, 40.0, 0.0, 90.0));
    assert!(c.0 >= 99 && c.3 <= 101 && c.1 >= 139 && c.2 <= 61, "{c:?}");
    let (_, n) = una(&|g| Graphics_fillRoundedRectangle(g, 20.0, 180.0, 60.0, 140.0, 3.0));
    assert!(n > 12000 && n < 160 * 80, "{n}");
    // Un polígono cerrado vuelve al principio.
    assert_eq!(una(&|g| Graphics_polyline_closed(g, &[10.0, 50.0, 50.0], &[10.0, 10.0, 50.0])).0, (10, 50, 150, 190));
    // Al revés también vale, y el gris 0.5.
    let g = papel();
    Graphics_setGrey(g, 0.5);
    Graphics_fillRectangle(g, 100.0, 50.0, 60.0, 20.0);
    assert_eq!((caja(g).4, foto(g)(60, 150)), (2000, 0x7F7F7F));
    // Doble flecha: dos puntas.
    let (c, n) = una(&|g| Graphics_doubleArrow(g, 20.0, 100.0, 180.0, 100.0));
    assert!(c.0 <= 21 && c.1 >= 178 && c.3 - c.2 > 4 && n > 200, "{c:?} {n}");
    // Las medidas y su vuelta.
    let g = papel();
    assert_eq!((Graphics_dxMMtoWC(g, 25.4), Graphics_dxWCtoMM(g, 100.0), Graphics_WCtoDC(g, 50.0, 50.0)), (100.0, 25.4, (50, 150)));
    assert!((Graphics_distanceWCtoMM(g, 0.0, 0.0, 30.0, 40.0) - 12.7).abs() < 1e-12);
}
#[test]
fn tamanno_del_papel() {
    use windows_sys::Win32::Graphics::Gdi::*;
    let con = |f: &dyn Fn(&mut DEVMODEW)| unsafe { let mut d: DEVMODEW = std::mem::zeroed(); f(&mut d); papel_de(&d) };
    assert_eq!(con(&|_| ()), (300, 1000, 1000));
    // A4 a 600 puntos, y tumbado; un número raro es carta.
    assert_eq!(con(&|d| { d.dmFields = DM_YRESOLUTION | DM_PAPERSIZE; d.dmYResolution = 600; d.Anonymous1.Anonymous1.dmPaperSize = 9 }), (600, 4960, 7015));
    assert_eq!(con(&|d| { d.dmFields = DM_PRINTQUALITY | DM_PAPERSIZE; d.Anonymous1.Anonymous1.dmPrintQuality = 600; d.Anonymous1.Anonymous1.dmPaperSize = 9; d.Anonymous1.Anonymous1.dmOrientation = 2 }), (600, 7015, 4960));
    assert_eq!(con(&|d| { d.dmFields = DM_PRINTQUALITY | DM_PAPERSIZE; d.Anonymous1.Anonymous1.dmPrintQuality = -4; d.Anonymous1.Anonymous1.dmPaperSize = 99 }), (300, 2550, 3300));
    assert_eq!(con(&|d| { d.dmFields = DM_YRESOLUTION | DM_PAPERWIDTH; d.dmYResolution = 254; d.Anonymous1.Anonymous1.dmPaperWidth = 2100; d.Anonymous1.Anonymous1.dmPaperLength = 2970 }), (254, 2100, 2970));
}

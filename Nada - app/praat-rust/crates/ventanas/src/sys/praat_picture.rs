// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/praat_picture.cpp. Copyright (C) 1992-2025 Paul Boersma.
//! Solo la ventana. Las órdenes de dibujo están en praat-graficos y se ejecutan sin ventana; después, `praat_picture_actualiza` copia
//! aquí la grabación, la selección y los ajustes, y vuelve a pintar.
use crate::*;
use praat_ordenes::ui::Valor;
use std::cell::{Cell, RefCell};

/// theForegroundPraatPicture
#[derive(Clone, PartialEq, Debug)]
pub struct PraatPicture { pub font: String, pub fontSize: f64, pub lineType: i32, pub colour: [f64; 3], pub lineWidth: f64, pub arrowSize: f64, pub speckleSize: f64, pub NDC: [f64; 4], pub ejes: [f64; 4] }
#[derive(Clone, Copy, Default)]
struct Menus { file: GuiMenu, edit: GuiMenu, margins: GuiMenu, world: GuiMenu, select: GuiMenu, pen: GuiMenu, font: GuiMenu, help: GuiMenu }
thread_local! {
    // sys/Printer.cpp, valores de Windows. No se abre la impresora.
    pub static AJUSTES_POSTSCRIPT: Cell<(bool, i32, i32)> = const { Cell::new((true, 0, 0)) };
    static praat_picture: Cell<Picture> = const { Cell::new(nulo()) };
    static thePictureWindow: Cell<GuiWindow> = const { Cell::new(nulo()) };
    static MENUS: Cell<Menus> = Cell::default();
    static praat_mouseSelectsInnerViewport: Cell<bool> = const { Cell::new(false) };
    static ESTADO: RefCell<Option<PraatPicture>> = const { RefCell::new(None) };
}
pub fn praat_thePicture() -> Picture { praat_picture.get() }
pub fn praat_thePictureWindow() -> GuiWindow { thePictureWindow.get() }
pub fn praat_picture_resolveMenu(menu: &str) -> GuiMenu {
    let m = MENUS.get();
    match menu { "File" => m.file, "Edit" => m.edit, "Margins" => m.margins, "World" => m.world, "Select" => m.select, "Font" => m.font, "Pen" => m.pen, "Help" => m.help, _ => m.edit }
}
/// La misma selección y los mismos ejes que usa el guion, sin redondear las coordenadas.
pub fn praat_picture_estado() -> PraatPicture {
    let mut estado = None;
    programa().con_dibujo(&mut |p| {
        let a = p.ajustes();
        estado = Some(PraatPicture {
            font: format!("{:?}", a.font), fontSize: a.fontSize, lineType: a.lineType,
            colour: a.colour, lineWidth: a.lineWidth, arrowSize: a.arrowSize, speckleSize: a.speckleSize,
            NDC: a.selection, ejes: a.ejes,
        });
    });
    estado.expect("ventana de dibujo")
}
fn marca(menu: &str, titulo: &str, si: bool) {
    if let Some(c) = praat_menuCommands().into_iter().find(|c| c.window.as_deref() == Some("Picture") && c.menu.as_deref() == Some(menu) && c.titulo() == titulo) { if let Boton::Item(i) = c.button { GuiMenuItem_check(i, si) } }
}
fn updateFontMenu(p: &PraatPicture) { for f in ["Helvetica", "Times", "Courier", "Palatino"] { marca("Font", f, p.font == f) } }
fn updateSizeMenu(p: &PraatPicture) { for s in [10, 12, 14, 18, 24] { marca("Font", &s.to_string(), p.fontSize == s as f64) } }
fn updateViewportMenu() { let i = praat_mouseSelectsInnerViewport.get(); marca("Select", "Mouse selects inner viewport", i); marca("Select", "Mouse selects outer viewport", !i) }
pub fn praat_picture_mouse_selects_inner_viewport() -> bool { praat_mouseSelectsInnerViewport.get() }

/// sys/praat_picture.cpp, praat_picture_prefsChanged.
pub fn praat_picture_restaura_preferencias(font: praat_graficos::Font, size: f64, interior: bool) {
    programa().con_dibujo(&mut |p| p.restaura_preferencias(font, size, interior));
    praat_mouseSelectsInnerViewport.set(interior);
    let me = praat_picture.get();
    if me.si() {
        Picture_setMouseSelectsInnerViewport(me, interior);
        praat_picture_actualiza("preferencias");
        if !batch() { updateViewportMenu(); }
    }
}
pub const COLORES: [(&str, [f64; 3]); 17] = [("Black", [0.0; 3]), ("White", [1.0; 3]), ("Red", [0.865, 0.034, 0.026]), ("Green", [0.000, 0.500, 0.069]), ("Blue", [0.000, 0.000, 0.828]), ("Yellow", [0.984, 0.951, 0.020]),
    ("Cyan", [0.009, 0.669, 0.918]), ("Magenta", [0.949, 0.033, 0.519]), ("Maroon", [0.5, 0.0, 0.0]), ("Lime", [0.0, 1.0, 0.0]), ("Navy", [0.0, 0.0, 0.5]), ("Teal", [0.0, 0.5, 0.5]), ("Purple", [0.5, 0.0, 0.5]), ("Olive", [0.5, 0.5, 0.0]),
    ("Pink", [1.0, 0.75, 0.75]), ("Silver", [0.75; 3]), ("Grey", [0.5; 3])];
fn updatePenMenu(p: &PraatPicture) {
    for (i, l) in ["Solid line", "Dotted line", "Dashed line", "Dashed-dotted line"].iter().enumerate() { marca("Pen", l, p.lineType == i as i32) }
    for (n, c) in COLORES { marca("Pen", n, p.colour == c) }
}
/// Lo que en C++ pasa mientras se dibuja: la ventana sube, se vuelve a pintar y los menús muestran los ajustes nuevos.
pub(crate) fn praat_picture_actualiza(funcion: &str) {
    let mut me = praat_picture.get();
    if me.nulo() { return; }
    let vieja = std::mem::take(&mut me.graphics.record);
    let mut fontSize = 0.0;
    programa().con_dibujo(&mut |p| { anade_grabacion(me.graphics, &p.graphics); fontSize = p.graphics.Graphics_inqFontSize() });
    let nueva = &me.graphics.record;
    let igual = vieja.len() == nueva.len() && vieja.iter().zip(nueva).all(|(a, b)| a.to_bits() == b.to_bits());
    let p = praat_picture_estado();
    if igual && ESTADO.with(|e| e.borrow().as_ref() == Some(&p)) { return; }
    me.graphics.fontSize = fontSize;
    Picture_setSelection(me, p.NDC);
    if !batch() {
        if !igual && !matches!(funcion, "GRAPHICS_Undo" | "GRAPHICS_Erase_all" | "GRAPHICS_Picture_readFromPraatPictureFile" | "READMANY_Data_readFromFile" | "preferencias") {
            let s = thePictureWindow.get().d_xmShell;
            XtMapWidget(s);
            XMapRaised(s.window)
        }
        updatePenMenu(&p);
        updateFontMenu(&p);
        updateSizeMenu(&p);
        Graphics_updateWs(me.graphics)
    }
    ESTADO.with(|e| *e.borrow_mut() = Some(p))
}
/// The user selected a new viewport in the picture window.
fn cb_selectionChanged(sel: [f64; 4]) {
    programa().con_dibujo(&mut |p| p.Picture_setSelection(sel[0], sel[1], sel[2], sel[3]));
    let [x1, x2, y1, y2] = sel;
    ESTADO.with(|e| if let Some(p) = e.borrow_mut().as_mut() { p.NDC = sel });
    let interior = praat_mouseSelectsInnerViewport.get();
    let fontSize = Graphics_inqFontSize(praat_picture.get().graphics);
    let (dx, dy) = if interior { ((fontSize * 4.2 / 72.0).min(0.4 * (x2 - x1)), (fontSize * 2.8 / 72.0).min(0.4 * (y2 - y1))) } else { (0.0, 0.0) };
    let v = [x1 + dx, x2 - dx, Picture_HEIGHT - y2 + dy, Picture_HEIGHT - y1 - dy].map(praat_melder::ftoa::single);
    UiHistory_write(&format!("\nSelect {} viewport: {}", if interior { "inner" } else { "outer" }, v.join(", ")))
}
pub fn praat_picture_exit() { let me = praat_picture.replace(nulo()); if me.si() { Graphics_destroy(me.graphics); if me.selectionGraphics.si() { Graphics_destroy(me.selectionGraphics) } } }

/// Entre OK y DO en los formularios de esta ventana.
pub(crate) fn praat_picture_ajusta(funcion: &str, me: UiForm) {
    let p = praat_picture_estado();
    let [x1, x2, y1, y2] = p.NDC;
    let marco = |dx: f64, dy: f64| { for (n, v) in [("left", x1 + dx), ("right", x2 - dx), ("top", Picture_HEIGHT - y2 + dy), ("bottom", Picture_HEIGHT - y1 - dy)] { UiForm_setReal(me, n, v) } };
    match funcion {
        "GRAPHICS_Font_size" => UiForm_setReal(me, "fontSize", p.fontSize as i64 as f64),
        "GRAPHICS_SelectInnerViewport" => marco((p.fontSize * 4.2 / 72.0).min(0.4 * (x2 - x1)), (p.fontSize * 2.8 / 72.0).min(0.4 * (y2 - y1))),
        "GRAPHICS_SelectOuterViewport" => marco(0.0, 0.0),
        "GRAPHICS_Line_width" => UiForm_setReal(me, "lineWidth", p.lineWidth),
        "GRAPHICS_Arrow_size" => UiForm_setReal(me, "arrowSize", p.arrowSize),
        "GRAPHICS_Speckle_size" => UiForm_setReal(me, "speckleSize", p.speckleSize),
        "GRAPHICS_Axes" => for (n, v) in ["left", "right", "bottom", "top"].into_iter().zip(p.ejes) { UiForm_setReal(me, n, v) },
        _ => (),
    }
}
/// sys/praat_picture.cpp:559, rama de Windows.
pub fn cambia_postscript(v: &[(String, Valor)]) -> R<()> {
    let valor = |clave: &str| v.iter().find(|x| x.0 == clave).map(|x| &x.1);
    match (valor("allowDirectPostscript"), valor("greyResolution"), valor("fontChoiceStrategy")) {
        (Some(Valor::Logico(directo)), Some(Valor::Opcion(gris @ 0..=1, _)), Some(Valor::Opcion(fuente @ 0..=3, _))) => {
            AJUSTES_POSTSCRIPT.set((*directo, *gris as i32, *fuente as i32));
            Ok(())
        }
        _ => throw("Invalid PostScript settings."),
    }
}
/// Las órdenes que necesitan la ventana, y las de guardar, que aquí las elige una persona en un cuadro de archivo.
pub(crate) fn praat_picture_orden(funcion: &str, dia: UiForm, _v: &[(String, Valor)]) -> Option<R<()>> {
    let me = praat_picture.get();
    if me.nulo() { return None; }
    let file = || UiFile_getFile(dia);
    let guarda = |que: &str, f: &dyn Fn(&praat_graficos::Picture) -> Result<Vec<u8>, String>| {
        let mut b = Ok(vec![]);
        programa().con_dibujo(&mut |p| b = f(p));
        b.and_then(|b| std::fs::write(file(), b).map_err(|_| format!("Cannot create file “{}”.", file().display()))).or_else(|e| throw(format!("{}\n{que} “{}”.", e.trim_end_matches('\n'), file().display())))
    };
    Some(match funcion {
        "GRAPHICS_MouseSelectsInnerViewport" | "GRAPHICS_MouseSelectsOuterViewport" => {
            let interior = funcion == "GRAPHICS_MouseSelectsInnerViewport";
            programa().con_dibujo(&mut |p| if interior { p.GRAPHICS_MouseSelectsInnerViewport() } else { p.GRAPHICS_MouseSelectsOuterViewport() });
            praat_mouseSelectsInnerViewport.set(interior);
            Picture_setMouseSelectsInnerViewport(me, interior);
            updateViewportMenu();
            Ok(())
        }
        "GRAPHICS_Print" => { Picture_print(me); Ok(()) }
        "GRAPHICS_Copy_picture_to_clipboard" => Picture_copyToClipboard(me),
        "GRAPHICS_Picture_writeToWindowsMetafile" => Picture_writeToWindowsMetafile(me, &file()),
        "GRAPHICS_Picture_writeToPngFile_300" => { Picture_writeToPngFile(me, &file(), 300); Ok(()) }
        "GRAPHICS_Picture_writeToPngFile_600" => { Picture_writeToPngFile(me, &file(), 600); Ok(()) }
        "GRAPHICS_Picture_writeToPraatPictureFile" => guarda("Cannot write Praat picture file", &|p| p.Picture_writeToPraatPictureFile().map_err(|e| e.to_string())),
        orden @ ("GRAPHICS_Picture_writeToEpsFile" | "GRAPHICS_Picture_writeToFontlessEpsFile_xipa" |
                 "GRAPHICS_Picture_writeToFontlessEpsFile_silipa") => {
            let incluir = orden == "GRAPHICS_Picture_writeToEpsFile";
            let silipa = orden == "GRAPHICS_Picture_writeToFontlessEpsFile_silipa";
            guarda("Picture not written to EPS file", &|p| {
                let (_, gris, fuente) = AJUSTES_POSTSCRIPT.get();
                p.graphics.epsfile_con_ajustes(600, p.ajustes().selection,
                    incluir, silipa, fuente, gris == 1).map_err(|e| e.to_string())
            })
        }
        _ => return None,
    })
}
pub fn praat_picture_init(showPictureWindowAtStartUp: bool) {
    const MARGIN: i32 = 2;
    let resolution = Gui_getResolution();
    if !batch() {
        let [screenX, screenY, screenWidth, _] = Gui_getWindowPositioningBounds();
        let (width, height) = (6 * resolution + 22, 9 * resolution + 24);
        let v = GuiWindow_create((screenX + screenWidth - width as f64 - 17.0) as i32, screenY as i32, width, height, 400, 200, "Praat Picture", None, 0);
        GuiWindow_addMenuBar(v);
        thePictureWindow.set(v);
        let crea = |t| GuiMenu_createInWindow(v, t, 0);
        MENUS.set(Menus { file: crea("File"), edit: crea("Edit"), margins: crea("Margins"), world: crea("World"), select: crea("Select"), pen: crea("Pen"), font: crea("Font"), help: crea("Help") })
    }
    repasa("praat_picture_init");
    let mut area = nulo();
    if !batch() {
        let s = GuiScrolledWindow_createShown(thePictureWindow.get(), MARGIN, 0, Machine_getMenuBarBottom() + MARGIN, 0, 1, 1, 0);
        area = GuiDrawingArea_createShownInScrolledWindow(s, resolution * Picture_WIDTH as i32, resolution * Picture_HEIGHT as i32, Default::default(), 0);
        GuiThing_show(thePictureWindow.get())
    }
    let me = Picture_create(area, !batch());
    praat_picture.set(me);
    Picture_setSelectionChangedCallback(me, cb_selectionChanged);
    let p = praat_picture_estado();
    if !batch() {
        updatePenMenu(&p);
        updateFontMenu(&p);
        updateSizeMenu(&p);
        updateViewportMenu();
        if !showPictureWindowAtStartUp { unsafe { windows_sys::Win32::UI::WindowsAndMessaging::ShowWindow(thePictureWindow.get().d_xmShell.window, 0); } }
    }
    ESTADO.with(|e| *e.borrow_mut() = Some(p))
}

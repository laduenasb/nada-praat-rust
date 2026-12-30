// SPDX-License-Identifier: GPL-3.0-or-later
//! Los controles, contra lo que dice la fuente (motifEmulator.cpp y Gui*.cpp). No se comparan con Praat.exe.
#![allow(non_snake_case)]
#[path = "comun.rs"] mod comun;
use comun::*;
use praat_ventanas::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn ventana(r: &Registro) -> GuiWindow {
    let r = r.clone();
    let v = GuiWindow_create(50, 60, 800, 600, 0, 0, "Prueba", cb(move |()| { r.di("cierra"); Ok(()) }), 0);
    v
}
#[test]
fn geometria() {
    en_escritorio("geometria", || {
        let r = Registro::default();
        let v = ventana(&r);
        GuiWindow_addMenuBar(v);
        GuiMenu_createInWindow(v, "File", 0); // con la barra vacía saldría 20 píxeles más alta: se cuenta SM_CYMENU, pero no ocupa
        let nada = || cb(|_: GuiButtonEvent| Ok(()));
        // Las cuatro esquinas y los lados estirados: GuiControl::v_positionInForm.
        let fijo = GuiButton_createShown(v, 10, 90, 20, 40, "fijo", nada(), 0);
        let derecha = GuiButton_createShown(v, -100, -20, -50, -30, "derecha", nada(), 0);
        let ancho = GuiButton_createShown(v, 10, -10, 100, 120, "ancho", nada(), 0);
        let todo = GuiButton_createShown(v, 200, 0, 200, 0, "todo", nada(), 0);
        GuiThing_show(v);
        vacia();
        assert_eq!(titulo(v.d_xmShell.window), "Prueba");
        assert_eq!((GuiShell_getShellWidth(v), GuiShell_getShellHeight(v)), (800, 600));
        let f = |b: GuiButton| { assert_eq!(sitio(b.d_widget), modelo(b.d_widget)); modelo(b.d_widget) };
        assert_eq!(f(fijo), [10, 20, 80, 20]);
        assert_eq!(f(derecha), [700, 550, 80, 20]);
        assert_eq!(f(ancho), [10, 100, 780, 20]);
        assert_eq!(f(todo), [200, 200, 600, 400]);
        // Al estirar la ventana por fuera, cada uno sigue su borde.
        unsafe {
            let mut a = std::mem::zeroed();
            GetWindowRect(v.d_xmShell.window, &mut a);
            MoveWindow(v.d_xmShell.window, a.left, a.top, a.right - a.left + 100, a.bottom - a.top + 50, 1);
        }
        vacia();
        assert_eq!(f(fijo), [10, 20, 80, 20]);
        assert_eq!(f(derecha), [800, 600, 80, 20]);
        assert_eq!(f(ancho), [10, 100, 880, 20]);
        assert_eq!(f(todo), [200, 200, 700, 450]);
        // La cruz llama y no esconde.
        envia(v.d_xmShell.window, WM_CLOSE, 0, 0);
        assert_eq!(r.saca(), ["cierra"]);
        assert!(visible(v.d_xmShell));
        GuiControl_move(fijo, 30, 40);
        GuiControl_setSize(fijo, 55, 22);
        assert_eq!(f(fijo), [30, 40, 55, 22]);
        GuiThing_hide(v);
        assert!(!visible(v.d_widget));
        GuiObject_destroy(v.d_xmShell);
        assert_eq!(Gui_getNumberOfMotifWidgets(), 0);
    })
}
#[test]
fn botones() {
    en_escritorio("botones", || {
        let r = Registro::default();
        let v = ventana(&r);
        let (r1, r2, r3) = (r.clone(), r.clone(), r.clone());
        let b = GuiButton_createShown(v, 10, 90, 20, 40, "Uno & dos", cb(move |e: GuiButtonEvent| { r1.di(format!("clic {}", e.shiftKeyPressed)); Ok(()) }), 0);
        let malo = GuiButton_createShown(v, 10, 90, 50, 70, "Malo", cb(|_| throw("No puedo.")), GuiButton_DEFAULT);
        let c = GuiCheckButton_createShown(v, 100, 190, 20, 40, "marca", cb(move |e: GuiCheckButtonEvent| { r2.di(format!("marca {}", GuiCheckButton_getValue(e.toggle))); Ok(()) }), GuiCheckButton_SET);
        GuiRadioGroup_begin();
        let radios: Vec<_> = (0..3).map(|i| { let r = r3.clone(); GuiRadioButton_createShown(v, 200, 290, 20 + 20 * i, 40 + 20 * i, &format!("r{i}"), cb(move |e: GuiRadioButtonEvent| { r.di(format!("radio {}", e.position)); Ok(()) }), if i == 1 { GuiRadioButton_SET } else { 0 }) }).collect();
        GuiRadioGroup_end();
        let l = GuiLabel_createShown(v, 300, 400, 20, 36, "R&D", GuiLabel_RIGHT);
        GuiThing_show(v);
        vacia();
        assert_eq!(titulo(b.d_widget.window), "Uno && dos");
        assert_eq!(titulo(l.d_widget.window), "R&&D");
        GuiLabel_setText(l, "otro");
        assert_eq!(titulo(l.d_widget.window), "otro");
        envia(b.d_widget.window, BM_CLICK, 0, 0);
        assert_eq!(r.saca(), ["clic false"]);
        envia(malo.d_widget.window, BM_CLICK, 0, 0);
        Gui_injectMessageProcs(v);
        envia(malo.d_widget.window, BM_CLICK, 0, 0);
        assert_eq!(mensajes(), [("Message".into(), "No puedo.\nYour click on button \"Malo\" was not completely handled.\n".into())]);
        // Un botón gris no responde al ratón.
        GuiThing_setSensitive(b, false);
        unsafe { assert_eq!(IsWindowEnabled(b.d_widget.window), 0) }
        GuiThing_setSensitive(b, true);
        assert!(GuiCheckButton_getValue(c));
        envia(c.d_widget.window, BM_CLICK, 0, 0);
        assert_eq!(r.saca(), ["marca false"]);
        GuiCheckButton_setValue(c, true);
        assert!(GuiCheckButton_getValue(c) && r.saca().is_empty());
        let v3 = |x: &[GuiRadioButton]| x.iter().map(|b| GuiRadioButton_getValue(*b)).collect::<Vec<_>>();
        assert_eq!(v3(&radios), [false, true, false]);
        envia(radios[2].d_widget.window, BM_CLICK, 0, 0);
        assert_eq!((v3(&radios), r.saca()), (vec![false, false, true], vec!["radio 3".to_string()]));
        GuiRadioButton_set(radios[0]);
        assert_eq!((v3(&radios), r.saca().len()), (vec![true, false, false], 0));
    })
}
#[test]
fn barras() {
    en_escritorio("barras", || {
        let r = Registro::default();
        let v = ventana(&r);
        let r1 = r.clone();
        let b = GuiScrollBar_createShown(v, 0, 800, 580, 600, [0.0, 1000.0, 0.0, 100.0, 10.0, 80.0], cb(move |e: GuiScrollBarEvent| { r1.di(format!("{}", GuiScrollBar_getValue(e.scrollBar))); Ok(()) }), GuiScrollBar_HORIZONTAL);
        GuiThing_show(v);
        vacia();
        let h = b.d_widget.window;
        let mueve = |c: i32| { envia(b.d_widget.parent.window, WM_HSCROLL, c as u32 as usize, h as isize); };
        mueve(SB_LINERIGHT); mueve(SB_PAGERIGHT); mueve(SB_LINELEFT); mueve(SB_PAGELEFT); mueve(SB_PAGELEFT);
        assert_eq!(r.saca(), ["10", "90", "80", "0", "0"]); // en el tope avisa igual
        mueve(SB_BOTTOM);
        println!("SB_BOTTOM {:?}", r.saca());
        GuiScrollBar_set(b, f64::NAN, f64::NAN, 300.0, f64::NAN, 25.0, f64::NAN);
        assert_eq!((GuiScrollBar_getValue(b), GuiScrollBar_getSliderSize(b), r.saca().len()), (300.0, 100.0, 0));
        let mut i = windows_sys::Win32::UI::WindowsAndMessaging::SCROLLINFO { cbSize: 28, fMask: SIF_ALL, nMin: 0, nMax: 0, nPage: 0, nPos: 0, nTrackPos: 0 };
        unsafe { GetScrollInfo(h, SB_CTL, &mut i); }
        assert_eq!((i.nMin, i.nMax, i.nPage, i.nPos), (0, 32767, 3276, ((32767.0 - 3276.0) * 300.0 / 900.0) as i32));
        mueve(SB_LINERIGHT);
        assert_eq!(r.saca(), ["325"]);
        GuiScrollBar_set(b, 0.0, 1000.0, 950.0, 100.0, 1.0, 1.0);
        assert_eq!(mensajes().len(), 0); // aún sin cuadros
        let s = GuiScale_createShown(v, 10, 210, 10, 30, 0, 100, 40, 0);
        GuiScale_setValue(s, 55);
        assert_eq!(s.d_widget.value, 55);
        let p = GuiProgressBar_createShown(v, 10, 210, 40, 60, 0);
        GuiProgressBar_setValue(p, 0.25);
        assert_eq!(p.d_widget.value, 2500);
        // Una ventana con barras y dentro algo mayor.
        let sw = GuiScrolledWindow_createShown(v, 300, 500, 10, 210, 1, 1, 0);
        let area = GuiDrawingArea_createShownInScrolledWindow(sw, 1000, 150, Default::default(), 0);
        vacia();
        let (hb, vb) = (sw.d_widget.motiff.scrolledWindow.horizontalBar, sw.d_widget.motiff.scrolledWindow.verticalBar);
        println!("clip {:?} work {:?} barras {:?} {:?}", modelo(sw.d_widget.motiff.scrolledWindow.clipWindow), modelo(area.d_widget), modelo(hb), modelo(vb));
        assert_eq!((hb.maximum, hb.sliderSize), (1000, 183));
        assert_eq!((vb.maximum, vb.sliderSize), (150, 150));
        let x0 = area.d_widget.x;
        envia(hb.parent.window, WM_HSCROLL, SB_PAGERIGHT as usize, hb.window as isize);
        assert_eq!((hb.value, area.d_widget.x), (169, x0 - 169));
        assert_eq!(sitio(area.d_widget)[0], area.d_widget.x);
    })
}
#[test]
fn menus() {
    en_escritorio("menus", || {
        let r = Registro::default();
        let v = ventana(&r);
        GuiWindow_addMenuBar(v);
        let di = |s: &str| { let (r, s) = (r.clone(), s.to_string()); cb(move |_: GuiMenuItemEvent| { r.di(s.clone()); Ok(()) }) };
        let archivo = GuiMenu_createInWindow(v, "File", 0);
        let ayuda = GuiMenu_createInWindow(v, "Help", 0);
        let editar = GuiMenu_createInWindow(v, "Edit", GuiMenu_INSENSITIVE);
        let abre = GuiMenu_addItem(archivo, "Open R&D...", b'O' as u32, di("abre"));
        GuiMenu_addSeparator(archivo);
        let marca = GuiMenu_addItem(archivo, "Marked", GuiMenu_CHECKBUTTON | GuiMenu_TOGGLE_ON, di("marca"));
        let gris = GuiMenu_addItem(archivo, "Grey", GuiMenu_INSENSITIVE, di("gris"));
        GuiMenu_addItem(archivo, "Section:", 0, None);
        GuiMenu_addItem(archivo, "Bigger", b'+' as u32 | GuiMenu_OPTION, di("mayor"));
        GuiMenu_addItem(archivo, "Next", GuiMenu_TAB, di("sigue"));
        GuiMenu_addItem(archivo, "Fin", GuiMenu_F1 + 4 | GuiMenu_SHIFT, di("f5"));
        let sub = GuiMenu_createInMenu(archivo, "More", 0);
        let hondo = GuiMenu_addItem(sub, "Deep", 0, di("hondo"));
        GuiMenu_addItem(editar, "Cut", b'X' as u32, di("corta"));
        GuiMenu_addItem(ayuda, "About", 0, di("ayuda"));
        GuiThing_show(v);
        vacia();
        let barra = unsafe { GetMenu(v.d_xmShell.window) };
        // Help siempre la última; File y Edit delante.
        assert_eq!(menu(barra).iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["File", "Edit", "Help"]);
        let m = menu(archivo.d_widget.nat.handle);
        println!("{m:?} | {:?}", menu(barra));
        assert_eq!(m.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["Open R&&D...\tCtrl+O", "---", "Marked", "Grey", "\u{25BC} Section:", "Bigger\tCtrl+Alt+Shift++", "Next\tTab", "Fin\tShift+F5", "More"]);
        assert_eq!((m[2].1, m[3].1), (MFS_CHECKED, MF_GRAYED));
        assert_eq!(menu(sub.d_widget.nat.handle), [("Deep".to_string(), 0)]);
        elige(abre.d_widget); elige(hondo.d_widget); elige(marca.d_widget);
        assert_eq!(r.saca(), ["abre", "hondo", "marca"]);
        assert_eq!(menu(archivo.d_widget.nat.handle)[2].1, 0); // la marca se quita sola
        GuiMenuItem_check(marca, true);
        assert_eq!(menu(archivo.d_widget.nat.handle)[2].1, MFS_CHECKED);
        GuiThing_setSensitive(gris, true);
        GuiMenuItem_setText(gris, "Not grey");
        assert_eq!(menu(archivo.d_widget.nat.handle)[3], ("Not grey".to_string(), 0));
        GuiThing_setSensitive(archivo, false);
        assert_eq!(menu(barra)[0].1, MF_GRAYED);
        GuiThing_setSensitive(archivo, true);
        // Atajos, por el bucle principal.
        let h = v.d_widget.window;
        pulsa(h, b'O' as u16, &[VK_CONTROL]);
        assert_eq!(r.saca(), ["abre"]);
        pulsa(h, VK_F5, &[VK_SHIFT]);
        assert_eq!(r.saca(), ["f5"]);
        pulsa(h, VK_F5, &[]);
        pulsa(h, b'O' as u16, &[]);
        assert_eq!(r.saca().len(), 0);
        pulsa(h, VK_TAB, &[]);
        assert_eq!(r.saca(), ["sigue"]);
        // Un botón que abre un menú, como los de la ventana de objetos.
        let b = GuiMenu_createInForm(v, 100, 300, 100, 124, "Draw -", 0);
        GuiMenu_addItem(b, "Paint", 0, di("pinta"));
        assert_eq!(titulo(b.d_cascadeButton.d_widget.window), "\u{202F}\u{202F}   Draw  >");
        assert_eq!((modelo(b.d_xmMenuBar), modelo(b.d_cascadeButton.d_widget)), ([100, 100, 200, 28], [2, 2, 196, 24]));
        GuiThing_hide(b.d_cascadeButton); // GuiThing_hide(b) falla: un menú de formulario no tiene d_xmMenuTitle, tampoco en C++
        assert!(!visible(b.d_cascadeButton.d_widget));
    })
}
#[test]
fn opciones_y_listas() {
    en_escritorio("opciones", || {
        let r = Registro::default();
        let v = ventana(&r);
        GuiWindow_addMenuBar(v); // sin ella, el primer menú de opciones se queda con la barra de la ventana, como en C++
        let o = GuiOptionMenu_createShown(v, 100, 260, 50, 70, 0);
        for t in ["uno", "dos", "tres"] { GuiOptionMenu_addOption(o, t) }
        GuiOptionMenu_setValue(o, 2);
        GuiThing_show(v);
        vacia();
        assert_eq!((GuiOptionMenu_getValue(o), titulo(o.d_xmCascadeButton.window)), (2, "dos".to_string()));
        println!("barra {:?} botón {:?}", modelo(o.d_xmMenuBar), modelo(o.d_xmCascadeButton));
        assert_eq!((modelo(o.d_xmMenuBar), modelo(o.d_xmCascadeButton)), ([96, 46, 168, 30], [4, 4, 160, 20]));
        envia(o.d_xmMenuBar.window, WM_COMMAND, o.d_options[2].d_widget.nat.id, 0); // TrackPopupMenu avisa a la madre del botón
        assert_eq!((GuiOptionMenu_getValue(o), titulo(o.d_xmCascadeButton.window)), (3, "tres".to_string()));
        assert_eq!(menu(o.d_widget.nat.handle).iter().map(|x| x.1).collect::<Vec<_>>(), [0, 0, MFS_CHECKED]);

        let l = GuiList_createShown(v, 0, 200, 100, 300, true, None);
        let r1 = r.clone();
        GuiList_setSelectionChangedCallback(l, cb(move |e: GuiListEvent| { r1.di(format!("{:?}", GuiList_getSelectedPositions(e.list))); Ok(()) }));
        for t in ["a", "b", "c", "d"] { GuiList_insertItem(l, t, 0) }
        GuiList_insertItem(l, "x", 2);
        assert_eq!(GuiList_getNumberOfItems(l), 5);
        GuiList_selectItem(l, 2); GuiList_selectItem(l, 4);
        assert_eq!(GuiList_getSelectedPositions(l), [2, 4]);
        GuiList_deselectItem(l, 2);
        assert_eq!(GuiList_getSelectedPositions(l), [4]);
        orden(l.d_widget, LBN_SELCHANGE);
        assert_eq!(r.saca(), ["[4]"]);
        GuiList_replaceItem(l, "z", 4); // pierde la selección
        assert_eq!(GuiList_getSelectedPositions(l), [0i64; 0]);
        GuiList_selectItem(l, 1);
        GuiList_deselectAllItems(l);
        assert_eq!(GuiList_getSelectedPositions(l).len(), 0);
        assert_eq!((GuiList_getTopPosition(l), GuiList_getBottomPosition(l)), (1, 5));
        GuiList_deleteItem(l, 5);
        assert_eq!(GuiList_getNumberOfItems(l), 4);
        GuiList_deleteAllItems(l);
        assert_eq!(GuiList_getNumberOfItems(l), 0);
        let s = GuiList_createShown(v, 200, 400, 100, 300, false, None);
        for t in ["a", "b", "c", "d"] { GuiList_insertItem(s, t, 0) }
        assert_eq!(GuiList_getSelectedPositions(s).len(), 0);
        GuiList_selectItem(s, 3);
        assert_eq!(GuiList_getSelectedPositions(s), [3]);
    })
}
#[test]
fn textos() {
    en_escritorio("textos", || {
        let r = Registro::default();
        let v = ventana(&r);
        let t = GuiText_createShown(v, 0, 400, 100, 300, GuiText_SCROLLED);
        let u = GuiText_createShown(v, 0, 400, 310, 330, 0);
        let r1 = r.clone();
        GuiText_setChangedCallback(t, cb(move |_| { r1.di("cambia"); Ok(()) }));
        GuiThing_show(v);
        vacia();
        GuiText_setString(t, "año\n𝄞 dos\ntres");
        assert_eq!(r.saca().len(), 0); // Windows no avisa al cambiar entero un texto de varias líneas
        assert_eq!(titulo(t.d_widget.window), "año\r\n𝄞 dos\r\ntres");
        assert_eq!(GuiText_getString(t), "año\n𝄞 dos\ntres");
        // Todas las posiciones van y vuelven, con saltos de dos letras y claves de sol de dos unidades.
        let n = GuiText_getString(t).chars().count() as i64;
        for a in 0..=n { for b in a..=n { GuiText_setSelection(t, a, b); let (_, x, y) = GuiText_getStringAndSelectionPosition(t); assert_eq!((x, y), (a, b)) } }
        GuiText_setSelection(t, 4, 9);
        assert_eq!(GuiText_getSelection(t).as_deref(), Some("𝄞 dos"));
        GuiText_setSelection(t, 5, 5);
        assert_eq!(GuiText_getSelection(t), None);
        GuiText_replace(t, 4, 5, "X\nY");
        assert_eq!(GuiText_getString(t), "año\nX\nY dos\ntres");
        GuiText_setSelection(t, 0, 4);
        GuiText_remove(t);
        assert_eq!(GuiText_getString(t), "X\nY dos\ntres");
        GuiText_setSelection(t, 2, 100);
        GuiText_setFontSize(t, 18.0);
        let (s, a, b) = GuiText_getStringAndSelectionPosition(t);
        assert_eq!((s.as_str(), a, b), ("X\nY dos\ntres", 2, 12));
        assert!(!r.saca().is_empty());
        // El foco: el primer campo lo atrae; el tabulador pasa al siguiente.
        assert_eq!(v.d_xmShell.textFocus, t.d_widget);
        unsafe { SetFocus(t.d_widget.window); }
        assert_eq!(theGui().textFocus, t.d_widget);
        pulsa(t.d_widget.window, VK_TAB, &[]);
        println!("foco {:?} t {:?} u {:?}", theGui().textFocus, t.d_widget, u.d_widget);
    })
}
#[test]
fn cuadros() {
    en_escritorio("cuadros", || {
        let r = Registro::default();
        let v = ventana(&r);
        GuiThing_show(v);
        vacia();
        let nuevo = || {
            let d = GuiDialog_create(v, 150, 70, 300, 100, "Pregunta", None, GuiDialog_Modality::BLOCKING);
            let b = ["Cancel", "Sí", "No"].map(|t| GuiButton_createShown(d, 10, 90, 20, 40, t, None, if t == "Sí" { GuiButton_DEFAULT } else { 0 }));
            GuiThing_show(d);
            (d, b)
        };
        let publica = |h, m, a: usize, b: isize| unsafe { PostMessageW(h, m, a, b); };
        // Un botón, la vuelta de carro y la cruz.
        let (d, b) = nuevo();
        publica(b[2].d_widget.window, BM_CLICK, 0, 0);
        assert_eq!(GuiDialog_run(d), 3);
        unsafe { assert_eq!(IsWindowEnabled(v.d_xmShell.window), 1) }
        publica(b[0].d_widget.window, WM_KEYDOWN, VK_RETURN as usize, 1);
        assert_eq!(GuiDialog_run(d), 2);
        publica(d.d_xmShell.window, WM_CLOSE, 0, 0);
        assert_eq!(GuiDialog_run(d), 0);
        GuiThing_hide(d);
        // El permiso.
        let (p, o) = textos_de_permiso(Peticionario::Script("C:\\a.praat"), "delete “b.txt”");
        let m = [Some(p[0].as_str()), Some(&p[1]), Some(&p[2]), Some(&p[3]), None];
        let q = GuiTrust_createDialog(nulo(), m, [Some(o[0]), Some(o[1]), Some(o[2]), None, None]);
        // 14, cuatro párrafos (dos con comillas), hueco, tres botones y 60.
        assert_eq!(q.d_widget.height, 14 + 2 * (25 + 12) + 2 * (40 + 12) + 20 + 3 * (60 + 12) + 60);
        assert_eq!((q.d_widget.width, q.latestCreatedButtonId, q.defaultButtonId), (700, 3, 1));
        let ultimo = { let mut c = q.d_widget.firstChild; while c.nextSibling.si() { c = c.nextSibling } c };
        assert_eq!(modelo(ultimo), [20, 14 + 74 + 104 + 20 + 144, 660, 60]);
        // Progreso: Escape interrumpe.
        assert!(gui_progress(0.0, "Trabajando\ncon calma").is_ok());
        assert!(gui_progress(0.5, "no toca").is_ok());
        publica(v.d_widget.window, WM_KEYDOWN, VK_ESCAPE as usize, 1);
        assert_eq!(gui_progress(1.0, "x").unwrap_err().0.trim(), "Interrupted!");
        assert!(gui_progress(1.0, "x").is_ok());
        let g = gui_monitor(0.0, "Mira").unwrap();
        assert!(g.si() && g.recording);
        Graphics_line(g, 0.0, 0.0, 1.0, 1.0);
        assert!(gui_monitor(0.5, "Mira").unwrap().nulo());
        assert!(gui_monitor(1.0, "Mira").unwrap().nulo());
        Graphics_stopRecording(g);
    })
}
#[test]
fn dibujo_en_ventana() {
    en_escritorio("dibujo", || {
        let r = Registro::default();
        let v = ventana(&r);
        let [r1, r2, r3, r4] = [(); 4].map(|_| r.clone());
        let g = std::rc::Rc::new(std::cell::Cell::new(nulo::<structGraphicsScreen>()));
        let g1 = g.clone();
        let area = GuiDrawingArea_createShown(v, 0, 0, 0, 0, Avisos {
            expose: cb(move |_| { let g = g1.get(); if g.si() { Graphics_clearWs(g); Graphics_play(g, g) } Ok(()) }),
            mouse: cb(move |e: GuiDrawingArea_MouseEvent| { r1.di(format!("{:?} {} {} {}", e.phase, e.x, e.y, e.shiftKeyPressed)); Ok(()) }),
            key: cb(move |e: GuiDrawingArea_KeyEvent| { r2.di(format!("tecla {}", e.key)); Ok(()) }),
            resize: cb(move |e: GuiDrawingArea_ResizeEvent| { r3.di(format!("tamaño {} {}", e.width, e.height)); Ok(()) }),
            zoom: cb(move |e: GuiDrawingArea_ZoomEvent| { r4.di(format!("zoom {}", e.delta)); Ok(()) }),
        }, 0);
        let gr = Graphics_create_xmdrawingarea(area);
        g.set(gr);
        Graphics_startRecording(gr);
        Graphics_setWindow(gr, 0.0, 800.0, 0.0, 600.0);
        Graphics_setColour(gr, colour(1.0, 0.0, 0.0));
        Graphics_fillRectangle(gr, 100.0, 200.0, 100.0, 200.0);
        Graphics_stopRecording(gr);
        GuiThing_show(v);
        vacia();
        r.saca();
        let h = area.d_widget.window;
        assert_eq!(modelo(area.d_widget), [0, 0, 800, 600]);
        println!("píxeles {:06x} {:06x}", pixel(h, 150, 450), pixel(h, 50, 50));
        assert_eq!((pixel(h, 150, 450), pixel(h, 50, 50)), (0x0000FF, 0xFFFFFF));
        let xy = |x: i32, y: i32| (x | y << 16) as isize;
        teclas(&[VK_SHIFT]);
        envia(h, WM_LBUTTONDOWN, 1, xy(10, 20));
        teclas(&[]);
        envia(h, WM_MOUSEMOVE, 1, xy(12, 22));
        envia(h, WM_MOUSEMOVE, 0, xy(13, 23)); // sin botón no cuenta
        envia(h, WM_LBUTTONUP, 0, xy(14, 24));
        assert_eq!(r.saca(), ["CLICK 10 20 true", "DRAG 12 22 false", "DROP 14 24 false"]);
        unsafe { MoveWindow(v.d_xmShell.window, 0, 0, 700 + 16, 500 + 16 + GetSystemMetrics(SM_CYCAPTION), 1); }
        println!("{:?}", r.saca());
        assert_eq!(modelo(area.d_widget), [0, 0, 700, 500]);
        for k in [b'a' as u16, VK_LEFT, VK_ESCAPE, VK_RETURN] { envia(h, if k == b'a' as u16 { WM_CHAR } else { WM_KEYDOWN }, k as usize, 1); }
        println!("teclas {:?}", r.saca());
    })
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! La ventana de objetos y la de dibujo, contra praat.cpp, praat_objectMenus.cpp, praat_actions.cpp, praat_menuCommands.cpp,
//! praat_picture.cpp y Picture.cpp, y con las órdenes de praat-ordenes por debajo. No se comparan con Praat.exe.
//! No se prueba lo que toca el portapapeles o la impresora.
#![allow(non_snake_case)]
#[path = "comun.rs"] mod comun;
use comun::*;
use praat_ventanas::*;
use std::cell::RefCell;
use std::rc::Rc;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

type Texto = Rc<RefCell<String>>;
fn arranca() -> (Rc<Conector>, Texto) {
    let info = Texto::default();
    let i = info.clone();
    let c = Conector::new(move |s| if let Some(s) = s { i.borrow_mut().push_str(s) });
    c.instala();
    praat_init(false);
    praat_uvafon_init();
    praat_run(|| ());
    vacia();
    (c, info)
}
fn orden_de_menu(ventana: &str, menu: &str, titulo: &str) -> Praat_Command {
    praat_menuCommands().into_iter().find(|c| c.window.as_deref() == Some(ventana) && c.menu.as_deref() == Some(menu) && c.titulo() == titulo).unwrap_or_else(|| panic!("{menu}: {titulo}"))
}
fn item(c: Praat_Command) -> GuiMenuItem { if let Boton::Item(i) = c.button { i } else { panic!("{} no tiene línea de menú", c.titulo()) } }
fn elige_en(ventana: &str, menu: &str, titulo: &str) { elige(item(orden_de_menu(ventana, menu, titulo)).d_widget); vacia() }
fn ok(funcion: &str) { let f = praat_formularioDe(funcion); assert!(visible(f.d_dialogForm.d_xmShell), "{funcion} no se ha abierto"); orden(f.okButton.d_widget, BN_CLICKED as u32); vacia() }
fn accion(titulo: &str) -> Option<Praat_Command> { praat_actions().into_iter().find(|a| a.executable && a.titulo() == titulo) }
/// Pulsa un botón del menú dinámico, o elige su línea si está en un submenú.
fn hazla(titulo: &str) {
    match accion(titulo).unwrap_or_else(|| panic!("{titulo} no vale ahora")).button { Boton::Boton(b) => orden(b.d_widget, BN_CLICKED as u32), Boton::Item(i) => elige(i.d_widget), _ => panic!("{titulo} sin botón") }
    vacia()
}
fn lista() -> Vec<String> {
    let l = praat_listaDeObjetos().d_widget.window;
    (0..envia(l, LB_GETCOUNT, 0, 0) as usize).map(|i| { let mut b = [0u16; 500]; envia(l, LB_GETTEXT, i, b.as_mut_ptr() as isize); de_w(&b) }).collect()
}
fn fijo(titulo: &str) -> GuiButton { if let Boton::Boton(b) = praat_menuCommands().into_iter().find(|c| c.titulo() == titulo && matches!(c.button, Boton::Boton(_))).unwrap().button { b } else { unreachable!() } }
fn sensible(b: GuiButton) -> bool { unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(b.d_widget.window) != 0 } }

#[test]
fn menus_y_geometria() {
    en_escritorio("praat", || {
        arranca();
        let (v, p) = (topShell(), praat_thePictureWindow());
        assert_eq!((titulo(v.d_xmShell.window), titulo(p.d_xmShell.window)), ("Praat Objects".into(), "Praat Picture".into()));
        // Windows recorta la ventana que no cabe en la pantalla.
        let cabe = |v: GuiWindow, ancho, alto: i32| { let y = GuiShell_getShellHeight(v); assert_eq!(GuiShell_getShellWidth(v), ancho); assert!(y == alto || y < alto && alto as f64 > Gui_getWindowPositioningBounds()[3] - 60.0, "{y}") };
        cabe(v, 520, 700);
        cabe(p, 622, 924);
        let barra = |v: GuiWindow| menu(unsafe { GetMenu(v.d_xmShell.window) }).into_iter().map(|x| x.0).collect::<Vec<_>>();
        assert_eq!(barra(v), ["Praat", "New", "Open", "Save", "Help"]);
        assert_eq!(barra(p), ["File", "Edit", "Margins", "World", "Select", "Pen", "Font", "Help"]);
        // La lista ocupa 270 píxeles, hasta 100 del borde de abajo; los botones fijos, en su fila.
        let l = praat_listaDeObjetos().d_widget;
        // Windows encoge la lista hasta un número entero de líneas.
        let (m, s) = (modelo(l), sitio(l));
        assert!(m[..3] == [0, 26, 270] && m[..3] == s[..3] && (0..30).contains(&(m[3] - s[3])), "{m:?} {s:?}");
        // Cada orden con ventana y menú de verdad tiene su línea, y los objetos que no hay apagan los botones.
        let c = praat_menuCommands();
        let sin = c.iter().filter(|c| matches!(c.window.as_deref(), Some("Objects" | "Picture")) && !c.hidden && c.menu.is_some() && matches!(c.button, Boton::Nada)).count();
        println!("órdenes de menú {}, acciones {}, visibles sin línea {sin}", c.len(), praat_getNumberOfActions());
        assert_eq!(sin, 0);
        for b in ["Remove", "Rename...", "Copy...", "Info", "Inspect"] { assert!(!sensible(fijo(b)), "{b}") }
        // Las marcas de los menús de dibujo.
        let marcada = |m: &str, t: &str| item(orden_de_menu("Picture", m, t));
        for (m, t, si) in [("Font", "Times", true), ("Font", "Courier", false), ("Font", "10", true), ("Pen", "Solid line", true), ("Pen", "Black", true), ("Select", "Mouse selects outer viewport", true)] {
            let i = marcada(m, t).d_widget;
            let e = unsafe { GetMenuState(i.parent.nat.handle as _, i.nat.id as u32, MF_BYCOMMAND) };
            assert_eq!(e & MF_CHECKED != 0, si, "{t}");
        }
        assert!(mensajes().is_empty());
    })
}
#[test]
fn de_punta_a_punta() {
    en_escritorio("vida", || {
        let (c, info) = arranca();
        UiHistory_clear();
        elige_en("Objects", "New", "Create Sound from formula...");
        ok("CREATE_ONE__Sound_createFromFormula");
        assert_eq!(mensajes(), []);
        assert_eq!(lista(), ["1. Sound sineWithNoise"]);
        assert_eq!(GuiList_getSelectedPositions(praat_listaDeObjetos()), [1]);
        assert!(UiHistory_get().starts_with("\nCreate Sound from formula: \"sineWithNoise\", 1, 0, 1, 44100, "), "{}", UiHistory_get());
        for b in ["Remove", "Rename...", "Copy...", "Info", "Inspect"] { assert!(sensible(fijo(b)), "{b}") }
        // Los botones de Sound, uno debajo de otro a la derecha de la lista.
        let b: Vec<_> = praat_actions().into_iter().filter(|a| a.executable || a.depth == 0 && a.callback.is_none()).filter_map(|a| match a.button {
            Boton::Boton(b) => Some((a.titulo().to_string(), sitio(if a.callback.is_some() { b.d_widget } else { b.d_widget.parent }))), Boton::Item(i) if a.depth == 0 => Some((a.titulo().to_string(), sitio(i.d_widget))), _ => None }).filter(|x| !x.0.starts_with("Save as") && !x.0.starts_with("Append")).collect(); // esos van al menú Save
        let dice: Vec<_> = b.iter().map(|x| x.0.as_str()).collect();
        assert_eq!(dice, ["Sound help", "View & Edit", "Play", "Draw -", "Query -", "Modify -", "Annotate -", "Analyse periodicity -", "Analyse spectrum -", "To Intensity...", "Manipulate -", "Convert -", "Filter -", "Combine -"]);
        assert!(b.iter().enumerate().all(|(i, x)| x.1 == [280, 10 + 25 * i as i32, 235, if x.0.ends_with(" -") { 24 } else { 20 }]), "{b:?}"); // la barra de un submenú crece 2 píxeles por lado
        // Cambiar el nombre: el campo sale con el que tiene.
        orden(fijo("Rename...").d_widget, BN_CLICKED as u32);
        vacia();
        let f = praat_formularioDe("MODIFY_Rename");
        assert_eq!(GuiText_getString(f.fields[0].text), "sineWithNoise");
        GuiText_setString(f.fields[0].text, "a b");
        ok("MODIFY_Rename");
        assert_eq!(lista(), ["1. Sound a_b"]);
        // Una consulta escribe en la ventana Info.
        hazla("Get total duration");
        assert_eq!((info.take(), mensajes()), ("1 seconds\n".into(), vec![]));
        elige_en("Objects", "New", "Create Sound as pure tone...");
        ok("CREATE_ONE__Sound_createAsPureTone");
        assert_eq!(lista(), ["1. Sound a_b", "2. Sound tone"]);
        // Elegir los dos en la lista: vale «Combine» y no vale «Rename...».
        let l = praat_listaDeObjetos().d_widget;
        UiHistory_clear();
        envia(l.window, LB_SETSEL, 1, 0);
        orden(l, LBN_SELCHANGE as u32);
        assert_eq!(UiHistory_get(), "\nselectObject: \"Sound a_b\"\nplusObject: \"Sound tone\"");
        assert!(sensible(fijo("Remove")) && !sensible(fijo("Rename...")) && accion("Combine to stereo").is_some());
        assert_eq!(c.objetos().iter().filter(|o| o.seleccionado).count(), 2);
        hazla("Combine to stereo");
        assert_eq!(lista()[2..], ["3. Sound combined_2"]);
        // Dibujar lo pone en la otra ventana.
        assert!(praat_thePicture().graphics.record.is_empty());
        hazla("Draw...");
        ok("GRAPHICS_EACH__Sound_draw");
        assert_eq!(mensajes(), []);
        assert!(praat_thePicture().graphics.record.len() > 1000);
        // Guardar en PNG a 300 puntos la selección: 6 × 4 pulgadas, y no en blanco.
        let _ = std::fs::create_dir_all("D:/Nada-pruebas/lead-ventanas");
        let png = &std::path::PathBuf::from(format!("D:/Nada-pruebas/lead-ventanas/dibujo-{}.png", std::process::id()));
        Picture_writeToPngFile(praat_thePicture(), png, 300);
        let b = std::fs::read(png).unwrap();
        std::fs::remove_file(png).unwrap();
        let _ = std::fs::remove_dir("D:/Nada-pruebas/lead-ventanas");
        let lado = |i: usize| u32::from_be_bytes(b[i..i + 4].try_into().unwrap());
        assert!(b.starts_with(b"\x89PNG") && (lado(16), lado(20)) == (1800, 1200) && b.len() > 10000, "{} {} {}", lado(16), lado(20), b.len());
        elige_en("Picture", "Edit", "Erase all");
        assert!(praat_thePicture().graphics.record.is_empty());
        // El nombre que se propone al guardar.
        assert_eq!([Some("wav"), None, Some("a.b")].map(nombrePorOmision), ["combined_2.wav", "combined_2.Sound", "a.b"]);
        orden(fijo("Remove").d_widget, BN_CLICKED as u32);
        vacia();
        assert_eq!(lista(), ["1. Sound a_b", "2. Sound tone"]);
        assert_eq!(praat_numberOfSelected(None), 0);
        assert_eq!(mensajes(), []);
        // Con objetos, salir pregunta.
        let r = Registro::default();
        let s = r.clone();
        pon_salida(Some(Rc::new(move |n| s.di(n.to_string()))));
        elige_en("Objects", "Praat", "Quit");
        let f = QUIT.get();
        assert!(visible(f.d_dialogForm.d_xmShell) && r.saca().is_empty());
        assert_eq!([0, 1].map(|i| titulo(f.fields[i].label.d_widget.window)), ["You have objects in your list!", "Do you still want to quit Praat?"]);
        orden(f.okButton.d_widget, BN_CLICKED as u32);
        vacia();
        assert_eq!(r.saca(), ["0"]);
        assert!(praat_thePicture().nulo());
    })
}
#[test]
fn botones_de_guiones() {
    en_escritorio("botones", || {
        let (c, _) = arranca();
        let g = |t: &str| c.con_praat(|p| p.praat_executeScriptFromText(t)).unwrap();
        g("Add menu command: \"Objects\", \"New\", \"Mi orden...\", \"\", 0, \"C:/no/hay.praat\"\nAdd action command: \"Sound\", 1, \"\", 0, \"\", 0, \"Mi acción\", \"\", 0, \"C:/no/hay.praat\"\nHide menu command: \"Objects\", \"New\", \"Create Sound as pure tone...\"\n");
        vacia();
        let b = praat_botones();
        assert!(b.starts_with("# Buttons (1).\n"));
        println!("{b}");
        assert!(b.contains("Mi orden...") && b.contains("Mi acción") && b.contains("Create Sound as pure tone..."));
        assert!(matches!(orden_de_menu("Objects", "New", "Mi orden...").button, Boton::Item(_)));
        elige_en("Objects", "New", "Create Sound from formula...");
        ok("CREATE_ONE__Sound_createFromFormula");
        assert!(accion("Mi acción").is_some());
        g("Hide action command: \"Sound\", \"\", \"\", \"Play\"\n");
        assert!(accion("Play").is_none() || matches!(accion("Play").unwrap().button, Boton::Nada));
        g("Show action command: \"Sound\", \"\", \"\", \"Play\"\nShow menu command: \"Objects\", \"New\", \"Create Sound as pure tone...\"\n");
        assert!(matches!(accion("Play").unwrap().button, Boton::Boton(_)) && !praat_botones().contains("pure tone"));
        assert_eq!(mensajes(), []);
        elige_en("Objects", "New", "Mi orden...");
        let m = mensajes();
        assert!(m.len() == 1 && m[0].1.contains("hay.praat"), "{m:?}");
    })
}
#[test]
fn raton_en_el_dibujo() {
    en_escritorio("raton", || {
        let (c, _) = arranca();
        let me = praat_thePicture();
        assert_eq!(me.sel, [0.0, 6.0, 56.0, 60.0]);
        // Con 100 puntos por pulgada, cada cuadro son 50 píxeles.
        let r = Gui_getResolution() as f64;
        let raton = |m: u32, x: f64, y: f64, t: usize| { envia(me.drawingArea.d_widget.window, m, t, ((x * r) as isize) | ((y * r) as isize) << 16); };
        UiHistory_clear();
        raton(WM_LBUTTONDOWN, 1.2, 1.2, 1);
        raton(WM_MOUSEMOVE, 3.3, 2.2, 1);
        raton(WM_LBUTTONUP, 3.3, 2.2, 0);
        assert_eq!(me.sel, [1.0, 3.5, 57.5, 59.0]);
        assert_eq!(UiHistory_get(), "\nSelect outer viewport: 1, 3.5, 1, 2.5");
        // El programa lo sabe, y el formulario sale con esos números.
        assert_eq!(praat_picture_estado().NDC, me.sel);
        elige_en("Picture", "Select", "Select outer viewport...");
        let f = praat_formularioDe("GRAPHICS_SelectOuterViewport");
        assert_eq!(f.fields.iter().filter(|f| f.text.si()).map(|f| GuiText_getString(f.text)).collect::<Vec<_>>(), ["1.0", "3.5", "1.0", "2.5"]);
        for (f, t) in f.fields.iter().filter(|f| f.text.si()).zip(["0", "4", "0", "3"]) { GuiText_setString(f.text, t) }
        ok("GRAPHICS_SelectOuterViewport");
        assert_eq!((me.sel, mensajes()), ([0.0, 4.0, 57.0, 60.0], vec![]));
        // Por dentro, el ratón deja fuera los márgenes: 4.2 y 2.8 veces la letra de 10 puntos.
        elige_en("Picture", "Select", "Mouse selects inner viewport");
        UiHistory_clear();
        raton(WM_LBUTTONDOWN, 1.2, 1.2, 1);
        raton(WM_LBUTTONUP, 3.3, 3.3, 0);
        let (x, y) = (10.0 * 4.2 / 72.0, 10.0 * 2.8 / 72.0);
        let v = [1.0 - x, 3.5 + x, 60.0 - 3.5 - y, 59.0 + y];
        assert!(me.sel.iter().zip(v).all(|(a, b)| (a - b).abs() < 1e-9), "{:?}", me.sel);
        assert_eq!(UiHistory_get(), "\nSelect inner viewport: 1, 3.5, 1, 3.5");
        // La letra elegida en el menú cambia su marca y el marco.
        elige_en("Picture", "Font", "Courier");
        elige_en("Picture", "Font", "24");
        assert_eq!((praat_picture_estado().font.as_str(), Graphics_inqFontSize(me.graphics), mensajes()), ("Courier", 24.0, vec![]));
        assert_eq!(c.objetos(), []);
        let (_, d) = marco(me);
        assert!((d[2] - me.sel[2] - 2.8 * 24.0 / 72.0).abs() < 1e-9);
    })
}
/// praat-ordenes busca cada orden por su título: tiene que dar con la misma función que la línea del menú.
#[test]
fn titulos_y_funciones() {
    let r = praat_ordenes::registro::registro();
    let (mut n, mut mal) = (0, vec![]);
    for l in include_str!("../src/menus.txt").lines() {
        let c: Vec<_> = l.split('\t').collect();
        if c[0] != "M" || c[3] == "\\N" || c[6] == "\\N" { continue; }
        for t in c[3].split(" || ") {
            n += 1;
            let f = r.menus.iter().find(|o| o.titulo.as_deref() == Some(t) && o.funcion.is_some()).and_then(|o| o.funcion.as_deref());
            if f != Some(c[6]) { mal.push(format!("{} > {} > {t}: {} y no {f:?}", c[1], c[2], c[6])) }
        }
    }
    println!("títulos de menú {n}, con otra función en praat-ordenes {}", mal.len());
    for m in &mal { println!("{m}") }
}
struct Editor(Registro, &'static str);
impl EditorDeObjeto for Editor {
    fn dataChanged(&self, sender: Option<&Rc<dyn EditorDeObjeto>>) { self.0.di(format!("{} avisado{}", self.1, if sender.is_some() { " por un editor" } else { "" })) }
    fn destruye(&self) { self.0.di(format!("{} destruido", self.1)) }
}
#[test]
fn editores_de_los_objetos() {
    en_escritorio("editores", || {
        let (c, _) = arranca();
        for _ in 0..2 { elige_en("Objects", "New", "Create Sound as pure tone..."); ok("CREATE_ONE__Sound_createAsPureTone") }
        let r = Registro::default();
        let e = |n| Rc::new(Editor(r.clone(), n)) as Rc<dyn EditorDeObjeto>;
        let (a, b, d) = (e("a"), e("b"), e("d"));
        praat_installEditor(&a, &[1]).unwrap();
        praat_installEditor(&b, &[1, 2]).unwrap();
        praat_installEditor(&d, &[2]).unwrap();
        praat_dataChanged(1);
        assert_eq!(r.saca(), ["a avisado", "b avisado"]);
        praat_Editor_dataChanged(&a);
        assert_eq!(r.saca(), ["a avisado por un editor", "b avisado por un editor"]);
        for _ in 0..3 { praat_installEditor(&e("más"), &[1]).unwrap() }
        assert!(praat_installEditor(&e("x"), &[1, 2]).unwrap_err().0.contains("(praat_installEditor2:) Cannot have more than 5 editors with one object."));
        praat_Editor_destruction(&a);
        r.saca();
        // Borrar el primero cierra sus editores, y el compartido desaparece también del otro.
        c.con_praat(|p| p.praat_executeScriptFromText("selectObject: 1\nRemove\n")).unwrap();
        praat_updateSelection();
        assert_eq!(r.saca(), ["b destruido", "más destruido", "más destruido", "más destruido"]);
        praat_dataChanged(2);
        assert_eq!(r.saca(), ["d avisado"]);
    })
}

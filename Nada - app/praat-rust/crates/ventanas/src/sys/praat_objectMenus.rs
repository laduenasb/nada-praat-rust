// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/praat_objectMenus.cpp. Copyright (C) 1992-2026 Paul Boersma.
//! Solo la parte de ventana: las órdenes las ejecuta el programa. Los menús se llenan repasando ../menus.txt, que lleva las llamadas
//! a praat_addMenuCommand, praat_addAction, praat_addFixedButtonCommand y praat_removeAction en el orden en que las hace Praat.
use crate::*;
use praat_ordenes::ui::Valor;
use std::cell::Cell;

/// artsynth/praat_Artsynth.cpp, WINDOW_Art_viewAndEdit. Los músculos van de 1 a MAX.
pub(crate) fn articulacion_seleccionada() -> R<(i64, praat_interprete::Obj)> {
    let p = programa();
    let mut elegidas = p.objetos().into_iter().filter(|o| o.seleccionado && o.clase == "Art");
    let Some(o) = elegidas.next() else { return throw("No Art selected."); };
    if elegidas.next().is_some() { return throw("Select one Art."); }
    let Some(obj) = p.objeto(o.id) else { return throw("Selection changed!"); };
    Ok((o.id, obj))
}

fn cambia_articulacion(v: &[(String, Valor)]) -> R<()> {
    if batch() { return throw("Cannot edit an Art from batch."); }
    let (id, obj) = articulacion_seleccionada()?;
    let mut valores = Vec::new();
    for i in 1..=praat_objetos::enums::kArt_muscle::MAX.0 {
        let nombre = format!("muscles[{i}]");
        let Some((_, Valor::Real(valor))) = v.iter().find(|x| x.0 == nombre)
            else { return throw(format!("Missing field {nombre}.")); };
        valores.push(*valor);
    }
    {
        let mut datos = obj.borrow_mut();
        let Some(art) = datos.as_any_mut().downcast_mut::<praat_objetos::clases::Art>()
            else { return throw("Selection changed!"); };
        art.art[1..=valores.len()].copy_from_slice(&valores);
    }
    praat_dataChanged(id);
    Ok(())
}

#[derive(Clone, Copy, Default)]
struct Menus { praat: GuiMenu, new: GuiMenu, read: GuiMenu, goodies: GuiMenu, preferences: GuiMenu, technical: GuiMenu, help: GuiMenu }
thread_local!(static MENUS: Cell<Menus> = Cell::default());

pub fn praat_objects_resolveMenu(menu: &str) -> GuiMenu {
    let m = MENUS.get();
    match menu {
        "Praat" | "Control" => m.praat, "New" | "Create" => m.new, "Open" | "Read" => m.read, "Help" | "ApplicationHelp" => m.help,
        "Goodies" => m.goodies, "Settings" | "Preferences" => m.preferences, "Technical" => m.technical,
        _ => m.new,
    }
}
/// Una parte de menus.txt. Los submenús Goodies, Settings y Technical valen como menú desde que existen.
pub(crate) fn repasa(parte: &str) {
    let mut dentro = false;
    let texto = |s: &'static str| if s == "\\N" { None } else { Some(s) };
    for c in filas(include_str!("../menus.txt")) {
        if let Some(p) = c[0].strip_prefix("# ") { dentro = p == parte; continue; }
        if !dentro { continue; }
        match c[0] {
            "M" => {
                let item = praat_addMenuCommand_(c[1], c[2], texto(c[3]), texto(c[4]), c[5].parse().expect("banderas"), texto(c[6]));
                if item.si() && c[1] == "Objects" && c[2] == "Praat" {
                    let mut m = MENUS.get();
                    match c[3] { "Goodies" => m.goodies = item.d_menu, "Settings" => m.preferences = item.d_menu, "Technical" => m.technical = item.d_menu, _ => () }
                    MENUS.set(m)
                }
            }
            "A" => {
                let k: Vec<_> = c[5..].chunks(2).map(|x| (x[0], x[1].parse().expect("número"))).collect();
                praat_addAction_(&k, texto(c[1]), texto(c[2]), c[3].parse().expect("banderas"), texto(c[4]))
            }
            "B" => praat_addFixedButtonCommand_(topShell(), c[1], c[2], c[3].parse().unwrap(), c[4].parse().unwrap()),
            "R" => { let n: Vec<_> = c[1..4].iter().map(|x| texto(x).unwrap_or("")).collect(); if let Err(e) = praat_removeAction(&n, c[4]) { Melder_flushError(&e, "") } }
            x => panic!("menus.txt: {x}"),
        }
    }
}
pub fn praat_addMenus(window: GuiWindow) {
    if !batch() {
        let crea = |t| GuiMenu_createInWindow(window, t, 0);
        let (praat, new, read) = (crea("Praat"), crea("New"), crea("Open"));
        praat_actions_createWriteMenu(window);
        MENUS.set(Menus { praat, new, read, help: crea("Help"), ..Default::default() })
    }
    repasa("praat_addMenus")
}
pub fn praat_addFixedButtons(_window: GuiWindow) { repasa("praat_addFixedButtons") }
/// La biblioteca INCLUDE_LIBRARY (praat_uvafon_init): los menús y botones de cada tipo de objeto.
pub fn praat_uvafon_init() { repasa("praat_uvafon_init") }
pub fn praat_addMenus2() { repasa("praat_addMenus2") }
/// (De)sensitivize the fixed buttons as appropriate for the current selection.
pub fn praat_show() {
    let n = praat_numberOfSelected(None);
    for (t, si) in [("Remove", n != 0), ("Rename...", n == 1), ("Copy...", n == 1), ("Info", n == 1), ("Inspect", n != 0)] { praat_sensitivizeFixedButtonCommand(t, si) }
    praat_actions_show()
}
// sys/praat_statistics.cpp, versión de Windows.
pub fn praat_reportGraphicalProperties() -> String {
    let [x, y, width, height] = Gui_getWindowPositioningBounds();
    format!("Graphical properties of this edition of Praat on this computer:\n\nWindow positioning area: x = {x}, y = {y}, width = {width}, height = {height}\n")
}
/// Las órdenes de este archivo que cambian las propias ventanas. `None` si la orden no es de aquí.
pub fn praat_orden_propia(funcion: &str, v: &[(String, Valor)]) -> Option<R<()>> {
    let s = |n: &str| match v.iter().find(|x| x.0 == n) { Some((_, Valor::Texto(s))) => s.as_str(), _ => "" };
    let i = |n: &str| match v.iter().find(|x| x.0 == n) { Some((_, Valor::Entero(i))) => *i, _ => 0 };
    let clases = [s("class1"), s("class2"), s("class3")];
    Some(match funcion {
        "WINDOW_Art_viewAndEdit" => cambia_articulacion(v),
        "INFO_NONE__reportGraphicalProperties" => { pon_info_entera(praat_reportGraphicalProperties(), true); Ok(()) }
        "GRAPHICS_PostScript_settings" => cambia_postscript(v),
        "SETTINGS__CjkFontStyleSettings" => match v.iter().find(|x| x.0 == "cjkFontStyle") {
            Some((_, Valor::Opcion(n @ 0..=1, _))) => { pon_cjkFontStyle(*n as i32); Ok(()) }
            _ => throw("Invalid CJK font style."),
        },
        "PRAAT__addMenuCommand" => praat_addMenuCommandScript(s("window"), s("menu"), s("command"), s("afterCommand"), i("depth"), s("script")),
        "PRAAT__hideMenuCommand" => { praat_hideMenuCommand(s("window"), s("menu"), s("command")); Ok(()) }
        "PRAAT__showMenuCommand" => { praat_showMenuCommand(s("window"), s("menu"), s("command")); Ok(()) }
        "PRAAT__addAction" => praat_addActionScript(clases, [i("number1"), i("number2"), i("number3")], s("command"), s("afterCommand"), i("depth"), s("script")),
        "PRAAT__hideAction" => praat_hideAction_classNames(clases, s("command")),
        "PRAAT__showAction" => praat_showAction_classNames(clases, s("command")),
        _ => return EDITORES.with(|e| e.borrow().clone()).and_then(|e| e(funcion, v)),
    })
}
type OrdenesDeEditor = std::rc::Rc<dyn Fn(&str, &[(String, Valor)]) -> Option<R<()>>>;
thread_local!(static EDITORES: std::cell::RefCell<Option<OrdenesDeEditor>> = std::cell::RefCell::default());
/// Quien tiene los editores hace las órdenes que los abren («View & Edit»); `None` para las que no conoce.
pub fn praat_pon_ordenes_de_editor(f: impl Fn(&str, &[(String, Valor)]) -> Option<R<()>> + 'static) { EDITORES.with(|e| *e.borrow_mut() = Some(std::rc::Rc::new(f))) }
/// Las macros EDITOR_ONE, WINDOW y CREATION_WINDOW de praatM.h.
pub fn praat_es_de_editor(funcion: &str) -> bool { ["EDITOR_ONE", "WINDOW_", "CREATION_WINDOW", "SINGLETON_CREATION_WINDOW"].iter().any(|x| funcion.starts_with(x)) }

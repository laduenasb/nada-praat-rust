// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/ButtonEditor.h y sys/ButtonEditor.cpp: todas las órdenes, para enseñarlas, esconderlas o ejecutarlas.
//! Copyright (C) 1996-2022 Paul Boersma
use crate::*;
use praat_manual::HyperPage::Estilo;
use praat_melder::Context;

const BUTTON_WIDTH: i32 = 72;
editor! { structButtonEditor as ButtonEditor : structHyperPage => structHyperPage, structEditor, structDataGui ; {
    show: usize = 0,
    /// Objects, Picture, Editors y las acciones por su inicial.
    botones: [GuiRadioButton; 9] = [nulo(); 9],
} }
fn dibuja(mut me: ButtonEditor, cmd: Praat_Command, i: usize, accion: bool) {
    let isAdded = cmd.uniqueID != 0 || cmd.script.is_some();
    let clickText = match (cmd.hidden, cmd.toggled) {
        (true, true) => if isAdded && cmd.uniqueID != 0 { "REMOVED" } else { "HIDDEN" },
        (true, false) => "hidden",
        (false, true) => "SHOWN",
        (false, false) => if !isAdded { "shown" } else if cmd.uniqueID != 0 { "ADDED" } else { "START-UP" },
    };
    let mut text = if if accion { cmd.clases[3].is_some() } else { cmd.unhidable } { "#unhidable ".to_string() } else { cat!("@@", if accion { "a" } else { "m" }, i, "|", clickText, "@ ") };
    if accion {
        for (k, c) in cmd.clases.iter().enumerate().filter_map(|(k, c)| Some((k, c.as_deref()?))) {
            if k > 0 { text += " & " }
            text += c;
            if cmd.n[k] != 0 { text += &cat!(" (", cmd.n[k], ")") }
        }
        text += ": "
    } else {
        text += &cat!(cmd.window.as_deref().unwrap_or(""), ": ");
        if let Some(m) = &cmd.menu { text += &cat!(m, ": ") }
    }
    text += &match &cmd.title { None => "---------".into(), Some(t) if cmd.executable => cat!("@@", if accion { "e" } else { "p" }, i, "|", t, "@"), Some(t) => t.clone() };
    if let Some(a) = &cmd.after { text += &cat!(", %%%%after \"", a, "\"%%") }
    if let Some(s) = &cmd.script { text += &cat!(", script \"", Melder_peekExpandBackslashes(s), "\"") }
    let (font, size) = (me.pagina.font, me.pagina.fontSize);
    let mut g = me.lienzo();
    let e = Estilo { courier: false, size: 1.0, style: if cmd.callback.is_some() { 0 } else { Graphics_ITALIC }, minFooterDistance: 0.0, x: cmd.depth as f64 * 0.3, secondIndent: 0.4, topSpacing: 0.0, bottomSpacing: 0.0, method: 0 };
    me.pagina.HyperPage_any(&mut g, &text, font, size, e)
}
fn Melder_peekExpandBackslashes(s: &str) -> String { s.replace('\\', "\\bs") }
fn which(mut me: ButtonEditor, show: usize) -> R<()> {
    me.show = show;
    GuiRadioButton_set(me.botones[show - 1]);
    HyperPage_goToPage(me, "Buttons")
}
pub fn ButtonEditor_create() -> R<ButtonEditor> {
    (|| {
        let mut me = ButtonEditor::nuevo(Default::default());
        me.classInfo = &cButtonEditor;
        HyperPage_init(me, "Buttons", None)?;
        which(me, 1)?;
        Ok(me)
    })().context(|| "Buttons window not created.".into())
}
thread_local! { static theReferenceToTheOnlyButtonEditor: std::cell::Cell<ButtonEditor> = const { std::cell::Cell::new(Yo::NULO) }; }
/// PRAAT__editButtons, de sys/praat_objectMenus.cpp
pub fn PRAAT__editButtons() -> R<()> {
    let unico = theReferenceToTheOnlyButtonEditor.get();
    if unico.si() { Editor_raise(unico); return Ok(()); }
    let editor = ButtonEditor_create()?;
    Editor_setDestructionCallback(editor, Some(std::rc::Rc::new(|_| theReferenceToTheOnlyButtonEditor.set(Yo::NULO))));
    theReferenceToTheOnlyButtonEditor.set(editor);
    Ok(())
}

pub struct claseButtonEditor; pub const cButtonEditor: claseButtonEditor = claseButtonEditor;
impl Clase for claseButtonEditor {
    fn nombre(&self) -> &'static str { "ButtonEditor" }
    fn madre(&self) -> &'static dyn Clase { &cHyperPage }
    fn v_scriptable(&self, _: DataGui) -> bool { false }
    fn v_draw(&self, dg: DataGui) {
        let me: ButtonEditor = dg.como();
        let inicial = |a: char, b: char| praat_actions().into_iter().enumerate().filter(|(_, c)| c.clases[0].as_deref().is_some_and(|k| (a..=b).contains(&k.chars().next().unwrap_or(' ')))).for_each(|(i, c)| dibuja(me, c, i + 1, true));
        let ventana = |que: fn(&str) -> bool| praat_menuCommands().into_iter().enumerate().filter(|(_, c)| que(c.window.as_deref().unwrap_or(""))).for_each(|(i, c)| dibuja(me, c, i + 1, false));
        match me.show {
            1 => ventana(|w| w == "Objects"),
            2 => ventana(|w| w == "Picture"),
            3 => ventana(|w| w != "Objects" && w != "Picture"),
            4 => inicial('A', 'D'), 5 => inicial('E', 'H'), 6 => inicial('I', 'L'), 7 => inicial('M', 'O'), 8 => inicial('P', 'S'), 9 => inicial('T', 'Z'),
            _ => (),
        }
    }
    fn v_goToPage(&self, _: DataGui, title: Option<&str>) -> R<i32> {
        let Some(title) = title.filter(|t| !t.is_empty()) else { return Ok(0) };
        if title == "Buttons" { return Ok(1); }
        let que = title.chars().next().unwrap();
        let resto = &title[que.len_utf8()..];
        let i = resto[..resto.find(|c: char| !c.is_ascii_digit()).unwrap_or(resto.len())].parse().unwrap_or(0);
        let cmd = match que { 'a' | 'e' => praat_getAction(i), 'm' | 'p' => praat_getMenuCommand(i), _ => return Ok(0) };
        if cmd.nulo() { return Ok(0); }
        let titulo = cmd.titulo().to_string();
        match que {
            'a' => {
                let c = [0, 1, 2].map(|k| cmd.clases[k].clone().unwrap_or_default());
                let c = [&*c[0], &*c[1], &*c[2]];
                if cmd.hidden { praat_showAction_classNames(c, &titulo)? } else { praat_hideAction_classNames(c, &titulo)? }
            }
            'm' => {
                let (w, m) = (cmd.window.clone().unwrap_or_default(), cmd.menu.clone().unwrap_or_default());
                if cmd.hidden { praat_showMenuCommand(&w, &m, &titulo) } else { praat_hideMenuCommand(&w, &m, &titulo) }
            }
            _ => {
                let Some(callback) = cmd.callback.clone() else { return Ok(0) };
                if cmd.title.is_some() { UiHistory_write("\n"); UiHistory_write_colonize(&titulo) }
                let r = match &cmd.script { Some(s) => programa().guion(s), None => praat_llama(que == 'e', &callback, &titulo, false) };
                if let Err(e) = r { Melder_flushError(&e, "Command not executed.") }
                praat_updateSelection()
            }
        }
        Ok(0)
    }
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: ButtonEditor = dg.como();
        cHyperPage.v_createChildren(dg);
        let y = Machine_getMenuBarBottom() + 4;
        const LETTER_BUTTON_WIDTH: i32 = BUTTON_WIDTH * 2 / 3;
        let mut x = 3;
        GuiRadioGroup_begin();
        for (i, (t, ancho)) in [("Objects", BUTTON_WIDTH), ("Picture", BUTTON_WIDTH), ("Editors", BUTTON_WIDTH), ("Actions: A–D", BUTTON_WIDTH + 30), ("E–H", LETTER_BUTTON_WIDTH), ("I–L", LETTER_BUTTON_WIDTH - 5), ("M–O", LETTER_BUTTON_WIDTH), ("P–S", LETTER_BUTTON_WIDTH), ("T–Z", LETTER_BUTTON_WIDTH)].into_iter().enumerate() {
            me.botones[i] = GuiRadioButton_createShown(me.windowForm, x, x + ancho, y, y + Gui_RADIOBUTTON_HEIGHT, t, cb(move |_| which(me, i + 1)), if i == 0 { GuiRadioButton_SET } else { 0 });
            x += ancho + 5;
        }
        GuiRadioGroup_end()
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cHyperPage.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "ButtonEditor help", '?' as u32, cb!(|_: ButtonEditor, _, _| { Melder_help("ButtonEditor"); Ok(()) }));
    }
}

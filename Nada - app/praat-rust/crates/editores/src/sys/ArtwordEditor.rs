// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/ArtwordEditor.h y artsynth/ArtwordEditor.cpp: los objetivos de cada músculo de un Artword.
//! Copyright (C) 1992-2005,2007-2020,2022 Paul Boersma y los autores que cita el original.
use crate::*;
use praat_algoritmos::artsynth::Artword::{Artword_removeTarget, Artword_setTarget};
use praat_melder::{ftoa, Context};
use praat_objetos::{clases::Artword, enums::kArt_muscle};

editor! { structArtwordEditor as ArtwordEditor : structEditor => structEditor, structDataGui ; {
    graphics: GraphicsScreen = nulo(), muscle: i64 = 1, list: GuiList = nulo(), drawingArea: GuiDrawingArea = nulo(), time: GuiText = nulo(), value: GuiText = nulo(),
    button: Vec<GuiRadioButton> = vec![],
} }
impl structArtwordEditor { pub fn artword(&self) -> Yo<Artword> { self.data().hijo() } }
fn renglon(tiempo: f64, valor: f64) -> String { format!("{}  {}", ftoa::single(tiempo), ftoa::single(valor)) }
fn updateList(me: ArtwordEditor) {
    GuiList_deleteAllItems(me.list);
    let artword = me.artword();
    let a = &artword.data[me.muscle as usize];
    for i in 0..a.numberOfTargets as usize { GuiList_insertItem(me.list, &renglon(a.times[i], a.targets[i]), i as i64 + 1) }
    if me.graphics.si() { Graphics_updateWs(me.graphics) }
}
fn gui_button_cb_removeTarget(me: ArtwordEditor) -> R<()> {
    for position in GuiList_getSelectedPositions(me.list).into_iter().rev() { Artword_removeTarget(&mut me.artword(), me.muscle, position as i16)? }
    updateList(me);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn gui_button_cb_addTarget(me: ArtwordEditor) -> R<()> {
    let mut tim = ftoa::atof(&GuiText_getString(me.time));
    if isundef(tim) { tim = 0.0 }
    let value = ftoa::atof(&GuiText_getString(me.value));
    let mut artword = me.artword();
    let oldCount = artword.data[me.muscle as usize].numberOfTargets;
    Artword_setTarget(&mut artword, me.muscle, tim, value)?;
    // Optimization instead of "updateList (me)".
    tim = if tim < 0.0 { 0.0 } else if tim > artword.totalTime { artword.totalTime } else { tim };
    let a = &artword.data[me.muscle as usize];
    let i = a.times.iter().position(|t| *t == tim).expect("Artword_setTarget") as i64 + 1;
    let itemText = renglon(tim, value);
    if a.numberOfTargets == oldCount { GuiList_replaceItem(me.list, &itemText, i) } else { GuiList_insertItem(me.list, &itemText, i) }
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn gui_drawingarea_cb_expose(me: ArtwordEditor) -> R<()> {
    if me.graphics.nulo() { return Ok(()) }
    Graphics_clearWs(me.graphics);
    con_graficos(me.graphics, |g| praat_graficos::artsynth::Artword_draw(&me.artword(), g, kArt_muscle(me.muscle as i32), true))
}
fn gui_drawingarea_cb_mouse(me: ArtwordEditor, event: &GuiDrawingArea_MouseEvent) {
    if me.graphics.nulo() { return }
    Graphics_setWindow(me.graphics, 0.0, me.artword().totalTime, -1.0, 1.0);
    Graphics_setInner(me.graphics);
    let (xWC, yWC) = Graphics_DCtoWC(me.graphics, event.x as i64, event.y as i64);
    Graphics_unsetInner(me.graphics);
    GuiText_setString(me.time, &ftoa::fixed(xWC, 6));
    GuiText_setString(me.value, &ftoa::fixed(yWC, 6));
}
pub fn ArtwordEditor_create(title: &str, artword: Obj) -> R<ArtwordEditor> {
    let mut me = ArtwordEditor::nuevo(Default::default());
    me.classInfo = &cArtwordEditor;
    Editor_init(me, 20, 40, 650, 600, title, Some(artword)).context(|| "Artword window not created.".into())?;
    me.graphics = Graphics_create_xmdrawingarea(me.drawingArea);
    updateList(me);
    Ok(me)
}
pub struct claseArtwordEditor; pub const cArtwordEditor: claseArtwordEditor = claseArtwordEditor;
impl Clase for claseArtwordEditor {
    fn nombre(&self) -> &'static str { "ArtwordEditor" }
    fn madre(&self) -> &'static dyn Clase { &cEditor }
    fn v1_dataChanged(&self, dg: DataGui, _: Editor) { updateList(dg.como()) }
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: ArtwordEditor = dg.como();
        let forma = me.windowForm;
        let mut dy = Machine_getMenuBarBottom();
        let rotulo = |a, b, y, t: &str| { GuiLabel_createShown(forma, a, b, y, y + Gui_LABEL_HEIGHT, t, 0); };
        rotulo(40, 100, dy + 3, "Targets:");
        rotulo(5, 65, dy + 20, "Times:");
        rotulo(80, 140, dy + 20, "Values:");
        me.list = GuiList_create(forma, 0, 140, dy + 40, dy + 340, true, None);
        GuiThing_show(me.list);
        GuiButton_createShown(forma, 10, 130, dy + 410, dy + 410 + Gui_PUSHBUTTON_HEIGHT, "Remove target", cb(move |_| gui_button_cb_removeTarget(me)), 0);
        me.drawingArea = GuiDrawingArea_createShown(forma, 170, 470, dy + 10, dy + 310, Avisos {
            expose: cb(move |_| gui_drawingarea_cb_expose(me)), mouse: cb(move |e: GuiDrawingArea_MouseEvent| { gui_drawingarea_cb_mouse(me, &e); Ok(()) }), key: None, resize: None, zoom: None,
        }, 0);
        rotulo(220, 270, dy + 340, "Time:");
        me.time = GuiText_createShown(forma, 270, 370, dy + 340, dy + 340 + Gui_TEXTFIELD_HEIGHT, 0);
        rotulo(220, 270, dy + 370, "Value:");
        me.value = GuiText_createShown(forma, 270, 370, dy + 370, dy + 370 + Gui_TEXTFIELD_HEIGHT, 0);
        GuiButton_createShown(forma, 240, 360, dy + 410, dy + 410 + Gui_PUSHBUTTON_HEIGHT, "Add target", cb(move |_| gui_button_cb_addTarget(me)), GuiButton_DEFAULT);
        GuiRadioGroup_begin();
        for i in 1..=kArt_muscle::MAX.0 {
            let b = GuiRadioButton_createShown(forma, 480, 0, dy, dy + Gui_RADIOBUTTON_HEIGHT, &kArt_muscle(i).text().to_string(), cb(move |_| { let mut me = me; me.muscle = i as i64; updateList(me); Ok(()) }), 0);
            me.button.push(b);
            dy += Gui_RADIOBUTTON_HEIGHT + Gui_RADIOBUTTON_SPACING - 2;
        }
        GuiRadioGroup_end();
        me.muscle = 1;
        GuiRadioButton_set(me.button[0]);
    }
}

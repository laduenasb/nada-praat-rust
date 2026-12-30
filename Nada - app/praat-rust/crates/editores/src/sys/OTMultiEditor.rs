// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/OTMultiEditor.h y gram/OTMultiEditor.cpp: una gramática OT de varios niveles.
//! Traducido de Praat 7.0.04 (Paul Boersma); el aviso de derechos completo está en el original.
use crate::*;
use praat_algoritmos::gram::OTMulti::*;
use praat_melder::{ftoa, Context};
use praat_objetos::clases::OTMulti;
use praat_objetos::enums::kOTGrammar_rerankingStrategy as Regla;
use praat_objetos::manual::OTMulti_sort;

editor! { structOTMultiEditor as OTMultiEditor : structHyperPage => structHyperPage, structEditor, structDataGui ; {
    form1: String = String::new(), form2: String = String::new(), form1Text: GuiText = nulo(), form2Text: GuiText = nulo(), selectedConstraint: i64 = 0, d_constraintsAreDrawnVertically: bool = false,
} }
impl structOTMultiEditor { pub fn otMulti(&self) -> Yo<OTMulti> { self.data().hijo() } }
fn menu_cb_evaluate(me: OTMultiEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Evaluate", None)? {
        cmd.REAL("evaluationNoise", "Evaluation noise", "2.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() { return cmd.EDITOR_DO(); }
    let v = cmd.EDITOR_LEE(e)?;
    Editor_save(me, "Evaluate");
    OTMulti_newDisharmonies(&mut me.otMulti(), v.real("evaluationNoise"))?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_evaluate_noise_2_0(me: OTMultiEditor, _: EditorCommand, _: Envio) -> R<()> {
    Editor_save(me, "Evaluate (noise 2.0)");
    OTMulti_newDisharmonies(&mut me.otMulti(), 2.0)?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_evaluate_tinyNoise(me: OTMultiEditor, _: EditorCommand, _: Envio) -> R<()> {
    Editor_save(me, "Evaluate (tiny noise)");
    OTMulti_newDisharmonies(&mut me.otMulti(), 1e-9)?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
/// El lugar de la restricción elegida en `constraints`.
fn elegida(me: OTMultiEditor) -> R<usize> {
    let g = me.otMulti();
    if me.selectedConstraint < 1 || me.selectedConstraint > g.numberOfConstraints { return throw("Select a constraint first."); }
    Ok(g.index[me.selectedConstraint as usize - 1] as usize - 1)
}
fn menu_cb_removeConstraint(me: OTMultiEditor, _: EditorCommand, _: Envio) -> R<()> {
    let nombre = me.otMulti().constraints[elegida(me)?].name.clone().unwrap_or_default();
    Editor_save(me, "Remove constraint");
    OTMulti_removeConstraint(&mut me.otMulti(), &nombre)?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_resetAllRankings(me: OTMultiEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Reset all rankings", None)? {
        cmd.REAL("ranking", "Ranking", "100.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() { return cmd.EDITOR_DO(); }
    let v = cmd.EDITOR_LEE(e)?;
    Editor_save(me, "Reset all rankings");
    OTMulti_reset(&mut me.otMulti(), v.real("ranking"))?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_editRanking(me: OTMultiEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Edit ranking", None)? {
        cmd.MUTABLE_COMMENT("constraintLabel", "")?;
        cmd.REAL("rankingValue", "Ranking value", "100.0")?;
        cmd.REAL("disharmony", "Disharmony", "100.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        let g = me.otMulti();
        let c = &g.constraints[elegida(me)?];
        cmd.SET_STRING("constraintLabel", c.name.as_deref().unwrap_or(""));
        cmd.SET_REAL("rankingValue", c.ranking);
        cmd.SET_REAL("disharmony", c.disharmony);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let i = elegida(me)?;
    Editor_save(me, "Edit ranking");
    let mut g = me.otMulti();
    {
        let c = &mut g.constraints[i];
        c.ranking = v.real("rankingValue");
        c.disharmony = v.real("disharmony");
    }
    OTMulti_sort(&mut g)?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn lee_formas(mut me: OTMultiEditor) {
    me.form1 = GuiText_getString(me.form1Text);
    me.form2 = GuiText_getString(me.form2Text);
}
fn menu_cb_learnOne(me: OTMultiEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Learn one", Some("OTGrammar: Learn one..."))? {
        cmd.OPTIONMENU_ENUM(&crate::kOTGrammar_rerankingStrategy::E, "updateRule", "Update rule", crate::kOTGrammar_rerankingStrategy::SYMMETRIC_ALL)?;
        cmd.OPTIONMENU("direction", "Direction", 3)?;
        for t in ["forward", "backward", "bidirectionally"] { cmd.OPTION(t) }
        cmd.REAL("plasticity", "Plasticity", "0.1")?;
        cmd.REAL("relativePlasticitySpreading", "Rel. plasticity spreading", "0.1")?;
        cmd.EDITOR_OK();
    }
    if e.menu() { return cmd.EDITOR_DO(); }
    let v = cmd.EDITOR_LEE(e)?;
    Editor_save(me, "Learn one");
    lee_formas(me);
    OTMulti_learnOne(&mut me.otMulti(), &me.form1, &me.form2, Regla(v.opcion("updateRule")), v.entero("direction"), v.real("plasticity"), v.real("relativePlasticitySpreading"))?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
pub fn OTMultiEditor_create(title: &str, objeto: Obj) -> R<OTMultiEditor> {
    let mut me = OTMultiEditor::nuevo(Default::default());
    me.classInfo = &cOTMultiEditor;
    HyperPage_init(me, title, Some(objeto)).context(|| "OTMulti window not created.".into())?;
    Ok(me)
}
pub struct claseOTMultiEditor; pub const cOTMultiEditor: claseOTMultiEditor = claseOTMultiEditor;
impl Clase for claseOTMultiEditor {
    fn nombre(&self) -> &'static str { "OTMultiEditor" }
    fn madre(&self) -> &'static dyn Clase { &cHyperPage }
    fn v_hasEditMenu(&self, _: DataGui) -> bool { true }
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: OTMultiEditor = dg.como();
        cHyperPage.v_createChildren(dg);
        const STRING_SPACING: i32 = 2;
        let (height, y) = (Machine_getTextHeight(), Machine_getMenuBarBottom() + 4);
        GuiButton_createShown(me.windowForm, 4, 124, y, y + height, "Partial forms:", cb(move |_| { lee_formas(me); Graphics_updateWs(me.graphics); Ok(()) }), GuiButton_DEFAULT);
        me.form1Text = GuiText_createShown(me.windowForm, 124 + STRING_SPACING, 274 + STRING_SPACING, y, y + Gui_TEXTFIELD_HEIGHT, 0);
        me.form2Text = GuiText_createShown(me.windowForm, 274 + 2 * STRING_SPACING, 424 + 2 * STRING_SPACING, y, y + Gui_TEXTFIELD_HEIGHT, 0);
    }
    fn v_createMenus(&self, dg: DataGui) {
        let me: OTMultiEditor = dg.como();
        cHyperPage.v_createMenus(dg);
        Editor_addCommand(me, "Edit", "-- edit ot --", 0, None).expect("menú");
        Editor_addCommand(me, "Edit", "Evaluate...", 0, cb!(menu_cb_evaluate)).expect("menú");
        Editor_addCommand(me, "Edit", "Evaluate (noise 2.0)", '2' as u32, cb!(menu_cb_evaluate_noise_2_0)).expect("menú");
        Editor_addCommand(me, "Edit", "Evaluate (tiny noise)", '9' as u32, cb!(menu_cb_evaluate_tinyNoise)).expect("menú");
        Editor_addCommand(me, "Edit", "Edit ranking...", 'E' as u32, cb!(menu_cb_editRanking)).expect("menú");
        Editor_addCommand(me, "Edit", "Reset all rankings...", 'R' as u32, cb!(menu_cb_resetAllRankings)).expect("menú");
        Editor_addCommand(me, "Edit", "Learn one...", '1' as u32, cb!(menu_cb_learnOne)).expect("menú");
        Editor_addCommand(me, "Edit", "-- remove --", 0, None).expect("menú");
        Editor_addCommand(me, "Edit", "Remove constraint", 0, cb!(menu_cb_removeConstraint)).expect("menú");
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cHyperPage.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "OT learning tutorial", 0, cb!(|_: OTMultiEditor, _, _| { Melder_help("OT learning"); Ok(()) }));
    }
    fn v_draw(&self, dg: DataGui) {
        let me: OTMultiEditor = dg.como();
        let ot = me.otMulti();
        let rowHeight = 0.25;
        let mut tableauHeight = 2.0 * rowHeight;
        HyperPage_listItem(me, "\t\t      %%ranking value\t      %disharmony\t      %plasticity");
        for icons in 1..=ot.numberOfConstraints {
            let c = &ot.constraints[ot.index[icons as usize - 1] as usize - 1];
            HyperPage_listItem(me, &cat!("\t", if icons == me.selectedConstraint { "♠\u{fe0e} " } else { "   " }, "@@", icons, "|", c.name.as_deref().unwrap_or(""), "@\t      ", ftoa::fixed(c.ranking, 3), "\t      ", ftoa::fixed(c.disharmony, 3), "\t      ", ftoa::fixed(c.plasticity, 6)))
        }
        Graphics_setAtSignIsLink(me.graphics, false);
        for icand in 1..=ot.numberOfCandidates { if OTMulti_candidateMatches(&ot, icand, &me.form1, &me.form2) { tableauHeight += rowHeight } }
        let (form1, form2, vertical) = (me.form1.clone(), me.form2.clone(), me.d_constraintsAreDrawnVertically);
        let r = HyperPage_picture(me, 20.0, tableauHeight, move |g| praat_graficos::gram::OTMulti_drawTableau(&mut me.otMulti(), g, &form1, &form2, vertical, true));
        if let Err(e) = r { Melder_flushError(&e, "") }
        Graphics_setAtSignIsLink(me.graphics, true)
    }
    fn v_goToPage(&self, dg: DataGui, title: Option<&str>) -> R<i32> {
        let mut me: OTMultiEditor = dg.como();
        if let Some(title) = title { me.selectedConstraint = ftoa::atoi(title) }
        Ok(1)
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/OTGrammarEditor.h y gram/OTGrammarEditor.cpp: una gramática OT, con sus restricciones y sus tablas.
//! Traducido de Praat 7.0.04 (Paul Boersma); el aviso de derechos completo está en el original.
use crate::*;
use praat_algoritmos::gram::OTGrammar::*;
use praat_graficos::base::Melder_graphicalHalf;
use praat_melder::{ftoa, Context};
use praat_objetos::clases::OTGrammar;
use praat_objetos::enums::{kOTGrammar_decisionStrategy, kOTGrammar_rerankingStrategy as Regla};
use praat_objetos::manual::OTGrammar_sort;

editor! { structOTGrammarEditor as OTGrammarEditor : structHyperPage => structHyperPage, structEditor, structDataGui ; { selected: i64 = 0, d_constraintsAreDrawnVertically: bool = false } }
impl structOTGrammarEditor { pub fn otGrammar(&self) -> Yo<OTGrammar> { self.data().hijo() } }
fn menu_cb_evaluate(me: OTGrammarEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Evaluate", None)? {
        cmd.REAL("noise", "Noise", "2.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() { return cmd.EDITOR_DO(); }
    let v = cmd.EDITOR_LEE(e)?;
    Editor_save(me, "Evaluate");
    OTGrammar_newDisharmonies(&mut me.otGrammar(), v.real("noise"))?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_evaluate_noise_2_0(me: OTGrammarEditor, _: EditorCommand, _: Envio) -> R<()> {
    Editor_save(me, "Evaluate (noise 2.0)");
    OTGrammar_newDisharmonies(&mut me.otGrammar(), 2.0)?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_evaluate_tinyNoise(me: OTGrammarEditor, _: EditorCommand, _: Envio) -> R<()> {
    Editor_save(me, "Evaluate (tiny noise)");
    OTGrammar_newDisharmonies(&mut me.otGrammar(), 1e-9)?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
/// El lugar de la restricción elegida en `constraints`.
fn elegida(me: OTGrammarEditor) -> R<usize> {
    let g = me.otGrammar();
    if me.selected < 1 || me.selected > g.numberOfConstraints { return throw("Select a constraint first."); }
    Ok(g.index[me.selected as usize - 1] as usize - 1)
}
fn menu_cb_removeConstraint(me: OTGrammarEditor, _: EditorCommand, _: Envio) -> R<()> {
    let nombre = me.otGrammar().constraints[elegida(me)?].name.clone().unwrap_or_default();
    Editor_save(me, "Remove constraint");
    OTGrammar_removeConstraint(&mut me.otGrammar(), &nombre)?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_resetAllRankings(me: OTGrammarEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Reset all rankings", None)? {
        cmd.REAL("ranking", "Ranking", "100.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() { return cmd.EDITOR_DO(); }
    let v = cmd.EDITOR_LEE(e)?;
    Editor_save(me, "Reset all rankings");
    OTGrammar_reset(&mut me.otGrammar(), v.real("ranking"))?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_evaluate_zeroNoise(me: OTGrammarEditor, _: EditorCommand, _: Envio) -> R<()> {
    Editor_save(me, "Evaluate (zero noise)");
    OTGrammar_newDisharmonies(&mut me.otGrammar(), 0.0)?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_editConstraint(me: OTGrammarEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Edit constraint", None)? {
        cmd.MUTABLE_COMMENT("constraintLabel", "")?;
        cmd.REAL("rankingValue", "Ranking value", "100.0")?;
        cmd.REAL("disharmony", "Disharmony", "100.0")?;
        cmd.REAL("plasticity", "Plasticity", "1.0")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        let g = me.otGrammar();
        let c = &g.constraints[elegida(me)?];
        cmd.SET_STRING("constraintLabel", c.name.as_deref().unwrap_or(""));
        cmd.SET_REAL("rankingValue", c.ranking);
        cmd.SET_REAL("disharmony", c.disharmony);
        cmd.SET_REAL("plasticity", c.plasticity);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let i = elegida(me)?;
    Editor_save(me, "Edit constraint");
    let mut g = me.otGrammar();
    {
        let c = &mut g.constraints[i];
        c.ranking = v.real("rankingValue");
        c.disharmony = v.real("disharmony");
        c.plasticity = v.real("plasticity");
    }
    OTGrammar_sort(&mut g)?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_learnOne(me: OTGrammarEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Learn one", Some("OTGrammar: Learn one..."))? {
        cmd.COMMENT("Underlying form:")?;
        cmd.SENTENCE("inputString", "Input string", "")?;
        cmd.COMMENT("Adult surface form:")?;
        cmd.SENTENCE("outputString", "Output string", "")?;
        cmd.REAL("evaluationNoise", "Evaluation noise", "2.0")?;
        cmd.OPTIONMENU_ENUM(&crate::kOTGrammar_rerankingStrategy::E, "updateRule", "Update rule", crate::kOTGrammar_rerankingStrategy::SYMMETRIC_ALL)?;
        cmd.REAL("plasticity", "Plasticity", "0.1")?;
        cmd.REAL("relativePlasticitySpreading", "Rel. plasticity spreading", "0.1")?;
        cmd.BOOLEAN("honourLocalRankings", "Honour local rankings", true)?;
        cmd.EDITOR_OK();
    }
    if e.menu() { return cmd.EDITOR_DO(); }
    let v = cmd.EDITOR_LEE(e)?;
    Editor_save(me, "Learn one");
    OTGrammar_learnOne(&mut me.otGrammar(), &v.texto("inputString"), &v.texto("outputString"), v.real("evaluationNoise"), Regla(v.opcion("updateRule")), v.logico("honourLocalRankings"),
        v.real("plasticity"), v.real("relativePlasticitySpreading"), true, true, None)?;
    OTGrammar_sort(&mut me.otGrammar())?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn menu_cb_learnOneFromPartialOutput(me: OTGrammarEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Learn one from partial adult output", None)? {
        cmd.COMMENT("Partial adult surface form (e.g. overt form):")?;
        cmd.SENTENCE("partialOutput", "Partial output", "")?;
        cmd.REAL("evaluationNoise", "Evaluation noise", "2.0")?;
        cmd.OPTIONMENU_ENUM(&crate::kOTGrammar_rerankingStrategy::E, "updateRule", "Update rule", crate::kOTGrammar_rerankingStrategy::SYMMETRIC_ALL)?;
        cmd.REAL("plasticity", "Plasticity", "0.1")?;
        cmd.REAL("relativePlasticitySpreading", "Rel. plasticity spreading", "0.1")?;
        cmd.BOOLEAN("honourLocalRankings", "Honour local rankings", true)?;
        cmd.NATURAL("numberOfChews", "Number of chews", "1")?;
        cmd.EDITOR_OK();
    }
    if e.menu() { return cmd.EDITOR_DO(); }
    let v = cmd.EDITOR_LEE(e)?;
    Editor_save(me, "Learn one from partial output");
    OTGrammar_learnOneFromPartialOutput(&mut me.otGrammar(), &v.texto("partialOutput"), v.real("evaluationNoise"), Regla(v.opcion("updateRule")), v.logico("honourLocalRankings"),
        v.real("plasticity"), v.real("relativePlasticitySpreading"), v.entero("numberOfChews"), true)?;
    OTGrammar_sort(&mut me.otGrammar())?;
    Graphics_updateWs(me.graphics);
    Editor_broadcastDataChanged(me);
    Ok(())
}
pub fn OTGrammarEditor_create(title: &str, objeto: Obj) -> R<OTGrammarEditor> {
    let mut me = OTGrammarEditor::nuevo(Default::default());
    me.classInfo = &cOTGrammarEditor;
    HyperPage_init(me, title, Some(objeto)).context(|| "OTGrammar window not created.".into())?;
    Ok(me)
}
pub struct claseOTGrammarEditor; pub const cOTGrammarEditor: claseOTGrammarEditor = claseOTGrammarEditor;
impl Clase for claseOTGrammarEditor {
    fn nombre(&self) -> &'static str { "OTGrammarEditor" }
    fn madre(&self) -> &'static dyn Clase { &cHyperPage }
    fn v_hasEditMenu(&self, _: DataGui) -> bool { true }
    fn v_createMenus(&self, dg: DataGui) {
        let me: OTGrammarEditor = dg.como();
        cHyperPage.v_createMenus(dg);
        Editor_addCommand(me, "Edit", "-- edit ot --", 0, None).expect("menú");
        Editor_addCommand(me, "Edit", "Evaluate...", 0, cb!(menu_cb_evaluate)).expect("menú");
        Editor_addCommand(me, "Edit", "Evaluate (noise 2.0)", '2' as u32, cb!(menu_cb_evaluate_noise_2_0)).expect("menú");
        Editor_addCommand(me, "Edit", "Evaluate (zero noise)", '0' as u32, cb!(menu_cb_evaluate_zeroNoise)).expect("menú");
        Editor_addCommand(me, "Edit", "Evaluate (tiny noise)", '9' as u32, cb!(menu_cb_evaluate_tinyNoise)).expect("menú");
        Editor_addCommand(me, "Edit", "Edit constraint...", 'E' as u32, cb!(menu_cb_editConstraint)).expect("menú");
        Editor_addCommand(me, "Edit", "Reset all rankings...", 'R' as u32, cb!(menu_cb_resetAllRankings)).expect("menú");
        Editor_addCommand(me, "Edit", "Learn one...", 0, cb!(menu_cb_learnOne)).expect("menú");
        Editor_addCommand(me, "Edit", "Learn one from partial output...", '1' as u32, cb!(menu_cb_learnOneFromPartialOutput)).expect("menú");
        Editor_addCommand(me, "Edit", "-- remove ot --", 0, None).expect("menú");
        Editor_addCommand(me, "Edit", "Remove constraint", 0, cb!(menu_cb_removeConstraint)).expect("menú");
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cHyperPage.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "OTGrammarEditor help", '?' as u32, cb!(|_: OTGrammarEditor, _, _| { Melder_help("OTGrammarEditor"); Ok(()) }));
        EditorMenu_addCommand(menu, "OTGrammar help", 0, cb!(|_: OTGrammarEditor, _, _| { Melder_help("OTGrammar"); Ok(()) }));
        EditorMenu_addCommand(menu, "OT learning tutorial", 0, cb!(|_: OTGrammarEditor, _, _| { Melder_help("OT learning"); Ok(()) }));
    }
    fn v_draw(&self, dg: DataGui) {
        let me: OTGrammarEditor = dg.como();
        let ot = me.otGrammar();
        let exponencial = ot.decisionStrategy == kOTGrammar_decisionStrategy::EXPONENTIAL_HG || ot.decisionStrategy == kOTGrammar_decisionStrategy::EXPONENTIAL_MAXIMUM_ENTROPY;
        HyperPage_listItem(me, &cat!("\t\t      %%ranking value\t      %disharmony\t      %plasticity", if exponencial { "\t   %%e^^disharmony" } else { "" }));
        for icons in 1..=ot.numberOfConstraints {
            let c = &ot.constraints[ot.index[icons as usize - 1] as usize - 1];
            let mut text = cat!("\t", if icons == me.selected { "♠\u{fe0e} " } else { "   " }, "@@", icons, "|", c.name.as_deref().unwrap_or(""), "@\t      ", ftoa::fixed(c.ranking, 3), "\t      ", ftoa::fixed(c.disharmony, 3), "\t      ", ftoa::fixed(c.plasticity, 6));
            if exponencial { text += &cat!("\t ", Melder_graphicalHalf(c.disharmony.exp())) }
            HyperPage_listItem(me, &text)
        }
        Graphics_setAtSignIsLink(me.graphics, false);
        for tableau in &ot.tableaus {
            let (input, vertical) = (tableau.input.clone().unwrap_or_default(), me.d_constraintsAreDrawnVertically);
            let rowHeight = 0.25;
            let r = HyperPage_picture(me, 20.0, rowHeight * (tableau.numberOfCandidates + 2) as f64, move |g| praat_graficos::gram::OTGrammar_drawTableau(&mut me.otGrammar(), g, vertical, &input));
            if let Err(e) = r { Melder_flushError(&e, "") }
        }
        Graphics_setAtSignIsLink(me.graphics, true)
    }
    fn v_goToPage(&self, dg: DataGui, title: Option<&str>) -> R<i32> {
        let mut me: OTGrammarEditor = dg.como();
        if let Some(title) = title { me.selected = ftoa::atoi(title) }
        Ok(1)
    }
}

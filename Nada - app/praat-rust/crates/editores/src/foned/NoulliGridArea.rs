// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/NoulliGridArea.h y gram/NoulliGridArea.cpp: la zona de un NoulliGrid. Copyright (C) 2018,2020-2023 Paul Boersma.
use crate::*;
use praat_algoritmos::gram::NoulliGrid::*;
use praat_melder::ftoa;
use praat_objetos::clases::NoulliGrid;

editor! { structNoulliGridArea as NoulliGridArea : structFunctionArea => structFunctionArea, structDataGui ; {} }
impl structNoulliGridArea { pub fn noulliGrid(&self) -> Yo<NoulliGrid> { self.data().como() } }
pub fn NoulliGridArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> NoulliGridArea { SoundArea_create_de(&cNoulliGridArea, structNoulliGridArea::default(), editable, optionalToCopy, boss) }
fn INFO_selection(me: NoulliGridArea, _: EditorCommand, _: Envio) -> R<()> {
    let g = me.noulliGrid();
    MelderInfo_open();
    for itier in 1..=g.tiers.at.len() as i64 {
        MelderInfo_writeLine(&cat!("Tier number: ", itier));
        let average = NoulliGrid_average(&g, itier, me.startSelection(), me.endSelection())?;
        let nombre = |i: i64| g.categoryNames.get((i - 1) as usize).and_then(|x| x.as_deref()).unwrap_or("");
        for icat in 1..=average.numberOfCategories { MelderInfo_writeLine(&cat!("   p(", icat, ") = ", ftoa::fixed(average.probabilities[icat as usize - 1], 6), "   ; ", nombre(icat))) }
        let winningCategory = NoulliPoint_getWinningCategory(&average);
        MelderInfo_writeLine(&cat!("   Winner: ", winningCategory, "   ; ", nombre(winningCategory)));
    }
    MelderInfo_close();
    Ok(())
}
pub struct claseNoulliGridArea; pub const cNoulliGridArea: claseNoulliGridArea = claseNoulliGridArea;
impl Clase for claseNoulliGridArea {
    fn nombre(&self) -> &'static str { "NoulliGridArea" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionArea }
    fn v_drawInside(&self, dg: DataGui) {
        let me: NoulliGridArea = dg.como();
        if let Err(e) = con_graficos(me.graphics(), |g| praat_graficos::gram::NoulliGrid_paintInside(&me.noulliGrid(), g, me.startWindow(), me.endWindow())) { Melder_flushError(&e, "") }
    }
    fn v_createMenus(&self, dg: DataGui) {
        let me: NoulliGridArea = dg.como();
        cFunctionArea.v_createMenus(dg);
        let menu = Editor_addMenu(me.functionEditor(), "NoulliGrid", 0);
        FunctionAreaMenu_addCommand(menu, "- Query selected part of NoulliGrid:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Info on selection", 'P' as u32 + GuiMenu_DEPTH_1, cb!(INFO_selection), me);
    }
}

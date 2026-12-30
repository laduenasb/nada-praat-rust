// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/CubeGridArea.h y gram/CubeGridArea.cpp: la zona de un CubeGrid. Copyright (C) 2018,2020-2023 Paul Boersma.
use crate::*;
use praat_algoritmos::gram::CubeGrid::*;
use praat_melder::ftoa;
use praat_objetos::clases::CubeGrid;

editor! { structCubeGridArea as CubeGridArea : structFunctionArea => structFunctionArea, structDataGui ; {} }
impl structCubeGridArea { pub fn cubeGrid(&self) -> Yo<CubeGrid> { self.data().como() } }
pub fn CubeGridArea_create(editable: bool, optionalToCopy: Option<&dyn Data>, boss: impl Into<Editor>) -> CubeGridArea { SoundArea_create_de(&cCubeGridArea, structCubeGridArea::default(), editable, optionalToCopy, boss) }
fn INFO_selection(me: CubeGridArea, _: EditorCommand, _: Envio) -> R<()> {
    let g = me.cubeGrid();
    MelderInfo_open();
    for itier in 1..=g.tiers.at.len() as i64 {
        MelderInfo_writeLine(&cat!("Tier number: ", itier));
        let average = CubeGrid_average(&g, itier, me.startSelection(), me.endSelection())?;
        MelderInfo_writeLine(&cat!("   red   = ", ftoa::fixed(average.red, 6), "   ; ", g.redName.as_deref().unwrap_or(""), "   green = ", ftoa::fixed(average.green, 6), "   ; ", g.greenName.as_deref().unwrap_or(""), "   blue  = ", ftoa::fixed(average.blue, 6), "   ; ", g.blueName.as_deref().unwrap_or("")));
    }
    MelderInfo_close();
    Ok(())
}
pub struct claseCubeGridArea; pub const cCubeGridArea: claseCubeGridArea = claseCubeGridArea;
impl Clase for claseCubeGridArea {
    fn nombre(&self) -> &'static str { "CubeGridArea" }
    fn madre(&self) -> &'static dyn Clase { &cFunctionArea }
    fn v_drawInside(&self, dg: DataGui) {
        let me: CubeGridArea = dg.como();
        if let Err(e) = con_graficos(me.graphics(), |g| praat_graficos::gram::CubeGrid_paintInside(&me.cubeGrid(), g, me.startWindow(), me.endWindow())) { Melder_flushError(&e, "") }
    }
    fn v_createMenus(&self, dg: DataGui) {
        let me: CubeGridArea = dg.como();
        cFunctionArea.v_createMenus(dg);
        let menu = Editor_addMenu(me.functionEditor(), "CubeGrid", 0);
        FunctionAreaMenu_addCommand(menu, "- Query selected part of CubeGrid:", 0, None, me);
        FunctionAreaMenu_addCommand(menu, "Info on selection", 'P' as u32 + GuiMenu_DEPTH_1, cb!(INFO_selection), me);
    }
}

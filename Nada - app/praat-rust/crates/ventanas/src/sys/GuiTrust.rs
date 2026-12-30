// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/GuiTrust.cpp. Copyright (C) 2024 Paul Boersma.
use crate::*;

/// Hasta cinco párrafos y cinco botones; los que no hay son `None`.
pub fn GuiTrust_createDialog(optionalParent: GuiWindow, message: [Option<&str>; 5], option: [Option<&str>; 5]) -> GuiDialog {
    const DIALOG_WIDTH: i32 = 700;
    const BUTTON_HEIGHT: i32 = 60;
    const SHORT_LABEL_HEIGHT: i32 = 25;
    const STEP_LABEL_HEIGHT: i32 = 15;
    let labelHeight = |m: &str| SHORT_LABEL_HEIGHT + (m.contains('\n') as i32 + m.contains('“') as i32) * STEP_LABEL_HEIGHT;
    let mut dialogHeight = Gui_TOP_DIALOG_SPACING;
    for m in message.iter().flatten() { dialogHeight += labelHeight(m) + Gui_VERTICAL_DIALOG_SPACING_SAME }
    dialogHeight += Gui_VERTICAL_DIALOG_SPACING_DIFFERENT;
    dialogHeight += option.iter().flatten().count() as i32 * (BUTTON_HEIGHT + Gui_VERTICAL_DIALOG_SPACING_SAME);
    dialogHeight += 60; // the Help button

    let (x, buttonWidth) = (Gui_LEFT_DIALOG_SPACING, DIALOG_WIDTH - Gui_LEFT_DIALOG_SPACING - Gui_RIGHT_DIALOG_SPACING);
    let me = GuiDialog_create(optionalParent, 150, 70, DIALOG_WIDTH, dialogHeight, "Praat Trust window: checking for security and safety", None, GuiDialog_Modality::BLOCKING);
    let mut y = Gui_TOP_DIALOG_SPACING;
    for m in message.iter().flatten() {
        let h = labelHeight(m);
        GuiLabel_createShown(me, x, x + buttonWidth, y, y + h, m, GuiLabel_CENTRE | GuiLabel_MULTILINE | if m.contains('“') { GuiLabel_BOLD } else { 0 });
        y += h + Gui_VERTICAL_DIALOG_SPACING_SAME;
    }
    y += Gui_VERTICAL_DIALOG_SPACING_DIFFERENT;
    for (i, o) in option.iter().enumerate() {
        if let Some(o) = o {
            GuiButton_createShown(me, x, x + buttonWidth, y, y + BUTTON_HEIGHT, o, None, GuiButton_MULTILINE + if i == 0 { GuiButton_DEFAULT } else { 0 });
            y += BUTTON_HEIGHT + Gui_VERTICAL_DIALOG_SPACING_SAME;
        }
    }
    me
}
/// El número del botón pulsado. Cerrar y el primer botón son error; quien llama debe además parar el guion (Interpreter_stop).
pub fn GuiTrust_get(optionalParent: GuiWindow, message: [Option<&str>; 5], option: [Option<&str>; 5]) -> R<i64> {
    let me = GuiTrust_createDialog(optionalParent, message, option);
    GuiThing_show(me);
    let clickedButtonId = GuiDialog_run(me);
    GuiThing_hide(me);
    // En C++ se destruye d_widget, el formulario: la ventana del cuadro queda escondida para siempre.
    GuiObject_destroy(me.d_widget);
    if clickedButtonId == 0 || clickedButtonId == 1 { return throw("You interrupted the script."); }
    Ok(clickedButtonId)
}

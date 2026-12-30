// SPDX-License-Identifier: GPL-3.0-or-later
//! stat/TableEditor.h y stat/TableEditor.cpp: las celdas de un Table.
//! Copyright (C) 2006-2013,2015-2023,2025,2026 Paul Boersma
use crate::*;
use praat_graficos::stat::Table_getStringValue_a;
use praat_objetos::clases::Table;

const SIZE_INCHES: i64 = 80;
pub const kTableEditor_MAXNUM_VISIBLE_COLUMNS: usize = 100;
editor! { structTableEditor as TableEditor : structEditor => structEditor, structDataGui ; {
    topRow: i64 = 1, leftColumn: i64 = 1, selectedRow: i64 = 1, selectedColumn: i64 = 1,
    text: GuiText = nulo(), drawingArea: GuiDrawingArea = nulo(), horizontalScrollBar: GuiScrollBar = nulo(), verticalScrollBar: GuiScrollBar = nulo(),
    columnLeft: [f64; kTableEditor_MAXNUM_VISIBLE_COLUMNS] = [0.0; kTableEditor_MAXNUM_VISIBLE_COLUMNS], columnRight: [f64; kTableEditor_MAXNUM_VISIBLE_COLUMNS] = [0.0; kTableEditor_MAXNUM_VISIBLE_COLUMNS],
    graphics: GraphicsScreen = nulo(),
} }
impl structTableEditor {
    pub fn table(&self) -> Yo<Table> { self.data().hijo() }
    /// rowmin, rowmax, colmin y colmax: lo que cabe. 400 filas en 80 pulgadas son 14.4 puntos por fila.
    fn visible(&self) -> [i64; 4] {
        let table = self.table();
        [Melder_clippedLeft(1, self.topRow), Melder_clippedRight(self.topRow + 397, table.rows.at.len() as i64), self.leftColumn, Melder_clippedRight(self.leftColumn + kTableEditor_MAXNUM_VISIBLE_COLUMNS as i64 - 1, table.numberOfColumns)]
    }
}
fn updateScrollBars(me: TableEditor) {
    GuiScrollBar_set(me.verticalScrollBar, undefined, me.table().rows.at.len() as f64 + 1.0, me.topRow as f64, undefined, undefined, undefined);
    GuiScrollBar_set(me.horizontalScrollBar, undefined, me.table().numberOfColumns as f64 + 1.0, me.leftColumn as f64, undefined, undefined, undefined);
}
fn menu_cb_preferences(me: TableEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("TableEditor settings", None)? {
        cmd.OPTIONMENU("useTextStyles", "The symbols %#_^ in labels", me.dB("useTextStyles") as i64 + 1)?;
        cmd.OPTION("are shown as typed");
        cmd.OPTION("mean italic/bold/sub/super");
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_OPTION("useTextStyles", me.iB("useTextStyles") as i32 + 1);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    me.setInstancePref("useTextStyles", v.opcion("useTextStyles") != 1);
    Graphics_updateWs(me.graphics);
    Ok(())
}
fn gui_drawingarea_cb_mouse(me: TableEditor, event: &GuiDrawingArea_MouseEvent) -> R<()> {
    if me.graphics.nulo() || !event.isClick() { return Ok(()) }
    let [rowmin, rowmax, colmin, colmax] = me.visible();
    let (xWC, yWC) = Graphics_DCtoWC(me.graphics, event.x as i64, event.y as i64);
    if yWC < rowmin as f64 - 0.45 || yWC > rowmax as f64 + 0.55 { return Ok(()) }
    for icol in colmin..=colmax {
        let i = (icol - colmin) as usize;
        if xWC > me.columnLeft[i] && xWC < me.columnRight[i] {
            if me.v_clickCell(Melder_iround(yWC)?, icol, event.shiftKeyPressed)? { Graphics_updateWs(me.graphics) }
            return Ok(());
        }
    }
    Ok(())
}
pub fn TableEditor_init(me: impl Into<TableEditor>, title: &str, table: impl Into<Dato>) -> R<()> {
    let mut me: TableEditor = me.into();
    let table = table.into().pon(me);
    Editor_init(me, 0, 0, 700, 500, title, table)?;
    (me.topRow, me.leftColumn, me.selectedColumn, me.selectedRow) = (1, 1, 1, 1);
    me.graphics = Graphics_create_xmdrawingarea(me.drawingArea);
    let size_pixels = SIZE_INCHES * Graphics_getResolution(me.graphics) as i64;
    Graphics_setWsViewport(me.graphics, 0, size_pixels, 0, size_pixels);
    Graphics_setWsWindow(me.graphics, 0.0, size_pixels as f64, 0.0, size_pixels as f64);
    Graphics_setViewport(me.graphics, 0.0, size_pixels as f64, 0.0, size_pixels as f64);
    Graphics_setFont(me.graphics, kGraphics_font::COURIER);
    Graphics_setFontSize(me.graphics, 12.0);
    Graphics_setUnderscoreIsSubscript(me.graphics, false);
    Graphics_setAtSignIsLink(me.graphics, true);
    Ok(())
}
pub fn TableEditor_create(title: &str, table: impl Into<Dato>) -> R<TableEditor> {
    let me: TableEditor = Thing_new(&cTableEditor);
    TableEditor_init(me, title, table).context(|| "TableEditor not created.".into())?;
    Ok(me)
}

pub struct claseTableEditor; pub const cTableEditor: claseTableEditor = claseTableEditor;
impl Clase for claseTableEditor {
    fn nombre(&self) -> &'static str { "TableEditor" }
    fn madre(&self) -> &'static dyn Clase { &cEditor }
    fn v1_info(&self, dg: DataGui) {
        cEditor.v1_info(dg);
        MelderInfo_writeLine(&cat!("Table uses text styles: ", dg.iB("useTextStyles")));
    }
    fn v1_dataChanged(&self, dg: DataGui, _: Editor) {
        let mut me: TableEditor = dg.como();
        Melder_clipRight!(me.topRow, me.table().rows.at.len() as i64);
        Melder_clipRight!(me.leftColumn, me.table().numberOfColumns);
        updateScrollBars(me);
        Graphics_updateWs(me.graphics);
    }
    fn v_draw(&self, dg: DataGui) {
        let mut me: TableEditor = dg.como();
        const spacing: f64 = 2.0; // millimetres at both edges
        let (g, table, estilos) = (me.graphics, me.table(), me.iB("useTextStyles"));
        let [rowmin, rowmax, colmin, colmax] = me.visible();
        let arriba = rowmin as f64;
        let celda = |irow: i64, icol: i64| match Table_getStringValue_a(&table, irow, icol) { "" => "?".to_string(), s => s.to_string() };
        let rotulo = |icol: i64| table.columnHeaders[icol as usize - 1].label.clone().unwrap_or_default();
        let ancho = |t: &str| Graphics_textWidth(g, t);
        let masAncho = |a: f64, b: f64| if b > a { b } else { a };
        Graphics_clearWs(g);
        Graphics_setTextAlignment(g, Graphics_CENTRE, Graphics_HALF);
        Graphics_setWindow(g, 0.0, 1.0, arriba + 397.5, arriba - 2.5);
        Graphics_setColour(g, Melder_SILVER);
        Graphics_fillRectangle(g, 0.0, 1.0, arriba - 2.5, arriba - 0.5);
        Graphics_setColour(g, Melder_BLACK);
        Graphics_line(g, 0.0, arriba - 0.5, 1.0, arriba - 0.5);
        Graphics_setWindow(g, 0.0, Graphics_dxWCtoMM(g, 1.0), arriba + 397.5, arriba - 2.5);
        // The width of the column with the row numbers.
        me.columnLeft[0] = (rowmin..=rowmax).fold(ancho("row"), |a, irow| masAncho(a, ancho(&Melder_integer(irow)))) + 2.0 * spacing;
        Graphics_setColour(g, Melder_SILVER);
        Graphics_fillRectangle(g, 0.0, me.columnLeft[0], arriba - 0.5, arriba + 397.5);
        Graphics_setColour(g, Melder_BLACK);
        Graphics_line(g, me.columnLeft[0], arriba - 0.5, me.columnLeft[0], arriba + 397.5);
        for icol in colmin..=colmax {
            let i = (icol - colmin) as usize;
            let columnWidth = (rowmin..=rowmax).fold(masAncho(ancho(&Melder_integer(icol)), ancho(&rotulo(icol))), |a, irow| masAncho(a, ancho(&celda(irow, icol))));
            me.columnRight[i] = me.columnLeft[i] + columnWidth + 2.0 * spacing;
            if icol < colmax { me.columnLeft[i + 1] = me.columnRight[i] }
        }
        // Text can be "graphic" or not.
        Graphics_setPercentSignIsItalic(g, estilos);
        Graphics_setNumberSignIsBold(g, estilos);
        Graphics_setCircumflexIsSuperscript(g, estilos);
        Graphics_setUnderscoreIsSubscript(g, estilos);
        let medio = me.columnLeft[0] / 2.0;
        Graphics_text(g, medio, arriba - 1.0, "row");
        for irow in rowmin..=rowmax { Graphics_text(g, medio, irow as f64, &Melder_integer(irow)) }
        for icol in colmin..=colmax {
            let i = (icol - colmin) as usize;
            let mid = (me.columnLeft[i] + me.columnRight[i]) / 2.0;
            Graphics_text(g, mid, arriba - 2.0, &Melder_integer(icol));
            let columnLabel = rotulo(icol);
            Graphics_text(g, mid, arriba - 1.0, if columnLabel.is_empty() { "?" } else { &columnLabel });
        }
        for irow in rowmin..=rowmax { for icol in colmin..=colmax {
            let i = (icol - colmin) as usize;
            if irow == me.selectedRow && icol == me.selectedColumn {
                Graphics_setColour(g, Melder_YELLOW);
                let dx = Graphics_dxMMtoWC(g, 0.3);
                Graphics_fillRectangle(g, me.columnLeft[i] + dx, me.columnRight[i] - dx, irow as f64 - 0.45, irow as f64 + 0.55);
                Graphics_setColour(g, Melder_BLACK);
            }
            Graphics_text(g, (me.columnLeft[i] + me.columnRight[i]) / 2.0, irow as f64, &celda(irow, icol));
        } }
    }
    fn v_clickCell(&self, dg: DataGui, row: i64, column: i64, _: bool) -> R<bool> {
        let mut me: TableEditor = dg.como();
        (me.selectedRow, me.selectedColumn) = (row, column);
        Ok(true)
    }
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: TableEditor = dg.como();
        let (mut y, ancho) = (Machine_getMenuBarBottom() + 4, Machine_getScrollBarWidth());
        me.text = GuiText_createShown(me.windowForm, 0, 0, y, y + Machine_getTextHeight(), 0);
        GuiText_setChangedCallback(me.text, cb(move |_| { Editor_broadcastDataChanged(me); Ok(()) }));
        y += Machine_getTextHeight() + 4;
        me.drawingArea = GuiDrawingArea_createShown(me.windowForm, 0, -ancho, y, -ancho, Avisos {
            expose: cb(move |_| { if me.graphics.si() { me.v_draw() } Ok(()) }), mouse: cb(move |e: GuiDrawingArea_MouseEvent| gui_drawingarea_cb_mouse(me, &e)), key: None,
            resize: cb(move |_| { if me.graphics.si() { Graphics_updateWs(me.graphics) } Ok(()) }), zoom: None,
        }, 0);
        // Tras mover una barra se espera al expose.
        me.verticalScrollBar = GuiScrollBar_createShown(me.windowForm, -ancho, 0, y, -ancho, [1.0, me.table().rows.at.len() as f64 + 1.0, 1.0, 1.0, 1.0, 10.0], cb(move |e: GuiScrollBarEvent| {
            let (mut me, value) = (me, GuiScrollBar_getValue(e.scrollBar) as i64);
            if value != me.topRow { me.topRow = value; Graphics_updateWs(me.graphics) }
            Ok(())
        }), 0);
        me.horizontalScrollBar = GuiScrollBar_createShown(me.windowForm, 0, -ancho, -ancho, 0, [1.0, me.table().numberOfColumns as f64 + 1.0, 1.0, 1.0, 1.0, 3.0], cb(move |e: GuiScrollBarEvent| {
            let (mut me, value) = (me, GuiScrollBar_getValue(e.scrollBar) as i64);
            if value != me.leftColumn { me.leftColumn = value; Graphics_updateWs(me.graphics) }
            Ok(())
        }), GuiScrollBar_HORIZONTAL);
        GuiDrawingArea_setSwipable(me.drawingArea, me.horizontalScrollBar, me.verticalScrollBar);
    }
    fn v_createMenus(&self, dg: DataGui) {
        cEditor.v_createMenus(dg);
        let me: TableEditor = dg.como();
        let pon = |menu: &str, titulo: &str, flags: u32, f: Option<Orden>| { Editor_addCommand(me, menu, titulo, flags, f).expect("menú"); };
        pon("File", "Preferences...", 0, cb!(menu_cb_preferences));
        pon("File", "-- before scripting --", 0, None);
        pon("Edit", "-- cut copy paste text --", 0, None);
        pon("Edit", "Cut text", 'X' as u32, cb!(|me: TableEditor, _, _| { GuiText_cut(me.text); Ok(()) }));
        pon("Edit", "Copy text", 'C' as u32, cb!(|me: TableEditor, _, _| { GuiText_copy(me.text); Ok(()) }));
        pon("Edit", "Paste text", 'V' as u32, cb!(|me: TableEditor, _, _| { GuiText_paste(me.text); Ok(()) }));
        pon("Edit", "Erase text", 0, cb!(|me: TableEditor, _, _| { GuiText_remove(me.text); Ok(()) }));
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "TableEditor help", '?' as u32, cb!(|_: TableEditor, _, _| { Melder_help("TableEditor"); Ok(()) }));
    }
}

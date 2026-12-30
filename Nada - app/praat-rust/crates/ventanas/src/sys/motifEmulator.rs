// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/motifEmulator.cpp: una imitación de Motif sobre las ventanas de Windows.
//! Copyright (C) 1993-2026 Paul Boersma.
//!
//! No están: Melder_debug == 34 (traza de memoria) ni las trazas `trace (…)`.
//! WinMain es `GuiWin_winMain`. La rama de medidas de marco es la de Clang (8 píxeles), la del Praat.exe oficial.
use crate::*;
use std::cell::{Cell, RefCell};
use std::ptr::{null, null_mut};
use std::rc::Rc;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Controls::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Input::Pointer::EnableMouseInPointer;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use Arg::*;

const PRAAT_WINDOW_CLASS_NUMBER: i32 = 1;
pub const _motif_SHIFT_MASK: i32 = 1;
pub const _motif_COMMAND_MASK: i32 = 2;
pub const _motif_OPTION_MASK: i32 = 4;
const CELL_HEIGHT: i32 = 15;
const MAXIMUM_NUMBER_OF_MENUS: usize = 4000;
const MINIMUM_MENU_ITEM_ID: usize = MAXIMUM_NUMBER_OF_MENUS + 1;
const MAXIMUM_MENU_ITEM_ID: usize = 32767;
pub const WM_APP_WORK_PROC: u32 = WM_APP + 0x5C;
/// SM_CXFIXEDFRAME, SM_CXSIZEFRAME…: Praat, compilado con Clang, pone 8.
const MARCO: i32 = 8;

type WorkProc = Rc<dyn Fn() -> bool>;
#[derive(Clone)]
struct TimeOut { proc: Rc<dyn Fn(usize)>, start: f64, interval: f64 }
struct Estado {
    quit: RefCell<Option<Rc<dyn Fn()>>>,
    menus: RefCell<Vec<GuiObject>>, menuItems: RefCell<Vec<bool>>,
    windowClass: RefCell<Vec<u16>>, drawingAreaClass: RefCell<Vec<u16>>, applicationClass: RefCell<Vec<u16>>, primera: Cell<bool>,
    userMessage: RefCell<Option<Rc<dyn Fn() -> i32>>>, applicationShell: Cell<GuiObject>, dialogHint: Cell<bool>, numberOfWidgets: Cell<i64>,
    workProcs: RefCell<[Option<WorkProc>; 10]>, numberOfWorkProcs: Cell<i32>, timeOuts: RefCell<[Option<TimeOut>; 10]>, numberOfTimeOuts: Cell<i32>,
}
thread_local!(static E: Estado = Estado {
    quit: RefCell::new(None), menus: RefCell::new(vec![nulo(); 1 + MAXIMUM_NUMBER_OF_MENUS]), menuItems: RefCell::new(vec![false; 1 + MAXIMUM_MENU_ITEM_ID]),
    windowClass: RefCell::new(vec![0]), drawingAreaClass: RefCell::new(vec![0]), applicationClass: RefCell::new(vec![0]), primera: Cell::new(true),
    userMessage: RefCell::new(None), applicationShell: Cell::new(nulo()), dialogHint: Cell::new(false), numberOfWidgets: Cell::new(0),
    workProcs: RefCell::new(Default::default()), numberOfWorkProcs: Cell::new(0), timeOuts: RefCell::new(Default::default()), numberOfTimeOuts: Cell::new(0),
});

pub fn Gui_setQuitApplicationCallback(f: impl Fn() + 'static) { E.with(|e| *e.quit.borrow_mut() = Some(Rc::new(f))) }
pub fn Gui_runQuitApplicationCallback() { if let Some(f) = E.with(|e| e.quit.borrow().clone()) { f() } }

pub fn XMapRaised(window: HWND) { unsafe { ShowWindow(window, SW_SHOW); SetForegroundWindow(window); } }
pub fn WidthOfScreen() -> i32 { unsafe { GetSystemMetrics(SM_CXMAXIMIZED) } }
pub fn HeightOfScreen() -> i32 { unsafe { GetSystemMetrics(SM_CYMAXIMIZED) } }

pub fn _Gui_callCallbacks(w: GuiObject, cual: fn(&Motiff) -> &XtCallbackList, call: XtPointer) {
    for i in 0..MAXNUM_CALLBACKS {
        let p = cual(&w.motiff)[i];
        if let Some(proc) = p.proc { proc(w, p.closure.0, call) }
    }
}
fn valueChanged(m: &Motiff) -> &XtCallbackList { &m.valueChangedCallbacks }
fn drag(m: &Motiff) -> &XtCallbackList { &m.dragCallbacks }
pub(crate) fn _GuiWin_getDrawingAreaClassName() -> Vec<u16> { E.with(|e| e.drawingAreaClass.borrow().clone()) }
fn theWindowClassName() -> Vec<u16> { E.with(|e| e.windowClass.borrow().clone()) }
pub fn Gui_getNumberOfMotifWidgets() -> i64 { E.with(|e| e.numberOfWidgets.get()) }

fn cb_scroll(scrollBar: GuiObject, closure: XtPointer, _call: XtPointer) {
    let scrolledWindow = GuiObject::de(closure);
    let mut workWindow = scrolledWindow.motiff.scrolledWindow.workWindow;
    let horizontal = scrolledWindow.motiff.scrolledWindow.horizontalBar == scrollBar;
    if workWindow.nulo() { return; }
    let clip = scrolledWindow.motiff.scrolledWindow.clipWindow;
    let previousShift = if horizontal { clip.x - workWindow.x } else { clip.y - workWindow.y };
    let newShift = scrollBar.value as i32;
    let distance = previousShift - newShift;
    if horizontal { workWindow.x += distance } else { workWindow.y += distance }
    Native_move(workWindow);
    unsafe { GdiFlush(); } // al arrastrar
}

fn Native_titleWidth(me: GuiObject) -> i32 {
    if !me.parent.window.is_null() {
        unsafe {
            let dc = GetDC(me.parent.window);
            let mut size = SIZE { cx: 0, cy: 0 };
            SelectObject(dc, theWinGuiNormalLabelFont()); // possible BUG
            let nameW = w(&me.name);
            GetTextExtentPoint32W(dc, nameW.as_ptr(), nameW.len() as i32 - 1, &mut size);
            ReleaseDC(me.parent.window, dc);
            size.cx
        }
    } else { 7 * me.name.chars().count() as i32 }
}
fn NativeLabel_preferredWidth(me: GuiObject) -> i32 { Native_titleWidth(me) + 10 }
fn NativeButton_preferredWidth(me: GuiObject) -> i32 { (Native_titleWidth(me) + 10).max(41) }
fn NativeToggleButton_preferredWidth(me: GuiObject) -> i32 { Native_titleWidth(me) + 25 }
fn NativeButton_preferredHeight(_me: GuiObject) -> i32 { 22 }

pub(crate) fn _Gui_initializeWidget(widgetClass: u32, mut parent: GuiObject, name: &str) -> GuiObject {
    let mut me = GuiObject::nuevo(structGuiObject::default());
    me.magicNumber = 15111959;
    E.with(|e| e.numberOfWidgets.set(e.numberOfWidgets.get() + 1));
    me.widgetClass = widgetClass;
    me.parent = parent;
    me.inMenu = parent.si() && parent.es(xmPulldownMenu);
    me.name = name.into();
    if parent.nulo() {
    } else if parent.firstChild.nulo() {
        parent.firstChild = me;
    } else {
        let mut lastChild = parent.firstChild;
        while lastChild.nextSibling.si() { lastChild = lastChild.nextSibling }
        lastChild.nextSibling = me;
        me.previousSibling = lastChild;
    }
    me.shell = if me.es(xmShell) { me } else if parent.si() { parent.shell } else { nulo() };
    // El resto es de posiciones y tamaños, que en un menú no importan.
    if me.inMenu { return me; }
    let mut pon = { let mut me = me; move |x, y, width, height| { me.x = x; me.y = y; me.width = width; me.height = height } };
    match widgetClass {
        xmDrawingArea => pon(2, 2, 100, 100),
        xmShell => { pon(20, 3, 30, 50); me.deleteResponse = XmDESTROY }
        xmText => pon(2, 2, 102, Gui_TEXTFIELD_HEIGHT),
        xmPushButton => pon(2, 2, NativeButton_preferredWidth(me), Gui_PUSHBUTTON_HEIGHT),
        xmLabel => pon(2, 2, NativeLabel_preferredWidth(me), Gui_LABEL_HEIGHT),
        xmCascadeButton => {
            if parent.rowColumnType == XmMENU_BAR {
                pon(2, 2, NativeButton_preferredWidth(me), NativeButton_preferredHeight(me) + 4) // BUG: menu bar should be large enough
            } else { me.motiff.inBar = true }
        }
        xmToggleButton => pon(2, 2, NativeToggleButton_preferredWidth(me), Gui_CHECKBUTTON_HEIGHT),
        xmSeparator => pon(0, 0, parent.width, 10),
        xmScrollBar => pon(0, 0, 16, 100),
        xmMenuBar => pon(0, 0, 10, 10),
        xmRowColumn => { pon(0, 0, 10, 10); me.orientation = XmVERTICAL }
        xmScale => pon(0, 0, 300, 25),
        // Dentro de otra cosa que una ventana, la altura no se copia: crece con los hijos.
        xmForm => pon(0, 0, parent.width, if parent.es(xmShell) { parent.height } else { 10 }),
        _ => { let (a, b) = if parent.si() { (parent.width, parent.height) } else { (0, 0) }; pon(0, 0, a, b) }
    }
    if parent.si() {
        match parent.widgetClass {
            xmFrame => { me.x = 1; me.y = 1; me.width = parent.width - 2; me.height = parent.height - 2 }
            xmScrolledWindow => {
                me.x = 1; me.y = 1;
                me.width = parent.width - 17; // exact fit: scroll bar (16) plus border (1)
                me.height = parent.height - 17;
                if me.es(xmText) { me.width = 3000; me.height = 30000 }
            }
            _ => (),
        }
    }
    if me.width < 0 { me.width = 0 }
    if me.height < 0 { me.height = 0 }
    if me.es(xmBulletinBoard | xmForm) && parent.es(xmShell) {
        me.leftAttachment = XmATTACH_FORM; me.rightAttachment = XmATTACH_FORM; me.topAttachment = XmATTACH_FORM; me.bottomAttachment = XmATTACH_FORM;
    }
    if me.es(xmCascadeButton) && name == "Help" { me.rightAttachment = XmATTACH_FORM }
    // El primer hijo que no es una de las tres piezas propias es la ventana de trabajo.
    if parent.si() && parent.es(xmScrolledWindow) && !me.es(xmScrollBar) && parent.motiff.scrolledWindow.clipWindow.si() {
        parent.motiff.scrolledWindow.workWindow = me;
    }
    me
}

pub(crate) fn _GuiNativeControl_check(me: GuiObject, value: bool) { unsafe { SendMessageW(me.window, BM_SETCHECK, if value { BST_CHECKED } else { BST_UNCHECKED } as usize, 0); } }
pub(crate) fn _GuiNativeControl_getCheck(me: GuiObject) -> bool { unsafe { SendMessageW(me.window, BM_GETSTATE, 0, 0) as u32 & 3 == BST_CHECKED } }
pub(crate) fn _GuiNativeControl_destroy(me: GuiObject) { unsafe { DestroyWindow(me.window); } }
pub(crate) fn _GuiNativeControl_show(me: GuiObject) { unsafe { ShowWindow(me.window, SW_SHOW); } }
pub(crate) fn _GuiNativeControl_hide(me: GuiObject) { unsafe { ShowWindow(me.window, SW_HIDE); } }
pub(crate) fn _GuiNativeControl_setSensitive(me: GuiObject) { unsafe { EnableWindow(me.window, !me.insensitive as i32); } }
pub(crate) fn SetWindowFont(window: HWND, font: HFONT) { unsafe { SendMessageW(window, WM_SETFONT, font as usize, 0); } }
/// En la fuente hay un búfer de 300 letras: con títulos más largos se escribe fuera de él.
pub fn _GuiWin_expandAmpersands(title: &str) -> String { title.replace('&', "&&") }
pub(crate) fn _GuiNativeControl_setTitle(me: GuiObject) {
    unsafe {
        let dc = GetDC(me.window);
        SelectObject(dc, GetStockObject(NULL_PEN));
        SelectObject(dc, theWinGuiBackgroundBrush());
        Rectangle(dc, 0, 0, me.width, me.height);
        ReleaseDC(me.window, dc);
        SetWindowTextW(me.window, w(&_GuiWin_expandAmpersands(&me.name)).as_ptr());
    }
}
fn _XmScrollBar_check(me: GuiObject) -> bool {
    let (min, max, value, slider) = (me.minimum, me.maximum, me.value, me.sliderSize);
    let aviso = if max < min { format!("maximum ({max}) less than minimum ({min}).") }
        else if slider > max - min { format!("slider size ({slider}) greater than maximum ({max}) minus minimum ({min}).") }
        else if value < min { format!("value ({value}) less than minimum ({min}).") }
        else if value > max - slider { format!("value ({value}) greater than maximum ({max}) minus slider size ({slider}).") }
        else { return true };
    Melder_warning(&format!("XmScrollBar: {aviso}"));
    false
}
fn NativeScrollBar_set(me: GuiObject) {
    if !_XmScrollBar_check(me) { return; }
    let mut i = SCROLLINFO { cbSize: size_of::<SCROLLINFO>() as u32, fMask: SIF_RANGE | SIF_PAGE | SIF_POS | SIF_DISABLENOSCROLL, nMin: 0, nMax: 0, nPage: 1, nPos: 0, nTrackPos: 0 };
    if me.maximum != me.minimum + me.sliderSize {
        i.nMax = 32767;
        i.nPage = ((32767.0 * me.sliderSize as f64) / (me.maximum - me.minimum) as f64) as u32;
        i.nPos = (((32767.0 - i.nPage as f64) * (me.value - me.minimum) as f64) / (me.maximum - me.minimum - me.sliderSize) as f64) as i32;
    }
    if !me.window.is_null() { unsafe { SetScrollInfo(me.window, SB_CTL, &i, 1); } }
}
fn NativeMenuItem_delete(me: GuiObject) { unsafe { RemoveMenu(me.nat.handle, me.nat.id as u32, MF_BYCOMMAND); } }
fn NativeMenuItem_getPosition(me: GuiObject) -> u32 {
    let mut position = 0;
    let mut sibling = me.parent.firstChild;
    while sibling.si() && sibling != me {
        if sibling.managed && !sibling.es(xmPulldownMenu) { position += 1 }
        sibling = sibling.nextSibling;
    }
    position
}
fn NativeMenuItem_check(me: GuiObject, value: bool) {
    if !me.managed { return; }
    unsafe { CheckMenuItem(me.nat.handle, me.nat.id as u32, MF_BYCOMMAND | if value { MF_CHECKED } else { MF_UNCHECKED }); }
}
fn gris(me: GuiObject) -> MENU_ITEM_FLAGS { if me.insensitive { MF_GRAYED } else { MF_ENABLED } }
fn NativeMenuItem_setSensitive(me: GuiObject) {
    // En un menú, el id de un submenú es su número (1..4000); en la barra, EnableMenuItem lo encuentra por él.
    let handle = if me.widgetClass == xmPulldownMenu { me.parent.nat.handle } else { me.nat.handle };
    unsafe { EnableMenuItem(handle, me.nat.id as u32, MF_BYCOMMAND | gris(me)); }
}

/// CreateWindowEx con el widget en GWLP_USERDATA, y con la posición y el tamaño del widget.
pub(crate) fn crea_ventana(mut me: GuiObject, exStyle: u32, class: &[u16], title: &str, style: u32, menu: usize) {
    let window = unsafe { CreateWindowExW(exStyle, class.as_ptr(), w(title).as_ptr(), style, me.x, me.y, me.width, me.height, me.parent.window, menu as HMENU, theGui().instance, null()) };
    me.window = window;
    unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, me.p() as isize); }
}
fn nuevo_menu(mut me: GuiObject) {
    // Si los 4000 están ocupados, en C++ se escribe el 4001, fuera de la tabla.
    let id = E.with(|e| { let mut m = e.menus.borrow_mut(); let id = m[1..].iter().position(|x| x.nulo()).map_or(MAXIMUM_NUMBER_OF_MENUS + 1, |i| i + 1); if id < m.len() { m[id] = me } id });
    me.nat.id = id;
}
fn _GuiNativizeWidget(mut me: GuiObject) {
    if me.nativized { return; }
    let mut parent = me.parent;
    if me.inMenu {
        if me.es(xmPulldownMenu) {
            nuevo_menu(me);
            me.nat.handle = unsafe { CreatePopupMenu() };
        } else {
            me.nat.handle = parent.nat.handle;
            // Un número único en todo el programa, mayor que los de los menús, que llega en WM_COMMAND.
            let id = E.with(|e| { let mut m = e.menuItems.borrow_mut(); let id = (MINIMUM_MENU_ITEM_ID..=MAXIMUM_MENU_ITEM_ID).find(|i| !m[*i]).unwrap_or(MAXIMUM_MENU_ITEM_ID + 1); if id < m.len() { m[id] = true } id });
            me.nat.id = id;
        }
    } else {
        let hija = move |title: &str, style: u32| crea_ventana(me, 0, &theWindowClassName(), title, WS_CHILD | style, 0);
        match me.widgetClass {
            xmBulletinBoard => hija("bulletinBoard", WS_BORDER | WS_CLIPSIBLINGS),
            xmForm => hija("form", WS_CLIPSIBLINGS),
            xmRowColumn => hija("rowColumn", WS_CLIPSIBLINGS),
            xmMenuBar => {
                let mut shell = me.shell;
                if !shell.motiff.shell.isDialog && shell.nat.menuBar.nulo() && parent.widgetClass != xmRowColumn {
                    unsafe { let bar = CreateMenu(); SetMenu(shell.window, bar); me.nat.handle = bar }
                    shell.nat.menuBar = me; // does this have to be?
                } else {
                    me.widgetClass = xmRowColumn; // !!!!!!!!!!!!!
                    me.orientation = XmHORIZONTAL;
                    me.rowColumnType = XmMENU_BAR;
                    hija("rowColumn", 0);
                }
            }
            xmPulldownMenu => {
                nuevo_menu(me);
                if parent.es(xmMenuBar) {
                    me.nat.handle = unsafe { CreatePopupMenu() };
                    // Delante del menú Help, si lo hay; si no, al final.
                    let mut beforeID = u32::MAX;
                    let mut menu = parent.firstChild;
                    while menu.si() {
                        if menu.es(xmPulldownMenu) && menu.name == "Help" && menu != me { beforeID = menu.nat.id as u32; break; }
                        menu = menu.nextSibling;
                    }
                    let mut name = w(&me.name);
                    unsafe {
                        let mut info: MENUITEMINFOW = std::mem::zeroed();
                        info.cbSize = size_of::<MENUITEMINFOW>() as u32;
                        info.fMask = MIIM_TYPE | MIIM_SUBMENU | MIIM_ID;
                        info.fType = MFT_STRING | if me.name == "Help" { MFT_RIGHTJUSTIFY } else { 0 };
                        info.dwTypeData = name.as_mut_ptr();
                        info.hSubMenu = me.nat.handle;
                        info.wID = me.nat.id as u32;
                        InsertMenuItemW(parent.nat.handle, beforeID, 0, &info);
                        DrawMenuBar(me.shell.window);
                    }
                } else if parent.es(xmRowColumn) && parent.rowColumnType == XmMENU_BAR {
                    me.nat.handle = unsafe { CreatePopupMenu() };
                }
            }
            xmCascadeButton => {
                if me.motiff.inBar {
                    me.nat.handle = parent.nat.handle; // TODO: superfluous?
                } else {
                    crea_ventana(me, 0, &w("button"), &_GuiWin_expandAmpersands(&me.name), WS_CHILD | BS_PUSHBUTTON as u32 | WS_CLIPSIBLINGS, 1);
                    SetWindowFont(me.window, theWinGuiNormalLabelFont());
                }
            }
            xmScale => {
                crea_ventana(me, 0, &w("msctls_progress32"), &_GuiWin_expandAmpersands(&me.name), WS_CHILD | WS_CLIPSIBLINGS, 1);
                unsafe { SendMessageW(me.window, PBM_SETRANGE, 0, (10000u32 << 16) as isize); }
            }
            xmScrollBar => {
                crea_ventana(me, 0, &w("scrollbar"), &me.name, WS_CHILD | if me.name == "verticalScrollBar" { SBS_VERT } else { SBS_HORZ } as u32 | WS_CLIPSIBLINGS, 1);
                NativeScrollBar_set(me);
                me.minimum = 0;
                me.maximum = 100;
                me.value = 0;
                me.sliderSize = 100;
            }
            // La llenan tres hijos: las dos barras y la ventana de recorte. El primero que se cree después es la ventana de
            // trabajo, que puede ser mayor que la de recorte.
            xmScrolledWindow => {
                hija("scrolledWindow", WS_CLIPSIBLINGS);
                let horizontal = XmCreateScrollBar(me, "horizontalScrollBar");
                me.motiff.scrolledWindow.horizontalBar = horizontal;
                let vertical = XmCreateScrollBar(me, "verticalScrollBar");
                me.motiff.scrolledWindow.verticalBar = vertical;
                XtVaSetValues(horizontal, &[XmNorientation(XmHORIZONTAL), XmNleftAttachment(XmATTACH_FORM), XmNbottomAttachment(XmATTACH_FORM), XmNrightAttachment(XmATTACH_FORM), XmNrightOffset(15), XmNheight(16),
                    XmNminimum(0), XmNmaximum(100), XmNsliderSize(100), XmNincrement(CELL_HEIGHT), XmNpageIncrement(101 - CELL_HEIGHT)]);
                XtVaSetValues(vertical, &[XmNorientation(XmVERTICAL), XmNtopAttachment(XmATTACH_FORM), XmNrightAttachment(XmATTACH_FORM), XmNbottomAttachment(XmATTACH_FORM), XmNbottomOffset(15), XmNwidth(16),
                    XmNminimum(0), XmNmaximum(100), XmNsliderSize(100), XmNincrement(CELL_HEIGHT), XmNpageIncrement(101 - CELL_HEIGHT)]);
                let clip = XmCreateBulletinBoard(me, "clipWindow");
                me.motiff.scrolledWindow.clipWindow = clip;
                XtVaSetValues(clip, &[XmNleftAttachment(XmATTACH_FORM), XmNleftOffset(1), XmNrightAttachment(XmATTACH_FORM), XmNrightOffset(16),
                    XmNtopAttachment(XmATTACH_FORM), XmNtopOffset(1), XmNbottomAttachment(XmATTACH_FORM), XmNbottomOffset(16)]);
                for bar in [vertical, horizontal] { for k in [Llamada::XmNvalueChangedCallback, Llamada::XmNdragCallback] { XtAddCallback(bar, k, cb_scroll, me.p()) } }
            }
            xmShell => {
                let hint = E.with(|e| e.dialogHint.get());
                // La clase de la aplicación, solo para la primera ventana.
                let className = E.with(|e| if e.primera.replace(false) { e.applicationClass.borrow().clone() } else { e.windowClass.borrow().clone() });
                unsafe {
                    me.window = CreateWindowExW(if hint { WS_EX_DLGMODALFRAME } else { 0 }, className.as_ptr(), className.as_ptr(), if hint { WS_CAPTION | WS_SYSMENU } else { WS_OVERLAPPEDWINDOW },
                        CW_USEDEFAULT, 0, CW_USEDEFAULT, 0, if parent.si() { parent.window } else { null_mut() }, null_mut(), theGui().instance, null());
                    SetWindowLongPtrW(me.window, GWLP_USERDATA, me.p() as isize);
                }
                me.motiff.shell.isDialog = hint;
            }
            xmDrawingArea | xmList | xmLabel | xmPushButton | xmText | xmToggleButton => panic!("Should be implemented in its own Gui file."),
            _ => (),
        }
    }
    let _ = &mut parent;
    me.nativized = true;
}
fn createWidget(widgetClass: u32, parent: GuiObject, name: &str) -> GuiObject {
    let me = _Gui_initializeWidget(widgetClass, parent, name);
    _GuiNativizeWidget(me);
    me
}
/// _Gui_invalidateWidget, _Gui_validateWidget y _motif_update no hacen nada en Windows.
/// Realiza en la pantalla la posición y el tamaño que ya tiene el widget.
fn Native_move(mut me: GuiObject) {
    if me.window.is_null() { return; } // ignore menu items
    if me.es(xmShell) {
        me.nat.duringMoveWindow = true;
        let caption = unsafe { GetSystemMetrics(SM_CYCAPTION) };
        let menu = if !me.motiff.shell.isDialog && me.nat.menuBar.si() { unsafe { GetSystemMetrics(SM_CYMENU) } } else { 0 };
        unsafe { MoveWindow(me.window, me.x, me.y, me.width + 2 * MARCO, me.height + 2 * MARCO + caption + menu, 1); }
    } else { unsafe { MoveWindow(me.window, me.x, me.y, me.width, me.height, 1); } }
}
/// Lo que se mueve y crece un hijo cuando su padre crece dw y dh: (cdx, cdy, cdw, cdh).
fn arrastre(me: GuiObject, child: GuiObject, dw: i32, dh: i32) -> (i32, i32, i32, i32) {
    let (mut cdx, mut cdy, mut cdw, mut cdh) = (0, 0, 0, 0);
    if child.rightAttachment == XmATTACH_FORM { if child.leftAttachment == XmATTACH_FORM { cdw = dw } else { cdx = dw } }
    if child.leftAttachment == XmATTACH_POSITION && child.rightAttachment == XmATTACH_POSITION {
        let (a, b) = (posicion(me.width, child.leftPosition), posicion(me.width, child.rightPosition));
        cdx = a - child.x; cdw = (b - a) - child.width;
    }
    if child.bottomAttachment == XmATTACH_FORM { if child.topAttachment == XmATTACH_FORM { cdh = dh } else { cdy = dh } }
    if child.topAttachment == XmATTACH_POSITION && child.bottomAttachment == XmATTACH_POSITION {
        let (a, b) = (posicion(me.height, child.topPosition), posicion(me.height, child.bottomPosition));
        cdy = a - child.y; cdh = (b - a) - child.height;
    }
    (cdx, cdy, cdw, cdh)
}
fn posicion(todo: i32, tanto: i32) -> i32 { (todo as f64 * (tanto as f64 / 100.0)) as i32 }
/// La ventana entera ha cambiado de tamaño porque la ha estirado el usuario.
fn shellResizeWidget(me: GuiObject, dw: i32, dh: i32) {
    if !me.window.is_null() && !me.es(xmShell) {
        unsafe { MoveWindow(me.window, me.x, me.y, me.width, me.height, 1); }
        if me.es(xmDrawingArea) { _GuiWinDrawingArea_shellResize(me) }
    }
    let mut child = me.firstChild;
    while child.si() {
        if !child.es(xmShell) {
            let (cdx, cdy, cdw, cdh) = arrastre(me, child, dw, dh);
            child.x += cdx; child.y += cdy; child.width += cdw; child.height += cdh;
            shellResizeWidget(child, cdw, cdh);
        }
        child = child.nextSibling;
    }
    if me.es(xmScrolledWindow) { _Gui_manageScrolledWindow(me) }
}
fn resizeWidget(me: GuiObject, dw: i32, dh: i32) {
    if !me.window.is_null() && !me.es(xmShell) {
        unsafe { MoveWindow(me.window, me.x, me.y, me.width, me.height, 1); }
        if me.es(xmDrawingArea) { _GuiWinDrawingArea_shellResize(me) }
    }
    if me.es(xmForm | xmScrolledWindow) {
        let mut child = me.firstChild;
        while child.si() {
            if child.widgetClass != xmShell {
                let (cdx, cdy, cdw, cdh) = arrastre(me, child, dw, dh);
                if cdx != 0 || cdy != 0 { child.x += cdx; child.y += cdy; Native_move(child) }
                if cdw != 0 || cdh != 0 { child.width += cdw; child.height += cdh; resizeWidget(child, cdw, cdh) }
            }
            child = child.nextSibling;
        }
    }
    if me.es(xmShell) {
        let mut child = me.firstChild;
        while child.si() {
            if child.es(xmForm | xmScrolledWindow) { child.width += dw; child.height += dh; resizeWidget(child, dw, dh) }
            child = child.nextSibling;
        }
    }
}
/// _motif_setValues: primero se apuntan todos los valores y luego se mueve, se estira y se ajusta la barra.
pub fn XtVaSetValues(mut me: GuiObject, args: &[Arg]) {
    let (mut mover, mut resize, mut attach, mut scrollset) = (false, false, false, false);
    let (oldWidth, oldHeight) = (me.width, me.height);
    for arg in args {
        match *arg {
            XmNautoUnmanage(v) => me.autoUnmanage = v,
            XmNbottomAttachment(v) => { me.bottomAttachment = v; attach = true }
            XmNbottomOffset(v) => { me.bottomOffset = v; attach = true }
            XmNbottomPosition(v) => { me.bottomPosition = v; attach = true }
            XmNcolumns(v) => { me.width = v * 9 + 4; resize = true }
            XmNdeleteResponse(v) => me.deleteResponse = v,
            XmNdialogStyle(v) => { me.dialogStyle = v; let mut s = me.shell; s.dialogStyle = v }
            XmNdialogTitle(t) => unsafe { SetWindowTextW(me.shell.window, w(t).as_ptr()); },
            XmNheight(v) => {
                me.height = v;
                if me.es(xmShell) {
                    let m = |i| unsafe { GetSystemMetrics(i) };
                    let maximumHeight = m(SM_CYMAXIMIZED) - m(SM_CYCAPTION) - m(SM_CYSIZEFRAME) - m(SM_CYMENU) - 15;
                    if me.height > maximumHeight { me.height = maximumHeight }
                }
                resize = true;
            }
            XmNhorizontalScrollBar(v) => {
                XtDestroyWidget(me.motiff.scrolledWindow.horizontalBar);
                me.motiff.scrolledWindow.horizontalBar = v;
                XtVaSetValues(v, &[XmNorientation(XmHORIZONTAL), XmNleftAttachment(XmATTACH_FORM), XmNbottomAttachment(XmATTACH_FORM), XmNrightAttachment(XmATTACH_FORM), XmNrightOffset(15), XmNheight(16)]);
            }
            XmNincrement(v) => me.increment = v as i64,
            XmNlabelString(t) => {
                me.name = t.into();
                if me.inMenu { _GuiWinMenuItem_setText(me) }
                else if me.es(xmCascadeButton) && me.motiff.inBar { /* BUG: menu title change not implemented */ }
                else { _GuiNativeControl_setTitle(me) }
            }
            XmNleftAttachment(v) => { me.leftAttachment = v; attach = true }
            XmNleftOffset(v) => { me.leftOffset = v; attach = true }
            XmNleftPosition(v) => { me.leftPosition = v; attach = true }
            XmNmaximum(v) => { me.maximum = v as i64; if me.es(xmScrollBar) { scrollset = true } }
            XmNmenuHelpWidget(_) => (),
            XmNminimum(v) => { me.minimum = v as i64; if me.es(xmScrollBar) { scrollset = true } }
            XmNorientation(v) => me.orientation = v,
            XmNpageIncrement(v) => me.pageIncrement = v as i64,
            XmNradioBehavior(v) => me.radioBehavior = v,
            XmNrightAttachment(v) => { me.rightAttachment = v; attach = true }
            XmNrightOffset(v) => { me.rightOffset = v; attach = true }
            XmNrightPosition(v) => { me.rightPosition = v; attach = true }
            XmNrowColumnType(v) => me.rowColumnType = v,
            XmNrows(_) | XmNscrollingPolicy(_) | XmNspacing(_) => (),
            XmNscaleHeight(v) => { me.height = v; resize = true }
            XmNscaleWidth(v) => { me.width = v; resize = true }
            XmNsliderSize(v) => { me.sliderSize = v as i64; scrollset = true }
            XmNsubMenuId(mut v) => { me.subMenuId = v; v.popUpButton = me }
            XmNtitle(t) => unsafe { SetWindowTextW(me.window, w(t).as_ptr()); },
            XmNtitleString(t) => me.name = t.into(),
            XmNtopAttachment(v) => { me.topAttachment = v; attach = true }
            XmNtopOffset(v) => { me.topOffset = v; attach = true }
            XmNtopPosition(v) => { me.topPosition = v; attach = true }
            XmNuserData(v) => me.userData = v,
            XmNvalue(v) => {
                me.value = v as i64;
                if me.es(xmScrollBar) { scrollset = true }
                else if me.es(xmScale) { unsafe { SendMessageW(me.window, PBM_SETPOS, v as usize, 0); } }
            }
            XmNverticalScrollBar(v) => {
                XtDestroyWidget(me.motiff.scrolledWindow.verticalBar);
                me.motiff.scrolledWindow.verticalBar = v;
                XtVaSetValues(v, &[XmNorientation(XmVERTICAL), XmNtopAttachment(XmATTACH_FORM), XmNrightAttachment(XmATTACH_FORM), XmNbottomAttachment(XmATTACH_FORM), XmNbottomOffset(15), XmNwidth(16)]);
            }
            XmNwidth(v) => { me.width = v; resize = true }
            XmNx(v) => { me.x = v; mover = true }
            XmNy(v) => { me.y = v; mover = true }
        }
    }
    if attach {
        let parent = me.parent;
        assert!(parent.es(xmForm | xmScrolledWindow));
        if me.leftAttachment == XmATTACH_FORM {
            me.x = me.leftOffset; mover = true;
            if me.rightAttachment == XmATTACH_FORM { me.width = parent.width - me.leftOffset - me.rightOffset; resize = true }
        } else if me.rightAttachment == XmATTACH_FORM { me.x = parent.width - me.width - me.rightOffset; mover = true }
        if me.leftAttachment == XmATTACH_POSITION && me.rightAttachment == XmATTACH_POSITION {
            me.x = posicion(parent.width, me.leftPosition);
            me.width = posicion(parent.width, me.rightPosition) - me.x;
            resize = true;
        }
        if me.topAttachment == XmATTACH_FORM {
            me.y = me.topOffset; mover = true;
            if me.bottomAttachment == XmATTACH_FORM { me.height = parent.height - me.topOffset - me.bottomOffset; resize = true }
        } else if me.bottomAttachment == XmATTACH_FORM { me.y = parent.height - me.height - me.bottomOffset; mover = true }
        if me.topAttachment == XmATTACH_POSITION && me.bottomAttachment == XmATTACH_POSITION {
            me.y = posicion(parent.height, me.topPosition);
            me.height = posicion(parent.height, me.bottomPosition) - me.y;
            resize = true;
        }
    }
    if mover { Native_move(me) }
    if resize { resizeWidget(me, me.width - oldWidth, me.height - oldHeight) }
    if scrollset { NativeScrollBar_set(me) }
}
pub(crate) fn _Gui_manageScrolledWindow(me: GuiObject) {
    let s = &me.motiff.scrolledWindow;
    let (clipWindow, mut workWindow, horzBar, vertBar) = (s.clipWindow, s.workWindow, s.horizontalBar, s.verticalBar);
    if clipWindow.nulo() || horzBar.nulo() || vertBar.nulo() { return; } // apparently during destruction of scrolled window
    // Automática es la barra cuya primera llamada es cb_scroll, la única que lleva como cierre a la propia ventana.
    let automatic = |bar: GuiObject| bar.motiff.valueChangedCallbacks[0].closure.0 == me.p();
    let sinTrabajo = workWindow.nulo() || !workWindow.managed;
    for (horizontal, bar) in [(true, horzBar), (false, vertBar)] {
        if !automatic(bar) { continue; }
        if sinTrabajo { XtVaSetValues(bar, &[XmNmaximum(100), XmNsliderSize(100), XmNvalue(0), XmNpageIncrement(1)]); continue; }
        let (maximum, clip) = if horizontal { (workWindow.width.max(10), clipWindow.width) } else { (workWindow.height.max(10), clipWindow.height) };
        let sliderSize = maximum.min(clip);
        let mut value = bar.value as i32;
        if value > maximum - sliderSize {
            // La ventana de trabajo baja para llenar el hueco.
            value = maximum - sliderSize;
            let sube = bar.value as i32 - value;
            if horizontal { workWindow.x += sube } else { workWindow.y += sube }
            Native_move(workWindow);
        }
        XtVaSetValues(bar, &[XmNmaximum(maximum), XmNsliderSize(sliderSize), XmNvalue(value), XmNpageIncrement(clip - (CELL_HEIGHT - 1))]);
    }
}
fn _motif_manage(mut me: GuiObject) {
    let (mut x, mut y, mut width, mut height) = (2, 2, 0, 0);
    let mut child = me.firstChild;
    while child.si() {
        if child.managed && !child.es(xmShell) {
            if me.es(xmRowColumn) {
                if x > child.x { child.x = x }
                if y > child.y { child.y = y }
                x = child.x; y = child.y;
                if me.orientation != XmHORIZONTAL { y += child.height + 1 } else { x += child.width + 3 }
            }
            width = width.max(child.x + child.width);
            height = height.max(child.y + child.height);
            let (dw, dh) = if me.es(xmShell | xmForm | xmBulletinBoard) { ((width - me.width).max(0), (height - me.height).max(0)) }
                else if me.es(xmRowColumn) { (width - me.width + 2, height - me.height + 2) }
                else { (width - me.width, height - me.height) };
            me.width += dw;
            me.height += dh;
            if me.es(xmRowColumn) { Native_move(child) } // now that I have grown, there is room for my child to move
        }
        child = child.nextSibling;
    }
    Native_move(me);
    if !me.es(xmShell) && me.parent.es(xmScrolledWindow) { _Gui_manageScrolledWindow(me.parent) }
}

pub fn XtAddCallback(mut me: GuiObject, kind: Llamada, proc: XtCallbackProc, closure: XtPointer) {
    let pareja = Pareja { proc: Some(proc), closure: XtPointerNulo(closure) };
    match kind {
        Llamada::XmNactivateCallback => { me.activate = pareja; return }
        Llamada::XmNdestroyCallback => { me.destroy = pareja; return }
        _ => (),
    }
    assert!(me.es(xmScrollBar) || kind == Llamada::XmNvalueChangedCallback && me.es(xmToggleButton));
    let m = &mut me.motiff;
    let l = if kind == Llamada::XmNdragCallback { &mut m.dragCallbacks } else { &mut m.valueChangedCallbacks };
    *l.iter_mut().find(|p| p.proc.is_none()).expect("too many callbacks") = pareja;
}
pub fn XtAddWorkProc(workProc: impl Fn() -> bool + 'static) -> usize {
    E.with(|e| {
        let i = (1..10).find(|i| e.workProcs.borrow()[*i].is_none()).expect("too many work procs");
        e.workProcs.borrow_mut()[i] = Some(Rc::new(workProc));
        e.numberOfWorkProcs.set(e.numberOfWorkProcs.get() + 1);
        i
    })
}
/// Quitarlo dos veces descuadra la cuenta, como en C++.
pub fn XtRemoveWorkProc(id: usize) { E.with(|e| { let _viejo = e.workProcs.borrow_mut()[id].take(); e.numberOfWorkProcs.set(e.numberOfWorkProcs.get() - 1) }) }
/// `interval` en segundos.
pub fn XtAddTimeOut(interval: f64, proc: impl Fn(usize) + 'static) -> usize {
    E.with(|e| {
        let i = (1..10).find(|i| e.timeOuts.borrow()[*i].is_none()).expect("too many time outs");
        e.timeOuts.borrow_mut()[i] = Some(TimeOut { proc: Rc::new(proc), start: Melder_clock(), interval });
        e.numberOfTimeOuts.set(e.numberOfTimeOuts.get() + 1);
        i
    })
}
pub fn XtRemoveTimeOut(id: usize) { E.with(|e| { let _viejo = e.timeOuts.borrow_mut()[id].take(); e.numberOfTimeOuts.set(e.numberOfTimeOuts.get() - 1) }) }
/// Gui_addWorkProc: la función viaja en un mensaje del hilo. Se pierde si llega dentro de un bucle modal, como en C++.
pub fn Gui_addWorkProc(f: impl FnOnce() -> R<()> + 'static) {
    let caja: Box<Box<dyn FnOnce() -> R<()>>> = Box::new(Box::new(f));
    unsafe { PostMessageW(null_mut(), WM_APP_WORK_PROC, 0, Box::into_raw(caja) as isize); }
}

fn libera_numero(me: GuiObject) { if me.nat.id != 0 { E.with(|e| if let Some(x) = e.menuItems.borrow_mut().get_mut(me.nat.id) { *x = false }) } }
pub fn XtDestroyWidget(mut me: GuiObject) {
    if me.magicNumber == 0 { return; } // ya destruido: en C++ sería un acceso a memoria devuelta
    let mut parent = me.parent;
    let mut natWindow = null_mut();
    if !me.window.is_null() { unsafe { SetWindowLongPtrW(me.window, GWLP_USERDATA, 0); } }
    if me.widgetClass == xmShell {
        XtUnmanageChild(me);
        natWindow = me.window;
        me.window = null_mut();
    }
    if me.es(xmForm | xmBulletinBoard) && parent.es(xmShell) && !parent.window.is_null() { XtDestroyWidget(parent); return; }
    let mut subview = me.firstChild;
    while subview.si() { let next = subview.nextSibling; XtDestroyWidget(subview); subview = next }
    if let Some(proc) = me.destroy.proc { proc(me, me.destroy.closure.0, null_mut()) }
    match me.widgetClass {
        xmLabel => _GuiWinLabel_destroy(me),
        xmCascadeButton => if !me.inMenu && !parent.es(xmMenuBar) { _GuiNativeControl_destroy(me) },
        xmScale => _GuiWinScale_destroy(me),
        xmShell => unsafe { DestroyWindow(natWindow); },
        xmList => _GuiWinList_destroy(me),
        xmDrawingArea => _GuiWinDrawingArea_destroy(me),
        xmRowColumn | xmForm | xmBulletinBoard => unsafe { DestroyWindow(me.window); },
        xmText => _GuiWinText_destroy(me),
        xmPushButton => if me.inMenu { libera_numero(me) } else { _GuiWinButton_destroy(me) },
        xmToggleButton => if me.inMenu { libera_numero(me) } else if me.isRadioButton { _GuiWinRadioButton_destroy(me) } else { _GuiWinCheckButton_destroy(me) },
        xmScrollBar => _GuiWinScrollBar_destroy(me),
        xmScrolledWindow => _GuiWinScrolledWindow_destroy(me),
        xmSeparator => if me.inMenu { libera_numero(me) },
        xmPulldownMenu => {
            unsafe {
                if parent.es(xmMenuBar) { RemoveMenu(parent.nat.handle, me.nat.id as u32, MF_BYCOMMAND); }
                DestroyMenu(me.nat.handle);
            }
            E.with(|e| if let Some(m) = e.menus.borrow_mut().get_mut(me.nat.id) { *m = nulo() });
        }
        _ => (),
    }
    me.name = String::new();
    if parent.si() && me == parent.firstChild { parent.firstChild = me.nextSibling }
    let (mut previous, mut next) = (me.previousSibling, me.nextSibling);
    if previous.si() { previous.nextSibling = next }
    if next.si() { next.previousSibling = previous }
    if parent.si() && parent.es(xmScrolledWindow) {
        let s = &mut parent.motiff.scrolledWindow;
        if me == s.workWindow { s.workWindow = nulo(); _Gui_manageScrolledWindow(parent) }
        else if me == s.horizontalBar { s.horizontalBar = nulo() }
        else if me == s.verticalBar { s.verticalBar = nulo() }
        else if me == s.clipWindow { s.clipWindow = nulo() }
    }
    me.magicNumber = 0; // la memoria no se devuelve: véase lib.rs
    E.with(|e| e.numberOfWidgets.set(e.numberOfWidgets.get() - 1));
}
pub fn XtIsManaged(me: GuiObject) -> bool { me.managed }
pub fn XtIsShell(me: GuiObject) -> bool { me.widgetClass == xmShell }
pub fn XtMapWidget(me: GuiObject) { if me.widgetClass == xmShell { unsafe { ShowWindow(me.window, theGui().commandShow); } } }
fn mapWidget(mut me: GuiObject) {
    if me.inMenu {
        let position = NativeMenuItem_getPosition(me);
        if me.widgetClass == xmCascadeButton { me.nat.id = me.subMenuId.nat.handle as usize }
        let flags = match me.widgetClass {
            xmPushButton => MF_STRING | gris(me),
            xmToggleButton => MF_STRING | MF_UNCHECKED | gris(me),
            xmCascadeButton => MF_POPUP | gris(me),
            _ => MF_SEPARATOR,
        };
        if me.es(xmPushButton | xmToggleButton | xmCascadeButton | xmSeparator) { unsafe { InsertMenuW(me.nat.handle, position, flags | MF_BYPOSITION, me.nat.id, w(&_GuiWin_expandAmpersands(&me.name)).as_ptr()); } }
    } else {
        match me.widgetClass {
            xmBulletinBoard | xmDrawingArea | xmScrolledWindow | xmForm | xmRowColumn | xmPushButton | xmToggleButton | xmLabel | xmScale => _GuiNativeControl_show(me),
            xmShell => unsafe { ShowWindow(me.window, theGui().commandShow); },
            xmMenuBar => unsafe { DrawMenuBar(me.shell.window); },
            xmScrollBar => {
                if me.window.is_null() {
                    crea_ventana(me, 0, &w("scrollbar"), &me.name, WS_CHILD | if me.orientation == XmHORIZONTAL { SBS_HORZ } else { SBS_VERT } as u32 | WS_CLIPSIBLINGS, 1);
                    NativeScrollBar_set(me);
                }
                _GuiNativeControl_show(me);
            }
            xmCascadeButton => if !me.parent.es(xmMenuBar) { _GuiNativeControl_show(me) },
            xmText => _GuiWinText_map(me),
            xmList => _GuiWinList_map(me),
            _ => (),
        }
    }
    let mut child = me.firstChild;
    while child.si() { if child.managed { mapWidget(child) } child = child.nextSibling }
}
const GERENTES: u32 = xmRowColumn | xmForm | xmBulletinBoard | xmShell;
pub fn XtManageChild(mut me: GuiObject) {
    if me.managed { return; }
    if me.es(xmScrolledWindow) {
        XtManageChild(me.motiff.scrolledWindow.horizontalBar);
        XtManageChild(me.motiff.scrolledWindow.verticalBar);
    }
    me.managed = true;
    let mut parent = me.parent;
    if !me.es(xmShell) {
        if parent.es(GERENTES) { _motif_manage(parent) }
        if me.es(xmScrolledWindow) { _Gui_manageScrolledWindow(me) }
        if parent.es(xmScrolledWindow) { _Gui_manageScrolledWindow(parent) }
    }
    // Sale en la pantalla si toda la cadena hacia arriba está gestionada; una ventana y su formulario, siempre.
    if parent.si() && parent.es(xmShell) && me.es(xmForm | xmBulletinBoard) {
        parent.managed = true;
        mapWidget(parent);
    } else if me.inMenu {
        mapWidget(me);
    } else {
        let (mut visible, mut widget) = (true, me);
        while widget.si() {
            if !widget.managed && !widget.es(xmPulldownMenu) { visible = false; break; } // un menú se da por mostrado
            if widget.es(xmShell) { break; }
            widget = widget.parent;
        }
        if visible { mapWidget(me) }
    }
    if me.es(xmText | xmList) && parent.es(xmScrolledWindow) { XtManageChild(parent) }
}
pub fn XtManageChildren(children: &[GuiObject]) { for c in children { XtManageChild(*c) } }
pub fn XtSetSensitive(mut me: GuiObject, value: bool) {
    if me.insensitive != value { return; }
    me.insensitive = !value;
    if me.parent.nulo() { return; }
    match me.widgetClass {
        xmPushButton | xmToggleButton => if me.inMenu { NativeMenuItem_setSensitive(me) } else { _GuiNativeControl_setSensitive(me) },
        xmScrollBar | xmLabel => _GuiNativeControl_setSensitive(me),
        xmCascadeButton => {
            if me.inMenu || me.motiff.inBar {
                if me.subMenuId.si() {
                    let mut sub = me.subMenuId;
                    sub.insensitive = me.insensitive;
                    NativeMenuItem_setSensitive(sub);
                    unsafe { DrawMenuBar(me.shell.window); }
                }
            } else { _GuiNativeControl_setSensitive(me) }
        }
        xmPulldownMenu => if me.popUpButton.si() { XtSetSensitive(me.popUpButton, value) },
        _ => (),
    }
}
pub fn XtUnmanageChild(mut me: GuiObject) {
    if !me.managed { return; }
    let parent = me.parent;
    if me.inMenu {
        if !me.es(xmPulldownMenu) { NativeMenuItem_delete(me) }
    } else {
        match me.widgetClass {
            xmShell => {
                _GuiText_handleFocusLoss(me.textFocus);
                unsafe { ShowWindow(me.window, SW_HIDE); }
                let mut hijo = me.firstChild;
                if hijo.si() && hijo.es(xmForm | xmBulletinBoard) { hijo.managed = false }
            }
            xmPushButton | xmToggleButton | xmLabel | xmScrollBar => _GuiNativeControl_hide(me),
            xmCascadeButton => if !parent.es(xmMenuBar) { _GuiNativeControl_hide(me) },
            xmForm | xmBulletinBoard => if parent.es(xmShell) { XtUnmanageChild(parent) },
            xmText => _GuiText_unmanage(me),
            _ => (), // una lista o una zona de dibujo sigue en la pantalla
        }
    }
    me.managed = false;
    if !me.es(xmShell) {
        if parent.es(GERENTES) { _motif_manage(parent) } else if parent.es(xmScrolledWindow) { _Gui_manageScrolledWindow(parent) }
    }
}
pub fn XtUnmanageChildren(children: &[GuiObject]) { for c in children { XtUnmanageChild(*c) } }

/// Pone los nombres de las clases de ventana y dice si ya hay otro Praat abierto.
pub fn GuiWin_initialize1(name: &str) -> HWND {
    let n = PRAAT_WINDOW_CLASS_NUMBER;
    E.with(|e| {
        *e.applicationClass.borrow_mut() = w(&format!("PraatShell{n} {name}"));
        *e.windowClass.borrow_mut() = w(&format!("PraatChildWindow{n} {name}"));
        *e.drawingAreaClass.borrow_mut() = w(&format!("PraatDrawingArea{n} {name}"));
    });
    unsafe { FindWindowW(theWindowClassName().as_ptr(), null()) }
}
pub fn GuiWin_initialize2() {
    for name in [theWindowClassName(), _GuiWin_getDrawingAreaClassName(), E.with(|e| e.applicationClass.borrow().clone())] {
        let c = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32, style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS | CS_OWNDC, // crucial: see GraphicsScreen_init ()
            lpfnWndProc: Some(windowProc), cbClsExtra: 0, cbWndExtra: 0, hInstance: theGui().instance, hIcon: null_mut(), hCursor: unsafe { LoadCursorW(null_mut(), IDC_ARROW) },
            hbrBackground: theWinGuiBackgroundBrush(), lpszMenuName: null(), lpszClassName: name.as_ptr(), hIconSm: null_mut(),
        };
        unsafe { RegisterClassExW(&c); }
    }
    unsafe { InitCommonControls(); EnableMouseInPointer(1); }
}
pub fn GuiApp_setApplicationShell(shell: GuiObject) { E.with(|e| e.applicationShell.set(shell)) }
/// XtVaCreateWidget y, si `managed`, XtVaCreateManagedWidget.
pub fn XtVaCreateWidget(name: &str, widgetClass: u32, parent: GuiObject, args: &[Arg], managed: bool) -> GuiObject {
    let me = createWidget(widgetClass, parent, name);
    XtVaSetValues(me, args);
    if managed { XtManageChild(me) }
    me
}
pub fn XmAddWMProtocolCallback(mut me: GuiObject, callback: XtCallbackProc, closure: XtPointer) { me.motiff.shell.goAway = Pareja { proc: Some(callback), closure: XtPointerNulo(closure) } }
macro_rules! crea { ($($f:ident $c:expr;)*) => { $(pub fn $f(parent: GuiObject, name: &str) -> GuiObject { createWidget($c, parent, name) })* } }
crea! { XmCreateBulletinBoard xmBulletinBoard; XmCreateCascadeButton xmCascadeButton; XmCreateForm xmForm; XmCreateMenuBar xmMenuBar; XmCreatePulldownMenu xmPulldownMenu; XmCreateRowColumn xmRowColumn; XmCreateScale xmScale;
    XmCreateScrollBar xmScrollBar; XmCreateScrolledWindow xmScrolledWindow; XmCreateSeparator xmSeparator; XmCreateShell xmShell; XmCreateToggleButtonGadget xmToggleButton; }
pub fn XmCreateDialogShell(parent: GuiObject, name: &str) -> GuiObject {
    E.with(|e| e.dialogHint.set(true));
    let shell = XmCreateShell(parent, name);
    E.with(|e| e.dialogHint.set(false));
    shell
}
pub fn XmCreateBulletinBoardDialog(parent: GuiObject, name: &str) -> GuiObject { XmCreateBulletinBoard(XmCreateDialogShell(parent, name), name) }
pub fn XmCreateFormDialog(parent: GuiObject, name: &str) -> GuiObject { XmCreateForm(XmCreateDialogShell(parent, name), name) }
pub fn XmCreateRadioBox(parent: GuiObject, name: &str) -> GuiObject { let me = XmCreateRowColumn(parent, name); XtVaSetValues(me, &[XmNradioBehavior(true)]); me }
pub fn XmScaleGetValue(me: GuiObject) -> i32 { me.value as i32 }
pub fn XmScaleSetValue(mut me: GuiObject, value: i32) { me.value = value as i64; unsafe { SendMessageW(me.window, PBM_SETPOS, value as usize, 0); } }
/// value, sliderSize, increment, pageIncrement
pub fn XmScrollBarGetValues(me: GuiObject) -> [i32; 4] { [me.value as i32, me.sliderSize as i32, me.increment as i32, me.pageIncrement as i32] }
pub fn XmScrollBarSetValues(mut me: GuiObject, v: [i32; 4], notify: bool) {
    let [value, sliderSize, increment, pageIncrement] = v.map(|x| x as i64);
    me.value = value; me.sliderSize = sliderSize; me.increment = increment; me.pageIncrement = pageIncrement;
    NativeScrollBar_set(me);
    if notify { _Gui_callCallbacks(me, valueChanged, null_mut()) }
}
pub fn XmToggleButtonGadgetGetState(me: GuiObject) -> bool {
    assert!(me.es(xmToggleButton) && me.inMenu);
    unsafe { GetMenuState(me.nat.handle, me.nat.id as u32, MF_BYCOMMAND) & MF_CHECKED != 0 }
}
pub fn XmToggleButtonGadgetSetState(me: GuiObject, value: bool, notify: bool) {
    assert!(me.es(xmToggleButton) && me.inMenu);
    NativeMenuItem_check(me, value);
    if notify { _Gui_callCallbacks(me, valueChanged, null_mut()) }
}

fn _motif_inspectTextWidgets(me: GuiObject, l: &mut Vec<GuiObject>) {
    let mut sub = me.firstChild;
    while sub.si() {
        if sub.es(xmText) { l.push(sub) } else if !sub.es(xmShell) { _motif_inspectTextWidgets(sub, l) }
        sub = sub.nextSibling;
    }
}
/// El campo de texto siguiente o anterior de la ventana, dando la vuelta; nulo si solo hay uno.
fn _motif_getNextTextWidget(shell: GuiObject, text: GuiObject, backward: bool) -> GuiObject {
    let mut l = vec![];
    _motif_inspectTextWidgets(shell, &mut l);
    let Some(i) = l.iter().position(|x| *x == text) else { return nulo() };
    if l.len() == 1 { return nulo(); }
    l[(i + if backward { l.len() - 1 } else { 1 }) % l.len()]
}
fn on_scroll(mut me: GuiObject, part: u32, pos: i32) {
    if me.maximum == me.minimum { return; }
    let arrastrando = matches!(part as i32, SB_THUMBTRACK | SB_THUMBPOSITION);
    match part as i32 {
        SB_LINEUP => me.value -= me.increment,
        SB_LINEDOWN => me.value += me.increment,
        SB_PAGEUP => me.value -= me.pageIncrement,
        SB_PAGEDOWN => me.value += me.pageIncrement,
        SB_THUMBTRACK | SB_THUMBPOSITION => {
            let (all, slider) = ((me.maximum - me.minimum) as f64, me.sliderSize as f64);
            me.value = (me.minimum as f64 + pos as f64 * ((me.maximum - me.minimum - me.sliderSize) as f64 / (32767.0 - (32767.0 * slider) / all))) as i64;
        }
        _ => (),
    }
    // Melder_clip: primero el mínimo; si no, el máximo.
    let (min, max) = (me.minimum, me.maximum - me.sliderSize);
    if me.value < min { me.value = min } else if me.value > max { me.value = max }
    NativeScrollBar_set(me);
    _Gui_callCallbacks(me, if arrastrando { drag } else { valueChanged }, part as usize as XtPointer);
}
fn mensaje_vacio() -> MSG { unsafe { std::mem::zeroed() } }
fn processWorkProcsAndTimeOuts() {
    let (nw, nt) = E.with(|e| (e.numberOfWorkProcs.get(), e.numberOfTimeOuts.get()));
    if nw != 0 { for i in (1..10).rev() { if let Some(f) = E.with(|e| e.workProcs.borrow()[i].clone()) { if f() { XtRemoveWorkProc(i) } } } }
    if nt != 0 {
        let now = Melder_clock();
        for i in 1..10 {
            let Some(t) = E.with(|e| e.timeOuts.borrow()[i].clone()) else { continue };
            if now - t.start > t.interval { (t.proc)(i); XtRemoveTimeOut(i) }
        }
    }
}
pub fn GuiNextEvent() -> MSG {
    let mut event = mensaje_vacio();
    if E.with(|e| e.numberOfWorkProcs.get() != 0 || e.numberOfTimeOuts.get() != 0) {
        if unsafe { PeekMessageW(&mut event, null_mut(), 0, 0, PM_REMOVE) } == 0 {
            processWorkProcsAndTimeOuts(); // Handle chores during idle time.
            event.message = 0; // Hand null message to XtDispatchEvent.
        }
    } else { unsafe { GetMessageW(&mut event, null_mut(), 0, 0); } } // be neighbour-friendly: do not hand null events
    event
}
fn _motif_findDrawingArea(me: GuiObject) -> GuiObject {
    if me.widgetClass == xmDrawingArea { return me; }
    let mut sub = me.firstChild;
    while sub.si() {
        if !sub.es(xmShell) { let d = _motif_findDrawingArea(sub); if d.si() { return d; } }
        sub = sub.nextSibling;
    }
    nulo()
}
/// Las flechas y la vuelta de carro, como las espera quien recibe la tecla.
fn tecla(kar: i32) -> u16 {
    match kar as u16 { VK_RETURN => 10, VK_LEFT => 0x2190, VK_RIGHT => 0x2192, VK_UP => 0x2191, VK_DOWN => 0x2193, VK_OEM_7 => '\'' as u16, k => k }
}
fn win_shell_processKeyboardEquivalent(me: GuiObject, mut kar: i32, modifiers: i32) -> bool {
    for i in 1..=MAXIMUM_NUMBER_OF_MENUS {
        let menu = E.with(|e| e.menus.borrow()[i]);
        if menu.nulo() || menu.shell != me { continue; }
        let mut child = menu.firstChild;
        while child.si() {
            if child.es(xmPushButton | xmToggleButton) && child.motiff.acceleratorChar as i32 == kar && child.motiff.acceleratorModifiers == modifiers {
                if let (Some(proc), false) = (child.activate.proc, child.insensitive) {
                    proc(child, child.activate.closure.0, null_mut());
                    return true;
                } else if child.widgetClass == xmToggleButton {
                    // Aunque esté gris, como en C++.
                    XmToggleButtonGadgetSetState(child, !XmToggleButtonGadgetGetState(child), false);
                    _Gui_callCallbacks(child, valueChanged, null_mut());
                    return true;
                }
            }
            child = child.nextSibling;
        }
    }
    if me.si() && me.shell.si() {
        let drawingArea = _motif_findDrawingArea(me.shell);
        if drawingArea.si() {
            if modifiers & _motif_COMMAND_MASK != 0 && (65..=90).contains(&kar) && modifiers & _motif_SHIFT_MASK == 0 { kar += 32 }
            _GuiWinDrawingArea_handleKey(drawingArea, tecla(kar));
            return true;
        }
    }
    false
}
/// Primero la ventana activa; si no lo quiere, la de la aplicación.
fn win_processKeyboardEquivalent(me: GuiObject, kar: i32, modifiers: i32) -> bool {
    win_shell_processKeyboardEquivalent(me, kar, modifiers) || win_shell_processKeyboardEquivalent(E.with(|e| e.applicationShell.get()), kar, modifiers)
}
pub(crate) fn pulsada(k: u16) -> bool { unsafe { GetKeyState(k as i32) < 0 } }
pub(crate) fn widget_de(window: HWND) -> GuiObject { GuiObject::de(unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as XtPointer) }
/// La tecla baja: atajos de menú y botones de la ventana. `true` si ya está atendida.
fn atajo(m: &MSG) -> bool {
    let kar = m.wParam as u16;
    let k = kar as i32;
    let me = widget_de(m.hwnd);
    let mut modifiers = 0;
    if pulsada(VK_CONTROL) { modifiers |= _motif_COMMAND_MASK }
    if pulsada(VK_MENU) { modifiers |= _motif_OPTION_MASK }
    if pulsada(VK_SHIFT) { modifiers |= _motif_SHIFT_MASK }
    if me.nulo() || me.shell.nulo() { return false; }
    let shell = me.shell;
    let acc = shell.motiff.shell.lowAccelerators[modifiers as usize];
    if k < 48 {
        // Atajo o texto: si la ventana tiene el atajo, es suyo aunque nadie lo recoja.
        let pequenna = match kar {
            VK_BACK => GuiMenu_BACKSPACE, VK_TAB => GuiMenu_TAB, VK_RETURN => GuiMenu_ENTER, VK_ESCAPE => GuiMenu_ESCAPE, VK_PRIOR => GuiMenu_PAGE_UP, VK_NEXT => GuiMenu_PAGE_DOWN, VK_HOME => GuiMenu_HOME, VK_END => GuiMenu_END,
            VK_LEFT => GuiMenu_LEFT_ARROW, VK_RIGHT => GuiMenu_RIGHT_ARROW, VK_UP => GuiMenu_UP_ARROW, VK_DOWN => GuiMenu_DOWN_ARROW, VK_DELETE => GuiMenu_DELETE,
            VK_INSERT => { win_processKeyboardEquivalent(shell, GuiMenu_INSERT as i32, modifiers); return true }
            VK_HELP => { win_processKeyboardEquivalent(shell, '?' as i32, modifiers | _motif_SHIFT_MASK); return true }
            _ => return false,
        };
        if acc & 1 << pequenna != 0 { win_processKeyboardEquivalent(shell, pequenna as i32, modifiers); return true; }
        let boton = match kar { VK_RETURN => shell.defaultButton, VK_ESCAPE => shell.cancelButton, _ => nulo() };
        return boton.si() && _GuiWinButton_tryToHandleShortcutKey(boton);
    }
    if (VK_F1..=VK_F12).contains(&kar) { return win_processKeyboardEquivalent(shell, k - VK_F1 as i32 + GuiMenu_F1 as i32, modifiers); }
    if modifiers & _motif_COMMAND_MASK == 0 || modifiers & _motif_OPTION_MASK != 0 { return false; } // Alt-GR es Ctrl-Alt: son letras
    if me.es(xmText) && matches!(kar as u8 as char, 'X' | 'C' | 'V' | 'Z') && kar < 256 { return false; } // let window proc handle text editing
    if k >= 186 {
        // BUG: The following is not internationally correct.
        const T: [(i32, u8, u8); 11] = [(186, b';', b':'), (187, b'=', b'+'), (188, b',', b'<'), (189, b'-', b'_'), (190, b'.', b'>'), (191, b'/', b'?'), (192, b'`', b'~'), (219, b'[', b'{'), (220, b'\\', b'|'), (221, b']', b'}'), (222, b'\'', b'"')];
        let shift = modifiers & _motif_SHIFT_MASK != 0;
        return T.iter().any(|t| t.0 == k && win_processKeyboardEquivalent(shell, if shift { t.2 } else { t.1 } as i32, modifiers));
    }
    win_processKeyboardEquivalent(shell, k, modifiers)
}
pub fn XtDispatchEvent(m: &MSG) {
    if m.message == 0 { return; } // null message from PeekMessage during work proc or time out
    if m.message == WM_APP_WORK_PROC {
        let f = unsafe { Box::from_raw(m.lParam as *mut Box<dyn FnOnce() -> R<()>>) };
        if let Err(e) = f() { Melder_flushError(&e, "") } // no error message should leave the event loop
        return;
    }
    let alt = m.lParam & 1 << 29 != 0;
    // Con Alt-GR (Ctrl y Alt) llega WM_KEYDOWN; con Alt solo, WM_SYSKEYDOWN.
    if m.message == WM_KEYDOWN && (pulsada(VK_CONTROL) || !alt) || m.message == WM_SYSKEYDOWN && pulsada(VK_MENU) && alt || m.message == WM_SYSKEYDOWN && pulsada(VK_CONTROL) {
        if atajo(m) { return; }
    } else if m.message == WM_CHAR {
        let kar = m.wParam as u16;
        let me = widget_de(m.hwnd);
        // Las letras que llegan a un botón son para la zona de dibujo, si la hay.
        if me.si() && me.es(xmPushButton | xmToggleButton) {
            let drawingArea = _motif_findDrawingArea(me.shell);
            if drawingArea.si() { _GuiWinDrawingArea_handleKey(drawingArea, tecla(kar as i32)); return; }
        }
        if me.si() && me.es(xmText) && kar == 9 {
            let next = _motif_getNextTextWidget(me.shell, me, pulsada(VK_SHIFT));
            if next.si() {
                _GuiText_setTheTextFocus(next);
                GuiText_setSelection(GuiText::de(next.userData), 0, 10000000);
                return;
            }
        }
    } else if m.message == WM_LBUTTONDOWN {
        // Un botón de menú abre su menú debajo.
        let me = widget_de(m.hwnd);
        if me.si() && me.es(xmCascadeButton) && me.subMenuId.si() {
            unsafe {
                let mut rect: RECT = std::mem::zeroed();
                GetWindowRect(me.window, &mut rect);
                TrackPopupMenu(me.subMenuId.nat.handle, TPM_LEFTBUTTON | TPM_LEFTALIGN | TPM_TOPALIGN, rect.left, rect.bottom - 3, 0, me.parent.window, null());
            }
            return;
        }
    }
    unsafe { TranslateMessage(m); DispatchMessageW(m); }
}
/// No termina: del programa se sale con praat_exit.
pub fn GuiMainLoop() -> ! { loop { let event = GuiNextEvent(); XtDispatchEvent(&event) } }
/// WinMain: apunta la instancia y cómo mostrar la primera ventana, y hace de este el hilo de las ventanas.
pub fn GuiWin_winMain() {
    use windows_sys::Win32::System::{LibraryLoader::GetModuleHandleW, Threading::{GetStartupInfoW, STARTF_USESHOWWINDOW, STARTUPINFOW}};
    let mut g = theGui();
    unsafe {
        g.instance = GetModuleHandleW(null());
        let mut s: STARTUPINFOW = std::mem::zeroed();
        GetStartupInfoW(&mut s);
        g.commandShow = if s.dwFlags & STARTF_USESHOWWINDOW != 0 { s.wShowWindow as i32 } else { SW_SHOWDEFAULT };
        let mut dummy = mensaje_vacio();
        PeekMessageW(&mut dummy, null_mut(), 0, 0, PM_NOREMOVE);
    }
}

fn on_close(me: GuiObject) {
    let deleteResponse = me.deleteResponse; // save this, in case the callback should kill the widget (XmDO_NOTHING)
    let p = me.motiff.shell.goAway;
    if let Some(proc) = p.proc { proc(me, p.closure.0, null_mut()) }
    if deleteResponse == XmDESTROY { XtDestroyWidget(me) }
    else if deleteResponse == XmUNMAP {
        // Esconder no es dejar de gestionar: si lo fuera, la ventana Picture no se podría cerrar dos veces.
        _GuiText_handleFocusLoss(me.textFocus);
        unsafe { ShowWindow(me.window, SW_HIDE); }
    }
}
fn findItem(menu: GuiObject, id: usize) -> GuiObject {
    let mut child = menu.firstChild;
    while child.si() {
        if child.widgetClass == xmPulldownMenu { let r = findItem(child, id); if r.si() { return r; } }
        else if child.nat.id == id { return child; }
        child = child.nextSibling;
    }
    nulo()
}
/// WM_COMMAND: un control, si `controlWindow`, o un menú. `false` si le toca a DefWindowProc.
fn on_command(window: HWND, id: usize, controlWindow: HWND, codeNotify: u32) -> bool {
    let parent = widget_de(window);
    if parent.nulo() { return false; }
    if !controlWindow.is_null() {
        let control = widget_de(controlWindow);
        if control.nulo() { return false; }
        match control.widgetClass {
            // Pulsar un botón le quita el foco al texto; hay que devolvérselo antes de llamar a nadie, que podría destruirlo.
            xmPushButton => { _GuiText_setTheTextFocus(control.shell.textFocus); _GuiWinButton_handleClick(control) }
            xmToggleButton => {
                _GuiText_setTheTextFocus(control.shell.textFocus);
                if control.isRadioButton { _GuiWinRadioButton_handleClick(control) } else { _GuiWinCheckButton_handleClick(control) }
            }
            xmList => if codeNotify == LBN_SELCHANGE { _GuiWinList_handleClick(control) } else { return false },
            xmText => match codeNotify { EN_CHANGE => _GuiText_handleValueChanged(control), EN_SETFOCUS => _GuiText_handleFocusReception(control), EN_KILLFOCUS => _GuiText_handleFocusLoss(control), _ => () },
            _ => (),
        }
    } else {
        let menuBar = if parent.es(xmShell) { parent.nat.menuBar } else if parent.es(xmRowColumn) { parent } else { nulo() };
        if menuBar.si() {
            let item = findItem(menuBar, id);
            if item.si() {
                if item.widgetClass == xmPushButton { if let Some(proc) = item.activate.proc { proc(item, item.activate.closure.0, null_mut()) } }
                else if item.widgetClass == xmToggleButton {
                    XmToggleButtonGadgetSetState(item, !XmToggleButtonGadgetGetState(item), false);
                    _Gui_callCallbacks(item, valueChanged, null_mut());
                }
            }
        }
    }
    true
}
fn on_mouseWheel(me: GuiObject, zDelta: i32, fwKeys: u32) -> bool {
    if me.nulo() || me.widgetClass != xmDrawingArea { return false; }
    let isHorizontal = fwKeys & 4 /* MK_SHIFT */ != 0;
    // SB_LINELEFT es SB_LINEUP y SB_LINERIGHT es SB_LINEDOWN: en horizontal, el sentido es el contrario.
    let direction = if isHorizontal { if zDelta < 0 { SB_LINELEFT } else { SB_LINERIGHT } } else if zDelta < 0 { SB_LINEDOWN } else { SB_LINEUP } as u32;
    let parent = me.parent;
    if fwKeys & 8 /* MK_CONTROL */ != 0 {
        _GuiWinDrawingArea_handleZoom(me, zDelta as f64 / 10.0);
    } else if parent.widgetClass == xmScrolledWindow {
        let s = &parent.motiff.scrolledWindow;
        on_scroll(if isHorizontal { s.horizontalBar } else { s.verticalBar }, direction, 0);
    } else {
        let mut child = parent.firstChild;
        while child.si() {
            if child.widgetClass == xmScrollBar && child.orientation == if isHorizontal { XmHORIZONTAL } else { XmVERTICAL } { on_scroll(child, direction, 0) }
            child = child.nextSibling;
        }
    }
    true
}
/// Letras y flechas que llegan a la ventana o a la zona de dibujo.
fn on_keyOrChar(window: HWND, key: u16) -> bool {
    let me = widget_de(window);
    if me.nulo() || !me.es(xmShell | xmDrawingArea) { return false; }
    let drawingArea = _motif_findDrawingArea(me);
    if drawingArea.nulo() { return false; }
    _GuiWinDrawingArea_handleKey(drawingArea, key);
    true
}
fn loword(x: usize) -> u32 { (x & 0xFFFF) as u32 }
fn hiword(x: usize) -> u32 { (x >> 16 & 0xFFFF) as u32 }
fn xy(l: LPARAM) -> (i32, i32) { (l as i16 as i32, (l >> 16) as i16 as i32) }
unsafe extern "system" fn windowProc(window: HWND, message: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let omision = || DefWindowProcW(window, message, wParam, lParam);
    let me = widget_de(window);
    // Las FORWARD_WM_… de windowsx.h rehacen los mismos parámetros, así que aquí se pasan los originales.
    let atendido = match message {
        WM_CLOSE => me.si() && me.widgetClass == xmShell && { on_close(me); true },
        WM_COMMAND => on_command(window, loword(wParam) as usize, lParam as HWND, hiword(wParam)),
        WM_DESTROY => true,
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => me.si() && me.es(xmDrawingArea) && { // double-click counts as two clicks
            SetCapture(window);
            let (x, y) = xy(lParam);
            _GuiWinDrawingArea_handleMouse(me, Phase::CLICK, x, y);
            true
        },
        WM_LBUTTONUP => me.si() && me.es(xmDrawingArea) && { ReleaseCapture(); let (x, y) = xy(lParam); _GuiWinDrawingArea_handleMouse(me, Phase::DROP, x, y); true },
        WM_MOUSEMOVE => me.si() && me.es(xmDrawingArea) && wParam & 1 /* MK_LBUTTON */ != 0 && { let (x, y) = xy(lParam); _GuiWinDrawingArea_handleMouse(me, Phase::DRAG, x, y); true },
        WM_PAINT => me.si() && me.widgetClass == xmDrawingArea && { _GuiWinDrawingArea_update(me); true },
        WM_HSCROLL | WM_VSCROLL => {
            let control = if me.si() { widget_de(lParam as HWND) } else { nulo() };
            control.si() && { on_scroll(control, loword(wParam), hiword(wParam) as i16 as i32); true }
        }
        WM_MOUSEWHEEL => on_mouseWheel(me, hiword(wParam) as i16 as i32, loword(wParam)),
        WM_SIZE => {
            if me.si() && me.es(xmShell) && matches!(wParam as u32, SIZE_RESTORED | SIZE_MAXIMIZED) {
                let mut me = me;
                let (oldWidth, oldHeight) = (me.width, me.height);
                let (newWidth, newHeight) = xy(lParam);
                me.width = newWidth;
                me.height = newHeight;
                omision();
                if !me.managed {
                } else if me.nat.duringMoveWindow { me.nat.duringMoveWindow = false } // Yeah, a BUG fix. Only react to user actions.
                else if newWidth != oldWidth || newHeight != oldHeight { shellResizeWidget(me, newWidth - oldWidth, newHeight - oldHeight) }
                true
            } else { false }
        }
        WM_KEYDOWN => (VK_LEFT..=VK_DOWN).contains(&(wParam as u16)) && on_keyOrChar(window, tecla(wParam as i32)),
        WM_CHAR => on_keyOrChar(window, wParam as u16),
        WM_CTLCOLORBTN | WM_CTLCOLORSTATIC => {
            if me.si() && widget_de(lParam as HWND).si() { SetBkMode(wParam as HDC, TRANSPARENT as i32); return theWinGuiBackgroundBrush() as u32 as isize; }
            false
        }
        WM_ACTIVATE => me.si() && me.widgetClass == xmShell && {
            if loword(wParam) == WA_INACTIVE || hiword(wParam) != 0 { _GuiText_handleFocusLoss(me.textFocus) } else { _GuiText_setTheTextFocus(me.textFocus) }
            true
        },
        WM_POINTERWHEEL | WM_POINTERHWHEEL => { // from Windows 8 on
            let mut fwKeys = loword(wParam);
            if message == WM_POINTERHWHEEL || pulsada(VK_SHIFT) { fwKeys |= 4 }
            if message == WM_POINTERWHEEL && pulsada(VK_CONTROL) { fwKeys |= 8 }
            if !on_mouseWheel(me, hiword(wParam) as i16 as i32, fwKeys) { DefWindowProcW(window, WM_MOUSEWHEEL, fwKeys as usize | (hiword(wParam) as usize) << 16, lParam); }
            true
        }
        WM_USER | WM_APP => return E.with(|e| e.userMessage.borrow().clone()).map_or(1, |f| f() as isize),
        _ => false,
    };
    if atendido { 0 } else { omision() }
}
pub fn motif_win_setUserMessageCallback(f: impl Fn() -> i32 + 'static) { E.with(|e| *e.userMessage.borrow_mut() = Some(Rc::new(f))) }

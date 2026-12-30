// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/Gui.h, sys/GuiP.h, sys/motifEmulator_resources.h y sys/machine.cpp (columna win32), solo lo de Windows.
//! Copyright (C) 1993-2026 Paul Boersma, 2008 Stefan de Konink, 2010 Franz Brauße, 2013 Tom Naughton.
use crate::*;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const Gui_LEFT_DIALOG_SPACING: i32 = 20;
pub const Gui_RIGHT_DIALOG_SPACING: i32 = 20;
pub const Gui_TOP_DIALOG_SPACING: i32 = 14;
pub const Gui_BOTTOM_DIALOG_SPACING: i32 = 20;
pub const Gui_HORIZONTAL_DIALOG_SPACING: i32 = 12;
pub const Gui_VERTICAL_DIALOG_SPACING_SAME: i32 = 12;
pub const Gui_VERTICAL_DIALOG_SPACING_DIFFERENT: i32 = 20;
pub const Gui_TEXTFIELD_HEIGHT: i32 = Machine_getTextHeight();
pub const Gui_LABEL_HEIGHT: i32 = 16;
pub const Gui_RADIOBUTTON_HEIGHT: i32 = 18;
pub const Gui_RADIOBUTTON_SPACING: i32 = 8;
pub const Gui_CHECKBUTTON_HEIGHT: i32 = 20;
pub const Gui_LABEL_SPACING: i32 = 8;
pub const Gui_OPTIONMENU_HEIGHT: i32 = 20;
pub const Gui_PUSHBUTTON_HEIGHT: i32 = Machine_getButtonHeight();
pub const Gui_OK_BUTTON_WIDTH: i32 = 69;
pub const Gui_CANCEL_BUTTON_WIDTH: i32 = 69;
pub const Gui_APPLY_BUTTON_WIDTH: i32 = 69;
pub const Gui_HOMOGENEOUS: i32 = 1;
pub const theCommandKeyIsToTheLeftOfTheOptionKey: bool = true;

pub const fn Machine_getMenuBarTop() -> i32 { 0 }
pub const fn Machine_getMenuBarBottom() -> i32 { 0 }
pub const fn Machine_getTitleBarHeight() -> i32 { 20 }
pub const fn Machine_getScrollBarWidth() -> i32 { 17 }
pub const fn Machine_getTextHeight() -> i32 { 20 }
pub const fn Machine_getButtonHeight() -> i32 { 20 }

pub const xmBulletinBoard: u32 = 0x1;
pub const xmDrawingArea: u32 = 0x2;
pub const xmForm: u32 = 0x4;
pub const xmFrame: u32 = 0x8;
pub const xmLabel: u32 = 0x10;
pub const xmList: u32 = 0x20;
pub const xmMenuBar: u32 = 0x40;
pub const xmPulldownMenu: u32 = 0x100;
pub const xmPushButton: u32 = 0x200;
pub const xmRowColumn: u32 = 0x400;
pub const xmScale: u32 = 0x800;
pub const xmScrollBar: u32 = 0x1000;
pub const xmScrolledWindow: u32 = 0x2000;
pub const xmSeparator: u32 = 0x4000;
pub const xmShell: u32 = 0x8000;
pub const xmText: u32 = 0x1_0000;
pub const xmToggleButton: u32 = 0x2_0000;
pub const xmCascadeButton: u32 = 0x4_0000;

pub const XmDIALOG_MODELESS: i32 = 1;
pub const XmDIALOG_FULL_APPLICATION_MODAL: i32 = 2;
pub const XmVERTICAL: i32 = 1;
pub const XmHORIZONTAL: i32 = 2;
pub const XmATTACH_NONE: i32 = 1;
pub const XmATTACH_FORM: i32 = 2;
pub const XmATTACH_POSITION: i32 = 3;
pub const XmWORK_AREA: i32 = 1;
pub const XmMENU_BAR: i32 = 2;
pub const XmDESTROY: i32 = 1;
pub const XmUNMAP: i32 = 2;
pub const XmDO_NOTHING: i32 = 3;

/// Los recursos de motifEmulator_resources.h que acepta _motif_setValues, cada uno con su valor.
/// Un recurso desconocido es un error de compilación en vez del mensaje «Unknown resource».
#[derive(Clone, Copy)]
pub enum Arg<'a> {
    XmNautoUnmanage(bool), XmNbottomAttachment(i32), XmNbottomOffset(i32), XmNbottomPosition(i32), XmNcolumns(i32), XmNdeleteResponse(i32), XmNdialogStyle(i32), XmNdialogTitle(&'a str),
    XmNheight(i32), XmNhorizontalScrollBar(GuiObject), XmNincrement(i32), XmNlabelString(&'a str), XmNleftAttachment(i32), XmNleftOffset(i32), XmNleftPosition(i32), XmNmaximum(i32),
    XmNmenuHelpWidget(GuiObject), XmNminimum(i32), XmNorientation(i32), XmNpageIncrement(i32), XmNradioBehavior(bool), XmNrightAttachment(i32), XmNrightOffset(i32), XmNrightPosition(i32),
    XmNrowColumnType(i32), XmNrows(i32), XmNscaleHeight(i32), XmNscaleWidth(i32), XmNscrollingPolicy(i32), XmNsliderSize(i32), XmNspacing(i32), XmNsubMenuId(GuiObject), XmNtitle(&'a str),
    XmNtitleString(&'a str), XmNtopAttachment(i32), XmNtopOffset(i32), XmNtopPosition(i32), XmNuserData(XtPointer), XmNvalue(i32), XmNverticalScrollBar(GuiObject), XmNwidth(i32), XmNx(i32), XmNy(i32),
}
/// Las clases de llamada de XtAddCallback.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Llamada { XmNactivateCallback, XmNdestroyCallback, XmNdragCallback, XmNvalueChangedCallback }

pub type XtCallbackProc = fn(GuiObject, XtPointer, XtPointer);
#[derive(Clone, Copy, Default)]
pub struct Pareja { pub proc: Option<XtCallbackProc>, pub closure: XtPointerNulo }
/// Un puntero con valor inicial nulo.
#[derive(Clone, Copy, PartialEq)]
pub struct XtPointerNulo(pub XtPointer);
impl Default for XtPointerNulo { fn default() -> Self { Self(std::ptr::null_mut()) } }
pub const MAXNUM_CALLBACKS: usize = 3;
pub type XtCallbackList = [Pareja; MAXNUM_CALLBACKS];

#[derive(Default)]
pub struct ScrolledWindow { pub horizontalBar: GuiObject, pub verticalBar: GuiObject, pub clipWindow: GuiObject, pub workWindow: GuiObject }
#[derive(Default)]
pub struct Shell { pub isDialog: bool, pub lowAccelerators: [u32; 8], pub goAway: Pareja }
/// La unión `motiff`: cada clase usa solo su parte. pushButton y toggleButton comparten la tecla, como en la unión.
#[derive(Default)]
pub struct Motiff {
    pub scrolledWindow: ScrolledWindow, pub shell: Shell, pub acceleratorChar: u8, pub acceleratorModifiers: i32, pub inBar: bool,
    pub valueChangedCallbacks: XtCallbackList, pub dragCallbacks: XtCallbackList,
}
/// La unión `nat`: `entry` y `menu` tienen los mismos dos campos; `shell`, los suyos.
pub struct Nat { pub handle: HMENU, pub id: usize, pub menuBar: GuiObject, pub duringMoveWindow: bool }
impl Default for Nat { fn default() -> Self { Self { handle: std::ptr::null_mut(), id: 0, menuBar: nulo(), duringMoveWindow: false } } }

pub struct structGuiObject {
    pub magicNumber: i64, pub widgetClass: u32,
    pub parent: GuiObject, pub previousSibling: GuiObject, pub nextSibling: GuiObject, pub firstChild: GuiObject,
    pub name: String,
    pub inMenu: bool, pub nativized: bool, pub managed: bool, pub insensitive: bool,
    /// En las ventanas.
    pub textFocus: GuiObject,
    /// La ventana en la que estoy.
    pub shell: GuiObject,
    pub window: HWND, pub nat: Nat, pub motiff: Motiff,
    pub x: i32, pub y: i32, pub width: i32, pub height: i32,
    pub isRadioButton: bool, pub radioBehavior: bool, pub rowColumnType: i32, pub orientation: i32,
    pub defaultButton: GuiObject, pub cancelButton: GuiObject, pub dialogStyle: i32, pub autoUnmanage: bool,
    pub subMenuId: GuiObject, pub popUpButton: GuiObject,
    pub increment: i64, pub pageIncrement: i64, pub sliderSize: i64, pub minimum: i64, pub maximum: i64, pub value: i64,
    pub activate: Pareja, pub destroy: Pareja,
    pub leftAttachment: i32, pub rightAttachment: i32, pub topAttachment: i32, pub bottomAttachment: i32,
    pub leftOffset: i32, pub rightOffset: i32, pub topOffset: i32, pub bottomOffset: i32,
    pub leftPosition: i32, pub rightPosition: i32, pub topPosition: i32, pub bottomPosition: i32,
    pub deleteResponse: i32, pub userData: XtPointer,
}
pub type GuiObject = Ref<structGuiObject>;
impl Default for structGuiObject {
    // Melder_calloc_f: todo a cero.
    fn default() -> Self {
        let n = nulo();
        Self {
            magicNumber: 0, widgetClass: 0, parent: n, previousSibling: n, nextSibling: n, firstChild: n, name: String::new(), inMenu: false, nativized: false, managed: false, insensitive: false,
            textFocus: n, shell: n, window: std::ptr::null_mut(), nat: Nat::default(), motiff: Motiff::default(), x: 0, y: 0, width: 0, height: 0, isRadioButton: false, radioBehavior: false,
            rowColumnType: 0, orientation: 0, defaultButton: n, cancelButton: n, dialogStyle: 0, autoUnmanage: false, subMenuId: n, popUpButton: n, increment: 0, pageIncrement: 0, sliderSize: 0,
            minimum: 0, maximum: 0, value: 0, activate: Pareja::default(), destroy: Pareja::default(), leftAttachment: 0, rightAttachment: 0, topAttachment: 0, bottomAttachment: 0, leftOffset: 0,
            rightOffset: 0, topOffset: 0, bottomOffset: 0, leftPosition: 0, rightPosition: 0, topPosition: 0, bottomPosition: 0, deleteResponse: 0, userData: std::ptr::null_mut(),
        }
    }
}
impl structGuiObject {
    /// Las macros MEMBER, MEMBER2…: `me.es(xmForm | xmShell)`.
    pub fn es(&self, clases: u32) -> bool { self.widgetClass & clases != 0 }
}

/// `theGui`, más lo que motifEmulator.cpp guarda en variables estáticas.
pub struct structGui { pub textFocus: GuiObject, pub duringUpdate: bool, pub instance: HINSTANCE, pub commandShow: SHOW_WINDOW_CMD }
thread_local!(static THE_GUI: std::cell::UnsafeCell<structGui> = const { std::cell::UnsafeCell::new(structGui { textFocus: nulo(), duringUpdate: false, instance: std::ptr::null_mut(), commandShow: SW_SHOWNORMAL }) });
/// theGui, del hilo de las ventanas.
pub fn theGui() -> Ref<structGui> { THE_GUI.with(|g| Ref(g.get())) }

pub const GuiMenu_OPTION: u32 = 1 << 24;
pub const GuiMenu_SHIFT: u32 = 1 << 25;
pub const GuiMenu_COMMAND: u32 = 1 << 26;
pub const GuiMenu_COMMAND_EXTRA: u32 = GuiMenu_SHIFT | GuiMenu_COMMAND;
pub const GuiMenu_LEFT_ARROW: u32 = 4;
pub const GuiMenu_RIGHT_ARROW: u32 = 5;
pub const GuiMenu_UP_ARROW: u32 = 6;
pub const GuiMenu_DOWN_ARROW: u32 = 7;
pub const GuiMenu_PAUSE: u32 = 8;
pub const GuiMenu_DELETE: u32 = 9;
pub const GuiMenu_INSERT: u32 = 10;
pub const GuiMenu_BACKSPACE: u32 = 11;
pub const GuiMenu_TAB: u32 = 12;
pub const GuiMenu_LINEFEED: u32 = 13;
pub const GuiMenu_HOME: u32 = 14;
pub const GuiMenu_END: u32 = 15;
pub const GuiMenu_ENTER: u32 = 16;
pub const GuiMenu_PAGE_UP: u32 = 17;
pub const GuiMenu_PAGE_DOWN: u32 = 18;
pub const GuiMenu_ESCAPE: u32 = 19;
/// GuiMenu_F1 + n - 1 es la tecla Fn, hasta F12 = 31.
pub const GuiMenu_F1: u32 = 20;
pub const GuiMenu_F2: u32 = 21;
pub const GuiMenu_F5: u32 = 24;
pub const GuiMenu_F12: u32 = 31;
pub const GuiMenu_INSENSITIVE: u32 = 1 << 8;
pub const GuiMenu_CHECKBUTTON: u32 = 1 << 9;
pub const GuiMenu_TOGGLE_ON: u32 = 1 << 10;
pub const GuiMenu_ATTRACTIVE: u32 = 1 << 11;
pub const GuiMenu_UNDERLINED: u32 = 1 << 12;
pub const GuiMenu_RADIO_FIRST: u32 = 1 << 13;
pub const GuiMenu_RADIO_NEXT: u32 = 1 << 14;
pub const GuiMenu_BUTTON_STATE_MASK: u32 = GuiMenu_INSENSITIVE | GuiMenu_CHECKBUTTON | GuiMenu_TOGGLE_ON | GuiMenu_ATTRACTIVE | GuiMenu_UNDERLINED | GuiMenu_RADIO_FIRST | GuiMenu_RADIO_NEXT;
/// GuiMenu_DEPTH_1 … GuiMenu_DEPTH_7
pub const fn GuiMenu_DEPTH(n: u32) -> u32 { n << 16 }
pub const GuiMenu_HIDDEN: u32 = 0x8_0000;
pub const GuiMenu_UNHIDABLE: u32 = 0x10_0000;
pub const GuiMenu_NO_API: u32 = 0x20_0000;
pub const GuiMenu_FORCE_API: u32 = 0x40_0000;
pub const GuiDrawingArea_BORDER: u32 = 1;
pub const GuiMenu_DEPRECATED: u32 = 0x80_0000 | GuiMenu_HIDDEN;
/// GuiMenu_DEPRECATED_2004 … GuiMenu_DEPRECATED_2066
pub const fn GuiMenu_DEPRECATED_(anno: u32) -> u32 { (anno - 2000) << 24 | GuiMenu_DEPRECATED }

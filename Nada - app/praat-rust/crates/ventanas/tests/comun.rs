// SPDX-License-Identifier: GPL-3.0-or-later
//! Las pruebas abren sus ventanas en un escritorio propio de Windows, que nunca se muestra: no se ven, no quitan el foco y no
//! suenan. Los cuadros de mensaje se sustituyen por una lista. Nada toca el portapapeles.
#![allow(non_snake_case, dead_code)]
use praat_ventanas::*;
use std::cell::RefCell;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::StationsAndDesktops::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

thread_local!(pub static MENSAJES: RefCell<Vec<(String, String)>> = const { RefCell::new(vec![]) });
pub fn en_escritorio(nombre: &str, f: impl FnOnce() + Send + 'static) {
    let n = format!("NadaPrueba-{}-{nombre}", std::process::id());
    std::thread::Builder::new().stack_size(16 << 20).spawn(move || unsafe {
        let d = CreateDesktopW(w(&n).as_ptr(), null(), null(), 0, GENERIC_ALL, null());
        assert!(!d.is_null() && SetThreadDesktop(d) != 0, "sin escritorio propio: no se abre ninguna ventana");
        pon_cuadro(|m, t, _| MENSAJES.with(|x| x.borrow_mut().push((t.into(), m.into()))));
        GuiWin_winMain();
        let mut g = theGui();
        g.commandShow = SW_SHOWNORMAL;
        GuiWin_initialize1(&n);
        GuiWin_initialize2();
        f();
    }).unwrap().join().unwrap()
}
pub fn mensajes() -> Vec<(String, String)> { MENSAJES.with(|x| std::mem::take(&mut *x.borrow_mut())) }
/// Atiende todo lo que haya en la cola, sin esperar.
pub fn vacia() {
    unsafe {
        let mut m: MSG = std::mem::zeroed();
        let mut n = 0;
        while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 && n < 5000 { XtDispatchEvent(&m); n += 1 }
        assert!(n < 5000, "la cola no se vacía");
    }
}
/// La ventana de verdad, en coordenadas de su madre: x, y, ancho, alto.
pub fn sitio(o: GuiObject) -> [i32; 4] {
    unsafe {
        let mut r: RECT = std::mem::zeroed();
        GetWindowRect(o.window, &mut r);
        let mut p = POINT { x: r.left, y: r.top };
        ScreenToClient(o.parent.window, &mut p);
        [p.x, p.y, r.right - r.left, r.bottom - r.top]
    }
}
pub fn modelo(o: GuiObject) -> [i32; 4] { [o.x, o.y, o.width, o.height] }
pub fn titulo(h: HWND) -> String { let mut b = [0u16; 500]; unsafe { GetWindowTextW(h, b.as_mut_ptr(), 500); } de_w(&b) }
pub fn visible(o: GuiObject) -> bool { unsafe { IsWindowVisible(o.window) != 0 } }
pub fn envia(h: HWND, m: u32, a: usize, b: isize) -> isize { unsafe { SendMessageW(h, m, a, b) } }
pub fn orden(o: GuiObject, aviso: u32) { envia(o.parent.window, WM_COMMAND, 1 | (aviso as usize) << 16, o.window as isize); }
/// Windows avisa a la dueña del menú: la ventana o, en los menús sueltos, su barra.
pub fn elige(item: GuiObject) {
    let mut o = item.parent;
    while o.si() && !(o.es(xmRowColumn) && !o.window.is_null()) { o = o.parent }
    let o = if o.si() { o } else { item.shell };
    envia(o.window, WM_COMMAND, item.nat.id, 0);
}
pub fn teclas(pulsadas: &[u16]) { let mut t = [0u8; 256]; for k in pulsadas { t[*k as usize] = 0x80 } unsafe { SetKeyboardState(t.as_ptr()); } }
/// Una tecla por el camino del bucle principal.
pub fn pulsa(h: HWND, tecla: u16, modificadores: &[u16]) {
    teclas(modificadores);
    unsafe { let mut m: MSG = std::mem::zeroed(); m.hwnd = h; m.message = WM_KEYDOWN; m.wParam = tecla as usize; m.lParam = 1; XtDispatchEvent(&m); }
    teclas(&[]);
}
pub fn menu(m: HMENU) -> Vec<(String, u32)> {
    unsafe {
        (0..GetMenuItemCount(m)).map(|i| {
            let mut b = [0u16; 300];
            let mut info: MENUITEMINFOW = std::mem::zeroed();
            info.cbSize = size_of::<MENUITEMINFOW>() as u32;
            info.fMask = MIIM_STRING | MIIM_STATE | MIIM_FTYPE;
            info.dwTypeData = b.as_mut_ptr();
            info.cch = 299;
            GetMenuItemInfoW(m, i as u32, 1, &mut info);
            (if info.fType & MFT_SEPARATOR != 0 { "---".into() } else { de_w(&b) }, info.fState & (MFS_GRAYED | MFS_CHECKED))
        }).collect()
    }
}
/// El color de un píxel de una ventana ya pintada, leído de su propio contexto.
pub fn pixel(h: HWND, x: i32, y: i32) -> u32 { unsafe { let dc = GetDC(h); let c = GetPixel(dc, x, y); ReleaseDC(h, dc); c } }
/// Un registro de sucesos que se puede llevar dentro de las funciones.
#[derive(Clone, Default)]
pub struct Registro(pub std::rc::Rc<RefCell<Vec<String>>>);
impl Registro {
    pub fn di(&self, s: impl Into<String>) { self.0.borrow_mut().push(s.into()) }
    pub fn saca(&self) -> Vec<String> { std::mem::take(&mut *self.0.borrow_mut()) }
}

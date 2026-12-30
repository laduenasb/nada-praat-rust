# SPDX-License-Identifier: GPL-3.0-or-later
"""Lanza Praat.exe o el praat.exe de Rust en un escritorio oculto y lee sus ventanas: menús, controles, textos, sitios y capturas.
No guarda, no imprime, no suena, no toca el portapapeles y al salir cierra solo el proceso que ha abierto."""
import ctypes as C, os, struct, time, zlib
os.environ['NADA_SIN_AUDIO'] = '1'
from ctypes import wintypes as W
u, k, g = C.WinDLL('user32', use_last_error=True), C.WinDLL('kernel32', use_last_error=True), C.WinDLL('gdi32')
H = W.HANDLE
def firma(f, r, *a): f.restype, f.argtypes = r, a
for n in 'TerminateProcess WaitForSingleObject CloseHandle GetExitCodeProcess'.split(): getattr(k, n).argtypes = {'T': [H, W.UINT], 'W': [H, W.DWORD], 'C': [H], 'G': [H, C.POINTER(W.DWORD)]}[n[0]]
firma(u.CreateDesktopW, H, W.LPCWSTR, C.c_void_p, C.c_void_p, W.DWORD, W.DWORD, C.c_void_p)
firma(u.SetThreadDesktop, W.BOOL, H); firma(u.CloseDesktop, W.BOOL, H)
firma(u.SendMessageTimeoutW, C.c_ssize_t, H, W.UINT, C.c_size_t, C.c_ssize_t, W.UINT, W.UINT, C.POINTER(C.c_size_t))
firma(u.PostMessageW, W.BOOL, H, W.UINT, C.c_size_t, C.c_ssize_t)
for n in 'GetMenu GetParent GetWindow'.split(): getattr(u, n).restype = H
u.GetMenu.argtypes = [H]; u.GetWindow.argtypes = [H, W.UINT]
firma(u.GetSubMenu, H, H, C.c_int); firma(u.GetMenuItemCount, C.c_int, H)
firma(u.GetMenuStringW, C.c_int, H, W.UINT, W.LPWSTR, C.c_int, W.UINT); firma(u.GetMenuState, W.UINT, H, W.UINT, W.UINT); firma(u.GetMenuItemID, W.UINT, H, C.c_int)
firma(u.GetClassNameW, C.c_int, H, W.LPWSTR, C.c_int); firma(u.GetWindowRect, W.BOOL, H, C.POINTER(W.RECT)); firma(u.ScreenToClient, W.BOOL, H, C.POINTER(W.POINT)); firma(u.GetClientRect, W.BOOL, H, C.POINTER(W.RECT))
firma(u.GetWindowLongW, W.LONG, H, C.c_int); firma(u.IsWindowVisible, W.BOOL, H); firma(u.IsWindowEnabled, W.BOOL, H); firma(u.GetWindowThreadProcessId, W.DWORD, H, C.POINTER(W.DWORD))
firma(u.PrintWindow, W.BOOL, H, H, W.UINT); firma(u.GetDC, H, H); firma(u.ReleaseDC, C.c_int, H, H); firma(u.IsWindow, W.BOOL, H)
firma(g.CreateCompatibleDC, H, H); firma(g.CreateDIBSection, H, H, C.c_void_p, W.UINT, C.POINTER(C.c_void_p), H, W.DWORD); firma(g.SelectObject, H, H, H); firma(g.DeleteObject, W.BOOL, H); firma(g.DeleteDC, W.BOOL, H)
ENUM = C.WINFUNCTYPE(W.BOOL, H, W.LPARAM); firma(u.EnumWindows, W.BOOL, ENUM, W.LPARAM); firma(u.EnumChildWindows, W.BOOL, H, ENUM, W.LPARAM); firma(u.EnumDesktopWindows, W.BOOL, H, ENUM, W.LPARAM)
u.SetProcessDpiAwarenessContext.argtypes = [C.c_void_p]
firma(k.CreateJobObjectW, H, C.c_void_p, W.LPCWSTR); firma(k.SetInformationJobObject, W.BOOL, H, C.c_int, C.c_void_p, W.DWORD); firma(k.AssignProcessToJobObject, W.BOOL, H, H); k.ResumeThread.argtypes = [H]
class SI(C.Structure): _fields_ = [('cb', W.DWORD), ('r', W.LPWSTR), ('desk', W.LPWSTR), ('t', W.LPWSTR)] + [(x, W.DWORD) for x in 'x y xs ys xc yc fa fl'.split()] + [('sw', W.WORD), ('cb2', W.WORD), ('r2', C.c_void_p), ('i', H), ('o', H), ('e', H)]
class PI(C.Structure): _fields_ = [('p', H), ('t', H), ('pid', W.DWORD), ('tid', W.DWORD)]
WM_COMMAND, WM_CLOSE = 0x111, 0x10
# En Windows, `\t` separa el título de su atajo.
class Programa:
    def __init__(self, exe, args, nombre):
        self.n = f'NadaComparar-{os.getpid()}-{nombre}'
        self.d = u.CreateDesktopW(self.n, None, None, 0, 0x10000000, None)
        assert self.d
        s, p = SI(), PI(); s.cb = C.sizeof(s); s.desk = self.n
        orden = C.create_unicode_buffer(' '.join(['"%s"' % exe] + args))
        assert k.CreateProcessW(exe, orden, None, None, False, 0x08000004, None, None, C.byref(s), C.byref(p)), C.get_last_error()
        # Un trabajo que cierra el programa aunque esta prueba se interrumpa.
        self.j = k.CreateJobObjectW(None, None); l = C.create_string_buffer(144); struct.pack_into('<I', l, 16, 0x2000)
        assert k.SetInformationJobObject(self.j, 9, l, 144) and k.AssignProcessToJobObject(self.j, p.p), C.get_last_error()
        k.ResumeThread(p.t)
        self.p = p; assert u.SetThreadDesktop(self.d), C.get_last_error()
    def cierra(self):
        k.TerminateProcess(self.p.p, 0); k.WaitForSingleObject(self.p.p, 5000)
        k.CloseHandle(self.p.p); k.CloseHandle(self.p.t)
    def __enter__(self): return self
    def __exit__(self, *a): self.cierra()
    def vivo(self): c = W.DWORD(); k.GetExitCodeProcess(self.p.p, C.byref(c)); return c.value == 259
    def tapa(self):
        """Las ventanas de fuera visibles: {título: hwnd}; la última creada va delante."""
        r = []
        def f(h, _):
            pid = W.DWORD(); u.GetWindowThreadProcessId(h, C.byref(pid))
            if pid.value == self.p.pid and u.IsWindowVisible(h): r.append((texto(h), h))
            return True
        u.EnumDesktopWindows(self.d, ENUM(f), 0)
        return r
    def ventana(self, titulo, espera=60):
        t = time.time()
        while time.time() - t < espera:
            for a, h in self.tapa():
                if a == titulo or titulo.endswith('*') and a.startswith(titulo[:-1]): return h
            assert self.vivo(), 'el programa se ha cerrado'
            time.sleep(.05)
        raise SystemExit(f'no sale la ventana {titulo!r}: {[a for a, _ in self.tapa()]}')
    def calma(self, h):
        """Espera a que el programa haya atendido todo lo anterior."""
        for _ in range(3): envia(h, 0, 0, 0, 60000)
def envia(h, m, a=0, b=0, espera=10000):
    r = C.c_size_t(); ok = u.SendMessageTimeoutW(h, m, a, b, 2, espera, C.byref(r))
    return r.value if ok else None
def texto(h):
    b = C.create_unicode_buffer(4000)
    r = C.c_size_t(); u.SendMessageTimeoutW(h, 13, 4000, C.addressof(b), 2, 3000, C.byref(r))
    return b.value
def clase(h): b = C.create_unicode_buffer(200); u.GetClassNameW(h, b, 200); return b.value
def sitio(h, madre=None):
    r = W.RECT(); u.GetWindowRect(h, C.byref(r)); p = W.POINT(r.left, r.top)
    if madre: u.ScreenToClient(madre, C.byref(p))
    return p.x, p.y, r.right - r.left, r.bottom - r.top
def hijas(h):
    r = []; x = u.GetWindow(h, 5)
    while x: r.append(x); x = u.GetWindow(x, 2)
    return r[::-1]
def arbol(h, prof=0, solo_visibles=True):
    r = []
    for x in hijas(h):
        if solo_visibles and not u.IsWindowVisible(x): continue
        r.append((prof, clase(x), texto(x), sitio(x, h), bool(u.IsWindowEnabled(x)), x)); r += arbol(x, prof + 1, solo_visibles)
    return r
def menu(m, camino=()):
    r = []
    for i in range(max(0, u.GetMenuItemCount(m))):
        b = C.create_unicode_buffer(500); u.GetMenuStringW(m, i, b, 500, 0x400)
        e = u.GetMenuState(m, i, 0x400); s = u.GetSubMenu(m, i)
        r.append((camino, b.value if not e & 0x800 or s else '---', ('apagado ' if e & 3 else '') + ('marcado' if e & 8 and not s else ''), None if s else u.GetMenuItemID(m, i)))
        if s: r += menu(s, camino + (b.value,))
    return r
def menus(h): return menu(u.GetMenu(h))
def elige(p, h, *camino):
    """La orden de un menú por sus títulos, sin la parte del atajo."""
    for c, t, e, i in menus(h):
        if t.split('\t')[0].strip() == camino[-1] and all(x in [y.split('\t')[0].strip() for y in c] for x in camino[:-1]) and i is not None:
            u.PostMessageW(h, WM_COMMAND, i, 0); time.sleep(.15); return
    raise SystemExit(f'no hay menú {camino}')
def pulsa(p, h, titulo, n=0):
    b = [x for x in arbol(h) if x[2] == titulo and x[1] == 'Button']
    assert b, f'no hay botón {titulo}'
    x = b[n][5]; u.PostMessageW(u.GetAncestor(x, 1), WM_COMMAND, u.GetDlgCtrlID(x) & 0xFFFF, x); time.sleep(.15)
def abre_menu(p, boton):
    """Las líneas del menú que cuelga de un botón. Lo abre, lo lee y lo cierra sin elegir nada."""
    u.PostMessageW(boton, 0x201, 1, 5 | 5 << 16)
    for _ in range(60):
        time.sleep(.05); v = []
        def f(h, _):
            q = W.DWORD(); u.GetWindowThreadProcessId(h, C.byref(q))
            if clase(h) == '#32768' and q.value == p.p.pid and u.IsWindowVisible(h): v.append(h)
            return True
        u.EnumDesktopWindows(p.d, ENUM(f), 0)
        if v: break
    else: return [((), 'no se abre', '', None)]
    m = menu(envia(v[0], 0x1E1)); u.PostMessageW(v[0], 0x100, 27, 1)
    for _ in range(60):
        if not u.IsWindow(v[0]) or not u.IsWindowVisible(v[0]): break
        time.sleep(.05)
    return m
def boton(h, titulo): return next(x[5] for x in arbol(h) if x[1] == 'Button' and x[2].strip('\u202f ').rstrip('> ') == titulo)
def elige_boton(p, h, b, *camino):
    """Una orden de los menús dinámicos."""
    b = boton(h, b)
    for c, t, e, i in abre_menu(p, b):
        if t.split('\t')[0] == camino[-1] and i is not None: u.PostMessageW(u.GetParent(b), WM_COMMAND, i, 0); time.sleep(.15); return
    raise SystemExit(f'no hay menú {camino}')
u.GetAncestor.restype = H; u.GetAncestor.argtypes = [H, W.UINT]; u.GetDlgCtrlID.argtypes = [H]
def captura(h, modo=2):
    """Los píxeles de una ventana o un control: ancho, alto, bytes RGB por filas."""
    _, _, a, b = sitio(h); dc = u.GetDC(None); m = g.CreateCompatibleDC(dc); q = C.c_void_p()
    i = C.create_string_buffer(struct.pack('<IiiHHIIiiII', 40, a, -b, 1, 32, 0, 0, 0, 0, 0, 0))
    bm = g.CreateDIBSection(m, i, 0, C.byref(q), None, 0); v = g.SelectObject(m, bm)
    u.PrintWindow(h, m, modo); g.GdiFlush(); z = C.string_at(q, a * b * 4)
    g.SelectObject(m, v); g.DeleteObject(bm); g.DeleteDC(m); u.ReleaseDC(None, dc)
    r = bytearray(a * b * 3); r[0::3], r[1::3], r[2::3] = z[2::4], z[1::4], z[0::4]
    return a, b, bytes(r)
def png(ruta, c):
    a, b, z = c; t = lambda n, d: struct.pack('>I', len(d)) + n + d + struct.pack('>I', zlib.crc32(n + d))
    open(ruta, 'wb').write(b'\x89PNG\r\n\x1a\n' + t(b'IHDR', struct.pack('>IIBBBBB', a, b, 8, 2, 0, 0, 0)) + t(b'IDAT', zlib.compress(b''.join(b'\0' + z[i * a * 3:(i + 1) * a * 3] for i in range(b)))) + t(b'IEND', b''))
RAIZ = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *['..'] * 5))
# Un tope de memoria para esta prueba y los programas que abre.
import sys; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), *['..'] * 3)); import tope; tope.pon()
PRUEBAS = 'D:/Nada-pruebas/lead-ventanas'
def praat(nombre='praat'):
    # El de la raíz, compilado con FMA: el mismo con que se comparan los otros crates. El de Laboratorio/Herramientas no lleva FMA y redondea distinto.
    # Si la persona tiene su Praat abierto, no se hace nada.
    v = []; u.EnumWindows(ENUM(lambda h, _: v.append(texto(h)) or True), 0)
    if 'Praat Objects' in v: raise SystemExit('hay un Praat abierto: se deja en paz')
    os.makedirs(PRUEBAS + '/pref', exist_ok=True)
    return Programa(os.path.join(RAIZ, 'Praat.exe'), ['--pref-dir=' + PRUEBAS.replace('/', '\\') + '\\pref', '--no-plugins'], nombre)
def rust(nombre='rust'):
    return Programa(os.path.join(os.environ.get('CARGO_TARGET_DIR', 'D:/Rust/obra/nada-ventanas'), 'release', 'praat.exe').replace('/', '\\'), [], nombre)

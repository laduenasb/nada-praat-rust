"""Tope de memoria para las pruebas: ni Praat ni praat-rust pueden dejar sin memoria al PC.
Uso: python tope.py <pid de Windows> [GB por programa] [GB en total]   (mete ese proceso y todo lo que lance)
o, desde otro script: import tope; tope.pon ()"""
import ctypes, sys
from ctypes import wintypes as w

class Basico(ctypes.Structure):
    _fields_ = [('a', ctypes.c_int64), ('b', ctypes.c_int64), ('LimitFlags', w.DWORD), ('c', ctypes.c_size_t), ('d', ctypes.c_size_t),
                ('e', w.DWORD), ('f', ctypes.c_size_t), ('g', w.DWORD), ('h', w.DWORD)]
class Extendido(ctypes.Structure):
    _fields_ = [('basico', Basico), ('io', ctypes.c_uint64 * 6), ('proceso', ctypes.c_size_t), ('total', ctypes.c_size_t), ('p', ctypes.c_size_t), ('q', ctypes.c_size_t)]

def pon(pid=None, proceso=2.5, total=4.0):
    k = ctypes.WinDLL('kernel32', use_last_error=True)
    k.CreateJobObjectW.restype = k.OpenProcess.restype = k.GetCurrentProcess.restype = w.HANDLE
    k.CreateJobObjectW.argtypes = [w.LPVOID, w.LPCWSTR]; k.OpenProcess.argtypes = [w.DWORD, w.BOOL, w.DWORD]
    k.SetInformationJobObject.argtypes = [w.HANDLE, ctypes.c_int, w.LPVOID, w.DWORD]; k.AssignProcessToJobObject.argtypes = [w.HANDLE, w.HANDLE]
    j = k.CreateJobObjectW(None, None)
    x = Extendido(); x.basico.LimitFlags = 0x100 | 0x200   # PROCESS_MEMORY | JOB_MEMORY
    x.proceso = int(proceso * 2**30); x.total = int(total * 2**30)
    h = k.OpenProcess(0x0101, False, pid) if pid else k.GetCurrentProcess()   # SET_QUOTA | TERMINATE
    if not (j and h and k.SetInformationJobObject(j, 9, ctypes.byref(x), ctypes.sizeof(x)) and k.AssignProcessToJobObject(j, h)):
        raise ctypes.WinError(ctypes.get_last_error())

if __name__ == '__main__': pon(int(sys.argv[1]), *map(float, sys.argv[2:4]))

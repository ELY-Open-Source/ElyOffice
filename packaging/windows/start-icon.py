"""start-icon.py <exe> <ico>: fails unless the program carries that icon."""
import ctypes
import os
import struct
import sys
from ctypes import wintypes

ICON, GROUP = 3, 14
AS_DATA = 2
kernel = ctypes.WinDLL("kernel32", use_last_error=True)
kernel.LoadLibraryExW.restype = wintypes.HMODULE
kernel.LoadLibraryExW.argtypes = [wintypes.LPCWSTR, wintypes.HANDLE, wintypes.DWORD]
kernel.FreeLibrary.argtypes = [wintypes.HMODULE]
kernel.FindResourceW.restype = wintypes.HANDLE
kernel.FindResourceW.argtypes = [wintypes.HMODULE, ctypes.c_void_p, ctypes.c_void_p]
kernel.LoadResource.restype = wintypes.HANDLE
kernel.LoadResource.argtypes = [wintypes.HMODULE, wintypes.HANDLE]
kernel.LockResource.restype = ctypes.c_void_p
kernel.LockResource.argtypes = [wintypes.HANDLE]
kernel.SizeofResource.argtypes = [wintypes.HMODULE, wintypes.HANDLE]


def embedded(exe):
    """The pictures of the program's icon 1; none without one."""
    module = kernel.LoadLibraryExW(os.path.abspath(exe), None, AS_DATA)
    if not module:
        raise ctypes.WinError(ctypes.get_last_error())

    def read(kind, name):
        found = kernel.FindResourceW(module, name, kind)
        if not found:
            return None
        data = kernel.LockResource(kernel.LoadResource(module, found))
        return ctypes.string_at(data, kernel.SizeofResource(module, found))

    try:
        group = read(GROUP, 1)
        if group is None:
            return []
        count = struct.unpack_from("<H", group, 4)[0]
        return [read(ICON, struct.unpack_from("<H", group, 18 + 14 * at)[0]) for at in range(count)]
    finally:
        kernel.FreeLibrary(module)


def pictures(path):
    with open(path, "rb") as file:
        ico = file.read()
    count = struct.unpack_from("<H", ico, 4)[0]
    spans = [struct.unpack_from("<II", ico, 14 + 16 * at) for at in range(count)]
    return [ico[start : start + size] for size, start in spans]


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: start-icon.py <exe> <ico>")
    if not pictures(sys.argv[2]) or embedded(sys.argv[1]) != pictures(sys.argv[2]):
        sys.exit(f"start-icon.py: {sys.argv[1]} does not carry {sys.argv[2]}")

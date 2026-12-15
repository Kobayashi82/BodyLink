"""foto_sam.py <nombre>: guarda el objeto de Sam en DS2 (los primeros 16 KB) para comparar; compara: foto_sam.py comparar a b c d"""
import ctypes as C, ctypes.wintypes as W, subprocess, struct, sys, json
import os; S=os.path.dirname(os.path.abspath(__file__))
if sys.argv[1]=='comparar':
    f=[open(f"{S}/sam_{n}.bin",'rb').read() for n in sys.argv[2:]]
    pie=[f[0],f[2]]; veh=[f[1],f[3]]
    for o in range(0,min(map(len,f)),8):
        a=[struct.unpack_from('<Q',x,o)[0] for x in f]
        if a[0]==a[2] and a[1]==a[3] and a[0]!=a[1] and (a[0]==0 or a[1]==0):
            print(hex(o),[hex(x) for x in a])
    sys.exit()
k=C.WinDLL('kernel32',use_last_error=True)
pid=int(subprocess.run(['powershell','-NoProfile','-Command','(Get-Process DS2).Id'],capture_output=True,text=True).stdout.strip())
h=k.OpenProcess(0x0010|0x1000,False,pid)
class ME(C.Structure): _fields_=[('dwSize',W.DWORD),('a',W.DWORD),('b',W.DWORD),('c',W.DWORD),('d',W.DWORD),('modBaseAddr',C.c_void_p),('s',W.DWORD),('hm',W.HMODULE),('n',C.c_wchar*256),('p',C.c_wchar*260)]
snap=k.CreateToolhelp32Snapshot(0x18,pid); m=ME(); m.dwSize=C.sizeof(ME); k.Module32FirstW(snap,C.byref(m)); base=m.modBaseAddr
def rd(a,n):
    b=C.create_string_buffer(n); r=C.c_size_t(); ok=k.ReadProcessMemory(h,C.c_void_p(a),b,n,C.byref(r)); return b.raw[:r.value] if ok or r.value else b''
def q(a): return struct.unpack('<Q',rd(a,8))[0]
j=q(q(q(q(base+0x0623DF40)+0x40))+0x48)
d=b''.join(rd(j+o,0x1000) for o in range(0,0x4000,0x1000))
open(f"{S}/sam_{sys.argv[1]}.bin",'wb').write(d)
print(sys.argv[1],'jugador',hex(j),'leídos',len(d),'pos',struct.unpack_from('<3d',d,0xe8))

import ctypes as C, ctypes.wintypes as W, subprocess, struct, sys, time, pickle, os
S=os.path.dirname(os.path.abspath(__file__))
k=C.WinDLL('kernel32',use_last_error=True)
pid=int(subprocess.run(['powershell','-NoProfile','-Command','(Get-Process DS2).Id'],capture_output=True,text=True).stdout.strip())
h=k.OpenProcess(0x0010|0x1000,False,pid)
class ME(C.Structure): _fields_=[('dwSize',W.DWORD),('a',W.DWORD),('b',W.DWORD),('c',W.DWORD),('d',W.DWORD),('modBaseAddr',C.c_void_p),('s',W.DWORD),('hm',W.HMODULE),('n',C.c_wchar*256),('p',C.c_wchar*260)]
snap=k.CreateToolhelp32Snapshot(0x18,pid); m=ME(); m.dwSize=C.sizeof(ME); k.Module32FirstW(snap,C.byref(m)); base=m.modBaseAddr
def rd(a,n):
    b=C.create_string_buffer(n); r=C.c_size_t(); k.ReadProcessMemory(h,C.c_void_p(a),b,n,C.byref(r)); return b.raw[:r.value]
def q(a):
    b=rd(a,8); return struct.unpack('<Q',b)[0] if len(b)==8 else 0
j=q(q(q(q(base+0x0623DF40)+0x40))+0x48)
obj=b''.join(rd(j+o,0x1000) for o in range(0,0x6000,0x1000))
ptrs=[o for o in range(0,len(obj)-7,8) if 0x10000<struct.unpack_from('<Q',obj,o)[0]<0x7FFFFFFFFFFF and not base<=struct.unpack_from('<Q',obj,o)[0]<base+0x10000000]
serie=[]; t0=time.time()
while time.time()-t0<int(sys.argv[1]):
    o2=b''.join(rd(j+o,0x1000) for o in range(0,0x6000,0x1000))
    d={'sam':o2}
    for o in ptrs:
        p=struct.unpack_from('<Q',o2,o)[0]
        if 0x10000<p<0x7FFFFFFFFFFF: d[o]=rd(p,0x1000)
    serie.append((time.time()-t0,struct.unpack_from('<3d',o2,0xe8),d)); time.sleep(2)
pickle.dump(serie,open(S+'/sam_serie.pkl','wb')); print(len(serie),'lecturas')

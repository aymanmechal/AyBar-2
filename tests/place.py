
import ctypes, subprocess, sys, time, os, functools
from ctypes import wintypes
from pathlib import Path
print=functools.partial(print,flush=True)
u=ctypes.WinDLL('user32',use_last_error=True); a=ctypes.WinDLL('advapi32',use_last_error=True); k=ctypes.WinDLL('kernel32',use_last_error=True)
WPF="Add-Type -AssemblyName PresentationFramework; $w=New-Object Windows.Window; $w.Title='FEN-WPF'; $w.Width=600; $w.Height=400; $w.ShowDialog()"
WIN="Add-Type -AssemblyName System.Windows.Forms; $f=New-Object Windows.Forms.Form; $f.Text='FEN-FORMS'; $f.Width=600; $f.Height=400; [Windows.Forms.Application]::Run($f)"
def find(t,s=25):
    e=time.time()+s
    while time.time()<e:
        h=u.FindWindowW(None,t)
        if h and u.IsWindowVisible(h): return h
        time.sleep(0.2)
    return 0
level=lambda: subprocess.run('whoami /groups',capture_output=True,text=True).stdout.split('Mandatory Label\\')[-1].split('  ')[0]
OUT=Path(sys.argv[2]).resolve(); OUT.mkdir(exist_ok=True); sh=ctypes.windll.shell32
pr=[subprocess.Popen(['powershell','-NoProfile','-STA','-Command',c],creationflags=0x08000000) for c in (WPF,WIN)]
print('BANC fenetres',find('FEN-WPF'),find('FEN-FORMS'),level())
for c,t in ((WPF.replace('FEN-WPF','BAS-WPF'),'BAS-WPF'),(WIN.replace('FEN-FORMS','BAS-FORMS'),'BAS-FORMS')):
    f=OUT/(t+'.ps1'); f.write_text(c); sh.ShellExecuteW(None,'open','powershell.exe',f'-NoProfile -STA -ExecutionPolicy Bypass -File "{f}"',None,7); h=find(t); time.sleep(1); print('BANC lancee reduite',t,'reduite',u.IsIconic(h))
sh.ShellExecuteW(None,'open','charmap.exe',None,None,7); time.sleep(3); h=u.FindWindowW(None,'Character Map'); print('BANC lancee reduite charmap',h,u.IsIconic(h))
# ce programme descend au niveau d'AyBar : « moyen »
class SA(ctypes.Structure): _fields_=[('Sid',ctypes.c_void_p),('Attributes',wintypes.DWORD)]
tok=wintypes.HANDLE(); k.GetCurrentProcess.restype=wintypes.HANDLE; a.OpenProcessToken.argtypes=[wintypes.HANDLE,wintypes.DWORD,ctypes.c_void_p]
print('BANC jeton',a.OpenProcessToken(k.GetCurrentProcess(),0x80|0x8,ctypes.byref(tok)))
sid=ctypes.c_void_p(); a.ConvertStringSidToSidW('S-1-16-8192',ctypes.byref(sid)); sa=SA(sid,0x20); a.SetTokenInformation.argtypes=[wintypes.HANDLE,ctypes.c_int,ctypes.c_void_p,wintypes.DWORD]
print('BANC abaisse',a.SetTokenInformation(tok,25,ctypes.byref(sa),ctypes.sizeof(sa)+a.GetLengthSid(sid)),ctypes.get_last_error(),level())
for t in ('FEN-WPF','FEN-FORMS'):
    h=u.FindWindowW(None,t)
    for n,f in [('ShowWindowAsync 7',lambda: u.ShowWindowAsync(h,7)),('ShowWindow 7',lambda: u.ShowWindow(h,7)),('SC_MINIMIZE',lambda: u.PostMessageW(h,0x112,0xF020,0)),('SetWindowPos',lambda: u.SetWindowPos(h,0,33,44,500,300,0x14))]:
        ctypes.set_last_error(0); r=f(); e=ctypes.get_last_error(); time.sleep(1.2); ic=u.IsIconic(h); x=wintypes.RECT(); u.GetWindowRect(h,ctypes.byref(x)); print('BANC',t,n,'retour',r,'erreur',e,'reduite',ic,'x',x.left)
        if ic: u.ShowWindowAsync(h,9); time.sleep(1); print('BANC    rendue',not u.IsIconic(h))
os._exit(0)

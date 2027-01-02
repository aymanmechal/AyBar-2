"""Essai à deux écrans (GitHub Actions, écran virtuel) : une barre par écran, chacune la sienne.
Ne pas lancer sur un poste utilisé : la souris est prise."""
import ctypes, json, os, psutil, subprocess, sys, time
from ctypes import wintypes
from pathlib import Path
from PIL import ImageGrab

EXE, OUT = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
OUT.mkdir(parents=True, exist_ok=True)
u = ctypes.windll.user32
u.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
ZONES, DIR = OUT / 'zones.txt', OUT / 'reglages'; DIR.mkdir(exist_ok=True)
bad = []
def check(name, ok, info=''):
    print(('✓ ' if ok else '✗ ') + name + (f'   {info}' if info and not ok else ''), flush=True)
    if not ok: bad.append(name)
def until(f, s=6):
    end = time.time() + s
    while time.time() < end:
        try:
            if v := f(): return v
        except Exception: pass
        time.sleep(0.1)
def screens():
    l = []; F = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HANDLE, wintypes.HDC, ctypes.POINTER(wintypes.RECT), wintypes.LPARAM)
    u.EnumDisplayMonitors(None, None, F(lambda m, d, r, p: l.append((r[0].left, r[0].top, r[0].right, r[0].bottom)) or True), 0)
    return sorted(l, key=lambda r: (r[0], r[1]) != (0, 0))
def zones(where): return [(a, int(x), int(y)) for n, a, x, y in (l.split('\t') for l in ZONES.read_text(encoding='utf8').splitlines()) if n == where]
def inside(z, s): return s[0] <= z[1] < s[2] and s[1] <= z[2] < s[3]
def on(s, where='barre'): return [z for z in zones(where) if inside(z, s)]
def has(s, act, where='barre'): return next((z for z in on(s, where) if z[0].startswith(act)), None)
def click(z):  # la barre ou un panneau bouge (`.bouge`, 2 s au plus) : attendre, puis reprendre la place de la même case
    end = time.time() + 2
    while ZONES.with_suffix('.bouge').exists() and time.time() < end: time.sleep(0.03)
    same = z[0] and until(lambda: [q for q in (l.split('\t') for l in ZONES.read_text(encoding='utf8').splitlines()) if q[1] == z[0]], 1)
    if same: z = min(((q[1], int(q[2]), int(q[3])) for q in same), key=lambda q: abs(q[1] - z[1]) + abs(q[2] - z[2]))
    u.SetCursorPos(z[1], z[2]); u.mouse_event(1, 1, 0, 0, 0); time.sleep(0.15); u.mouse_event(2, 0, 0, 0, 0); time.sleep(0.05); u.mouse_event(4, 0, 0, 0, 0); time.sleep(0.8)
def shot(n): ImageGrab.grab(all_screens=True).save(OUT / f'{n}.png')
def bars(c):
    l = []; F = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)
    def each(h, _):
        b = ctypes.create_unicode_buffer(64); u.GetClassNameW(h, b, 64)
        if b.value == c and u.IsWindowVisible(h): r = wintypes.RECT(); u.GetWindowRect(h, ctypes.byref(r)); l.append((r.left, r.top, r.right, r.bottom))
        return True
    u.EnumWindows(F(each), 0); return l

S = until(lambda: (s := screens()) and len(s) > 1 and s, 20) or screens()
print('écrans', S)
check('deux écrans', len(S) > 1, S)
if len(S) < 2: sys.exit(1)
A, B = S[0], S[1]
# sans Everything : son installeur passe devant et ferme le panneau ouvert ; `reel.py` l'essaie déjà
(DIR / 'reglages.json').write_text(json.dumps({'mode': 'clair', 'morning': False, 'replace': True, 'everything': False, 'tiles': ['start', 'apps', 'now', 'deck', 'notes', 'system', 'clock'], 'deck': [{'id': 'e1', 'label': 'Jeu', 'icon': 'manette', 'color': '#3478f6', 'mood': {'veil': 2, 'panels': [['timer', B[0] + 40, B[1] + 40]]}}], 'bars': {f'{B[0]},{B[1]}': ['start', 'apps', 'monitor', 'time', 'clock']}}), encoding='utf8')
p = subprocess.Popen([str(EXE)], env={**os.environ, 'AYBAR_DIR': str(DIR), 'AYBAR_ZONES': str(ZONES)})
check('une barre par écran', until(lambda: has(A, 'Open(Start)') and has(B, 'Open(Start)'), 15)); time.sleep(3); shot('01-deux-barres')
check('barres de Windows cachées', not bars('Shell_SecondaryTrayWnd'), bars('Shell_SecondaryTrayWnd'))
# Explorer remontre parfois sa barre un instant : elle ne doit jamais se voir
def alpha(c): h = u.FindWindowW(c, None); a = ctypes.c_ubyte(255); f = wintypes.DWORD(); return a.value if not u.GetLayeredWindowAttributes(h, None, ctypes.byref(a), ctypes.byref(f)) else a.value
def strip(): return ImageGrab.grab((B[0] + 2, B[3] - 42, B[0] + 90, B[3] - 2), all_screens=True).tobytes()
sec = u.FindWindowW('Shell_SecondaryTrayWnd', None); proc = psutil.Process(p.pid); before = strip(); proc.suspend()
# AyBar la met en masquage automatique : elle dort sous le bord, il faut la remonter dans l'écran
def raise_bar(): u.ShowWindow(sec, 8); r = wintypes.RECT(); u.GetWindowRect(sec, ctypes.byref(r)); u.SetWindowPos(sec, ctypes.c_void_p(-1), B[0], B[3] - (r.bottom - r.top), 0, 0, 0x11); time.sleep(0.8); u.GetWindowRect(sec, ctypes.byref(r)); return r.left, r.top, r.right, r.bottom, bool(u.IsWindowVisible(sec))
print('barre remontée :', raise_bar()); seen = strip(); shot('01b-barre-windows-forcee'); u.SetLayeredWindowAttributes(sec, 0, 255, 2); print('opaque :', raise_bar()); full = strip(); shot('01c-temoin'); u.SetLayeredWindowAttributes(sec, 0, 0, 2); proc.resume()
check('barre de Windows transparente sur le second écran', alpha('Shell_SecondaryTrayWnd') == 0, alpha('Shell_SecondaryTrayWnd')); check('remontrée de force, elle ne se voit pas', seen == before); print('témoin : opaque, elle se voit' if full != before else 'témoin sans réponse : même opaque, elle ne se voit pas ici')
check('et AyBar la recache', until(lambda: not bars('Shell_SecondaryTrayWnd'), 4))
check('chacune ses tuiles', has(A, 'Open(Postit)') and not has(B, 'Open(Postit)') and has(B, 'Open(Monitor)') and not has(A, 'Open(Monitor)'))
check('barre en bas du second écran', all(z[2] > B[3] - 140 for z in on(B)), on(B))
click(has(B, 'Open(Agenda)')); shot('02-panneau-ecran-2')
pan = zones('panneau'); check('panneau sur le second écran', pan and all(inside(z, B) for z in pan), pan[:4])
# encore ouvert sur le second : le même bouton du premier doit l'y amener, pas le fermer
click(has(A, 'Open(Agenda)')); pan = zones('panneau'); check('panneau sur le premier écran', pan and all(inside(z, A) for z in pan), pan[:4]); shot('03-panneau-ecran-1')
click((0, (A[0] + A[2]) // 2, (A[1] + A[3]) // 3))
# Windows oublie parfois la place réservée : on l'efface exprès, AyBar doit la reprendre
class MI(ctypes.Structure): _fields_ = [('n', wintypes.DWORD), ('mon', wintypes.RECT), ('work', wintypes.RECT), ('f', wintypes.DWORD)]
u.MonitorFromPoint.restype = wintypes.HANDLE; u.GetMonitorInfoW.argtypes = [wintypes.HANDLE, ctypes.c_void_p]
def room(s): m = MI(); m.n = ctypes.sizeof(m); u.GetMonitorInfoW(u.MonitorFromPoint(wintypes.POINT(s[0] + 5, s[1] + 5), 2), ctypes.byref(m)); return s[3] - m.work.bottom
check('place réservée sur les deux écrans', until(lambda: room(A) > 30 and room(B) > 30, 20), (room(A), room(B)))
u.SystemParametersInfoW(47, 0, ctypes.byref(wintypes.RECT(*B)), 2); print('place effacée :', room(B)); check('place reprise toute seule', until(lambda: room(B) > 30, 20), room(B))
# taille de la barre : la place suit tout de suite, sur les deux écrans, à chaque fois
click(has(A, 'Open(Start)')); click(until(lambda: has(A, 'Open(Settings)', 'panneau'), 5)); click(until(lambda: has(A, 'Tab(0)', 'panneau'), 5)); l = []
for s, px in (('l', 62), ('s', 46), ('m', 54), ('l', 62), ('s', 46), ('m', 54)): click(until(lambda: has(A, f'Set("size", "{s}")', 'panneau'), 5)); until(lambda: room(A) == room(B) == px, 3); l.append((px, room(A), room(B))); time.sleep(1.2)  # le panneau suit la barre : attendre qu'il soit posé
check('taille changée : la place suit', all(p == a == b for p, a, b in l), l); u.keybd_event(27, 0, 0, 0); u.keybd_event(27, 0, 2, 0); time.sleep(0.8)
# petit écran : un panneau très haut rétrécit pour tenir entier
click(has(B, 'Open(Monitor)')); time.sleep(5); shot('09-petit-ecran'); pan = zones('panneau'); check('petit écran : panneau entier', pan and all(inside(z, B) for z in pan) and has(B, 'Open(Lighten)', 'panneau'), pan[:3])
click(has(B, 'Open(Lighten)', 'panneau')); time.sleep(3); shot('10-petit-alleger'); pan = zones('panneau'); check('petit écran : alléger entier', pan and all(inside(z, B) for z in pan), pan[:3]); u.keybd_event(27, 0, 0, 0); u.keybd_event(27, 0, 2, 0); time.sleep(0.8)
# jeu sur l'écran principal : l'autre prend le relais, puis redevient comme avant
sys_exe = sys.executable; film = subprocess.Popen([sys_exe, '-c', f"import tkinter; r = tkinter.Tk(); r.configure(bg='#132'); r.geometry('+{A[0]}+{A[1]}'); r.update(); r.attributes('-fullscreen', True); r.after(200, r.focus_force); r.mainloop()"])
check('relais : ce que le principal montrait passe ici', until(lambda: has(B, 'Open(Postit)') and has(B, 'Open(Todos)') and has(B, 'Open(Time)'), 14), [z[0] for z in on(B)]); time.sleep(1); shot('11-relais')
click(has(B, 'Open(Time)')); check('relais : un clic ici ne le quitte pas', until(lambda: has(B, 'Open(Postit)') and on(B, 'panneau'), 4)); u.keybd_event(27, 0, 0, 0); u.keybd_event(27, 0, 2, 0); time.sleep(4); check('relais : toujours là', has(B, 'Open(Postit)'))
film.kill(); check('jeu fini : la barre habituelle revient', until(lambda: not has(B, 'Open(Postit)') and has(B, 'Open(Monitor)'), 8), [z[0] for z in on(B)]); time.sleep(0.6)
# le même avec Chrome, qui retouche sa fenêtre quand on clique ailleurs
web = subprocess.Popen([r'C:\Program Files\Google\Chrome\Application\chrome.exe', f'--user-data-dir={OUT / "chrome"}', '--no-first-run', '--no-default-browser-check', f'--window-position={A[0]},{A[1]}', '--start-fullscreen', 'data:text/html,<body style=background:purple>'])
def chrome(): return next((r for r in bars('Chrome_WidgetWin_1') if r[0] <= A[0] + 2 and r[1] <= A[1] + 2 and r[2] >= A[2] - 2 and r[3] >= A[3] - 2), None)
check('Chrome en plein écran', until(chrome, 25), bars('Chrome_WidgetWin_1')); check('relais avec Chrome', until(lambda: has(B, 'Open(Postit)'), 12), [z[0] for z in on(B)]); print('Chrome avant le clic :', chrome())
click(has(B, 'Open(Time)')); time.sleep(3); print('Chrome après le clic :', chrome()); check('Chrome : un clic garde le relais', has(B, 'Open(Postit)'), bars('Chrome_WidgetWin_1')); shot('14-relais-chrome')
u.keybd_event(27, 0, 0, 0); u.keybd_event(27, 0, 2, 0); time.sleep(3); check('Chrome : toujours le relais, panneau fermé', has(B, 'Open(Postit)') and not [r for r in bars('AyBar2') if (r[0], r[2]) == (A[0], A[2])], bars('AyBar2')); shot('15-relais-chrome-ferme')
# la barre principale montrée un instant par-dessus la vidéo : le relais reste
wide = lambda: [r for r in bars('AyBar2') if (r[0], r[2]) == (A[0], A[2])]
def edge(): u.SetCursorPos((A[0] + A[2]) // 2, A[3] - 1); u.mouse_event(1, 0, 0, 0, 0)
edge(); check('Chrome : la barre principale se montre', until(wide, 6), bars('AyBar2')); time.sleep(4.5); print('Chrome, barre montrée :', chrome()); check('barre montrée : toujours le relais', has(B, 'Open(Postit)'), [z[0] for z in on(B)]); shot('17-barre-montree')
click(has(A, 'Open(Agenda)')); time.sleep(4.5); print('Chrome, clic sur la barre montrée :', chrome()); check('clic sur la barre montrée : toujours le relais', has(B, 'Open(Postit)') and on(A, 'panneau'), [z[0] for z in on(B)]); shot('18-clic-barre-montree')
u.keybd_event(27, 0, 0, 0); u.keybd_event(27, 0, 2, 0); time.sleep(0.6); u.SetCursorPos((A[0] + A[2]) // 2, A[3] // 3); u.mouse_event(1, 1, 0, 0, 0); time.sleep(4.5); print('Chrome, barre repartie :', chrome()); check('barre repartie : toujours le relais', has(B, 'Open(Postit)'), [z[0] for z in on(B)]); shot('19-barre-repartie')
subprocess.run(['taskkill', '/f', '/im', 'chrome.exe'], capture_output=True); check('Chrome fermé : barre habituelle', until(lambda: not has(B, 'Open(Postit)') and has(B, 'Open(Monitor)'), 10), [z[0] for z in on(B)]); time.sleep(1)
# la barre de relais se voit pendant qu'on la règle
click(has(A, 'Open(Start)')); click(until(lambda: has(A, 'Open(Settings)', 'panneau'), 5)); click(until(lambda: has(A, 'Tab(1)', 'panneau'), 5)); click(until(lambda: has(A, 'TileScreen(2)', 'panneau'), 5))
check('relais : visible pendant le réglage', until(lambda: has(B, 'Open(Postit)'), 4), [z[0] for z in on(B)]); shot('16-relais-reglage')
u.keybd_event(27, 0, 0, 0); u.keybd_event(27, 0, 2, 0); check('réglages fermés : barre habituelle', until(lambda: not has(B, 'Open(Postit)') and has(B, 'Open(Monitor)'), 5), [z[0] for z in on(B)]); time.sleep(0.6)
# une app s'ouvre toujours à sa place : retenue sur le second écran, fermée, rouverte
box = lambda h: (lambda r: (u.GetWindowRect(h, ctypes.byref(r)), (r.left, r.top, r.right - r.left, r.bottom - r.top))[1])(wintypes.RECT())
# sa fenêtre à lui : quand il tarde, celle de devant est une autre
def painted():
    l = []; F = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)
    def each(h, _):
        q = wintypes.DWORD(); u.GetWindowThreadProcessId(h, ctypes.byref(q))
        if u.IsWindowVisible(h) and box(h)[2] > 400 and psutil.Process(q.value).name().lower() == 'mspaint.exe': l.append(h)
        return True
    u.EnumWindows(F(each), 0); return l and l[0]
def paint(): subprocess.Popen(['mspaint.exe']); h = until(painted, 30); check('Paint ouvert', h); time.sleep(2); return h
h = paint(); u.ShowWindow(h, 9); u.SetWindowPos(h, 0, B[0] + 80, B[1] + 70, 760, 520, 4); time.sleep(1.5); want = box(h)
u.SetCursorPos((B[0] + B[2]) // 2, B[1] + 200); until(lambda: not has(B, 'NoticeOff'), 25); time.sleep(0.8)  # un avis qui arrive ou part décale les tuiles
z = next((z for z in on(B) if z[0].startswith('App(') and 'paint' in z[0].lower()), None); print('case :', z); u.SetCursorPos(z[1], z[2]); time.sleep(0.3); u.mouse_event(8, 0, 0, 0, 0); u.mouse_event(16, 0, 0, 0, 0); time.sleep(1); shot('12-menu-app')
click(until(lambda: next((z for z in zones('panneau') if z[0].startswith('PlaceKeep(')), None), 5)); time.sleep(1); pl = lambda: json.loads((DIR / 'reglages.json').read_text(encoding='utf8'))['places']; check('place retenue', until(lambda: len(pl()) == 1 and pl()[0]['screen'] == [B[0], B[1]], 5), pl())
subprocess.run(['taskkill', '/f', '/im', 'mspaint.exe'], capture_output=True); time.sleep(2); h = paint(); check('rouverte à sa place', until(lambda: all(abs(a - b) < 4 for a, b in zip(box(h), want)), 5), (want, box(h))); shot('13-a-sa-place')
u.SetWindowPos(h, 0, A[0] + 30, A[1] + 30, 500, 420, 4); time.sleep(0.8)
for k in (17, 18, 16, ord('R')): u.keybd_event(k, 0, 0, 0)
for k in (ord('R'), 16, 18, 17): u.keybd_event(k, 0, 2, 0)
check('raccourci : tout remis en place', until(lambda: all(abs(a - b) < 4 for a, b in zip(box(h), want)), 5), (want, box(h)))
subprocess.run(['taskkill', '/f', '/im', 'mspaint.exe'], capture_output=True); time.sleep(1)
# espace : l'autre écran s'éteint, le panneau épinglé reste lisible dessus, et tout revient
light = lambda: ImageGrab.grab((B[0] + 200, B[3] - 260, B[2] - 200, B[3] - 120), all_screens=True).convert('L').resize((1, 1)).getpixel((0, 0)); was = light()
def deck(): click(has(A, 'Open(Deck)')); click(until(lambda: has(A, 'Deck("e1")', 'panneau'), 5))
deck(); check('espace : second écran noir', until(lambda: light() < 8, 6), (was, light())); check('espace : panneau épinglé dessus', until(lambda: on(B, 'epingle'), 4)); time.sleep(0.8); shot('20-espace')
deck(); check('espace quitté : écran et panneau rendus', until(lambda: abs(light() - was) < 6 and not zones('epingle'), 6), (was, light(), zones('epingle')[:3])); time.sleep(0.6)
# Win+P : un seul écran et retour, dupliquer, étendre ; sans passer par le panneau de Windows
def winp(n=1):
    u.keybd_event(91, 0, 0, 0)
    for _ in range(n): u.keybd_event(80, 0, 0, 0); time.sleep(0.05); u.keybd_event(80, 0, 2, 0); time.sleep(0.25)
    u.keybd_event(91, 0, 2, 0); time.sleep(0.9)
def gdi():  # nom de la sortie allumée
    class D(ctypes.Structure): _fields_ = [('cb', wintypes.DWORD), ('name', wintypes.WCHAR * 32), ('text', wintypes.WCHAR * 128), ('flags', wintypes.DWORD), ('id', wintypes.WCHAR * 128), ('key', wintypes.WCHAR * 128)]
    l = []
    for i in range(16):
        d = D(); d.cb = ctypes.sizeof(D)
        if u.EnumDisplayDevicesW(None, i, ctypes.byref(d), 0) and d.flags & 1:
            m = D(); m.cb = ctypes.sizeof(D); u.EnumDisplayDevicesW(d.name, 0, ctypes.byref(m), 0); l.append((d.name, d.text, m.id.split('\\')[1] if '\\' in m.id else m.id))
    return sorted(l)
def views(): return [z for z in zones('panneau') if z[0].startswith('Display("view"')]
def press(k): u.keybd_event(k, 0, 0, 0); time.sleep(0.05); u.keybd_event(k, 0, 2, 0)
u.SetCursorPos((A[0] + A[2]) // 2, (A[1] + A[3]) // 2); winp(); check('Win+P : le panneau d\'AyBar', until(lambda: len(views()) == 4, 4), zones('panneau')[:6]); shot('21-win-p')
press(27); check('Win+P : Échap ferme', until(lambda: not views(), 4)); time.sleep(0.5)
winp(3); check('Win+P trois fois puis relâchée : un seul écran', until(lambda: len(screens()) == 1, 12), screens()); time.sleep(2.5); shot('22-un-ecran')
winp(); until(views, 4); press(0x31); check('un seul écran, puis 1 : étendre', until(lambda: len(screens()) == 2, 12), screens())
check('étendre : les deux barres reviennent', until(lambda: has(A, 'Open(Start)') and has(B, 'Open(Start)'), 12), (screens(), zones('barre')[:4])); time.sleep(2)
winp(); until(views, 4); press(0x32); no = lambda: any('NoticeOff' in z[0] for z in on(A)); until(lambda: len(screens()) == 1 or no(), 12); twin = len(screens()) == 1
if not twin:  # deux pilotes différents ici : Windows lui-même y arrive-t-il ?
    check('dupliquer refusé : AyBar le dit', no(), on(A)[:8]); shot('23-refus')
    subprocess.run(['DisplaySwitch.exe', '/clone']); twin = not until(lambda: len(screens()) == 1, 10); print('dupliquer : Windows aussi refuse ici' if twin else 'dupliquer : Windows y arrive, pas AyBar')
check('dupliquer, comme Windows', twin, screens()); time.sleep(2.5); shot('23-dupliquer')
winp(); until(views, 4); press(0x31); check('dupliquer, puis étendre', until(lambda: len(screens()) == 2, 12), screens()); time.sleep(2.5)
# écran éteint choisi : il faut confirmer, sinon tout revient
winp(); until(views, 4); press(0x33); until(lambda: len(screens()) == 1, 12); time.sleep(2.5); before = gdi(); winp(); until(views, 4); press(0x34)
check('écran éteint choisi : confirmation demandée', until(lambda: any(z[0].startswith('Display("keep"') for z in zones('panneau')), 12), zones('panneau')[:6]); shot('24-confirmer'); print('avant', before, 'pendant', gdi())
check('sans réponse, le panneau part et l\'affichage revient', until(lambda: not any(z[0].startswith('Display("keep"') for z in zones('panneau')), 25), zones('panneau')[:6]); check('c\'est bien l\'écran d\'avant', until(lambda: gdi() == before, 8), (before, gdi())); time.sleep(3)
winp(); until(views, 4); press(0x31); check('fin : deux écrans, deux barres', until(lambda: len(screens()) == 2 and has(A, 'Open(Start)') and has(B, 'Open(Start)'), 15), (screens(), zones('barre')[:4])); time.sleep(2)
# réglages : le second écran garde sa barre
u.SetCursorPos((B[0] + B[2]) // 2, (B[1] + B[3]) // 2); u.keybd_event(91, 0, 0, 0); u.keybd_event(91, 0, 2, 0); time.sleep(1.2); shot('04-touche-windows')
pan = zones('panneau'); check('touche Windows : sur l\'écran de la souris', pan and all(inside(z, B) for z in pan), pan[:4])
u.keybd_event(27, 0, 0, 0); u.keybd_event(27, 0, 2, 0); time.sleep(0.8)
# fenêtre agrandie sur le second écran : elle s'arrête à la barre
n = subprocess.Popen(['charmap.exe']); time.sleep(3); h = paint()
u.ShowWindow(h, 9); u.SetWindowPos(h, 0, B[0] + 60, B[1] + 60, 700, 500, 4); time.sleep(0.6); u.ShowWindow(h, 3); r = wintypes.RECT()
# la place peut être redemandée : on attend qu'elle soit rendue, au lieu de mesurer une seule fois
check('fenêtre agrandie au-dessus de la barre', until(lambda: u.GetWindowRect(h, ctypes.byref(r)) and B[3] - 70 <= r.bottom <= B[3] - 30, 12), (r.left, r.top, r.right, r.bottom, room(B))); shot('05-agrandie')
n.kill(); subprocess.run(['taskkill', '/f', '/im', 'mspaint.exe'], capture_output=True)
time.sleep(2.5); click(has(A, 'Open(Start)'))
# une annonce (« Everything est prêt ») peut élargir la barre pendant le clic : le bouton n'est plus dessous
if not until(lambda: has(A, 'Open(Settings)', 'panneau'), 3): print('second clic sur Démarrer'); shot('06-premier-clic'); time.sleep(2); click(has(A, 'Open(Start)'))
q = until(lambda: has(A, 'Open(Settings)', 'panneau'), 3); q and click(q); shot('06-reglages')
check('réglages ouverts', q and on(A, 'panneau'), q)
p.kill(); time.sleep(3); check('tué : les barres de Windows reviennent', bars('Shell_TrayWnd') and bars('Shell_SecondaryTrayWnd')); check('et elles se voient', not u.GetWindowLongW(sec, -20) & 0x80000, hex(u.GetWindowLongW(sec, -20))); check('et leur place est la bonne', until(lambda: 30 < room(B) < 60, 8), room(B))
# PC neuf : une barre par écran, chacune complète à sa façon, sans rien régler
NEUF = OUT / 'neuf'; NEUF.mkdir(exist_ok=True); ZONES.unlink()
q = subprocess.Popen([str(EXE)], env={**os.environ, 'APPDATA': str(NEUF), 'AYBAR_DIR': str(NEUF / 'AyBar 2'), 'AYBAR_ZONES': str(ZONES)})
check('PC neuf : chaque écran a sa barre', until(lambda: has(A, 'Open(Postit)') and has(B, 'Open(Monitor)') and has(B, 'Open(Folder(') and not has(B, 'Open(Postit)'), 30), [z[0] for z in on(B)] if ZONES.exists() else ''); time.sleep(1.5); shot('07-pc-neuf')
h = paint()
u.ShowWindow(h, 9); u.SetWindowPos(h, 0, B[0] + 60, B[1] + 60, 700, 500, 4); time.sleep(0.6); u.ShowWindow(h, 3)
time.sleep(2.5); check('PC neuf : fenêtre agrandie, l\'écran 2 garde sa barre', has(B, 'Open(Monitor)') and has(B, 'Open(Timer)') and has(B, 'Open(Time)') and not has(B, 'Open(Postit)'), [z[0] for z in on(B)]); shot('08-pc-neuf-agrandie')
u.ShowWindow(h, 9); time.sleep(0.6)
subprocess.run(['taskkill', '/f', '/im', 'mspaint.exe'], capture_output=True)
q.kill(); time.sleep(2)
log = (DIR / 'aybar.log').read_text(encoding='utf8'); check('journal sans erreur', 'ERREUR' not in log, log)
print(log) if bad else None; print(f'{len(bad)} échec(s)'); sys.exit(bool(bad))

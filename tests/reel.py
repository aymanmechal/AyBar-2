"""Essai sur un vrai Windows (GitHub Actions) : AyBar remplace la barre, on clique, on tape, on le tue, on mesure.
Ne pas lancer sur un poste utilisé : la souris et le clavier sont pris."""
import ctypes, json, os, struct, subprocess, sys, threading, time
from ctypes import wintypes
from pathlib import Path
import psutil
from PIL import ImageGrab

EXE, OUT = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
OUT.mkdir(parents=True, exist_ok=True)
u = ctypes.windll.user32
u.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
DIR = OUT / 'reglages'; DIR.mkdir(exist_ok=True)
ZONES = OUT / 'zones.txt'
W = os.environ['WINDIR']
PIN = lambda n, p: {'type': 'app', 'name': n, 'path': p}
CFG = {'mode': 'clair', 'morning': False, 'notes': str(OUT / 'notes'), 'replace': True, 'everything': False, 'tiles': ['start', 'apps', 'now', 'foot', 'deck', 'ai', 'monitor', 'notes', 'discord', 'lueur', 'time', 'system', 'clock', 'desktop'],
       'teams': [{'id': '83', 'name': 'Barcelona', 'abbr': 'BAR', 'league': 'esp.1', 'logo': 'https://a.espncdn.com/i/teamlogos/soccer/500/83.png', 'remind': 15}],
       'deck': [{'id': 'r1', 'label': 'Écrire', 'icon': 'note', 'color': '#ffcc00', 'steps': [{'type': 'cmd', 'value': f'echo ok> "{OUT / "commande.txt"}"', 'wait': 300}, {'type': 'cmd', 'value': f'echo ok> "{OUT / "commande2.txt"}"'}]}], 'pins': [
    {'type': 'folder', 'id': 'outils', 'name': 'Outils', 'color': '#3478f6', 'apps': [PIN('Terminal', W + r'\System32\cmd.exe'), PIN('Regedit', W + r'\regedit.exe')]},
    PIN('Explorateur', W + r'\explorer.exe'), PIN('WordPad', W + r'\System32\charmap.exe')]}
(DIR / 'reglages.json').write_text(json.dumps(CFG), encoding='utf8')
(OUT / 'faux').mkdir(exist_ok=True); (OUT / 'faux' / 'claude.cmd').write_text(f'@"{sys.executable}" "%~dp0claude.py" %*\r\n')
(OUT / 'faux' / 'claude.py').write_text("""import json, sys
q = sys.stdin.read(); say = lambda v: print(json.dumps(v), flush=True)
if 'stream-json' in sys.argv:
    say({'type': 'system', 'session_id': 's1'})
    for w in ('Bien ', 'reçu : ', q, ' --resume' if '--resume' in sys.argv else ''): say({'type': 'stream_event', 'event': {'delta': {'text': w}}})
    say({'type': 'result', 'is_error': False, 'result': 'x'})
else: say({'is_error': False, 'result': '# Au clair'})
""", encoding='utf8')
conf = lambda: json.loads((DIR / 'reglages.json').read_text(encoding='utf8'))
ENV = {**os.environ, 'AYBAR_PARTIE': '3', 'AYBAR_SEUL': '6', 'PATH': str(OUT / 'faux') + ';' + os.environ['PATH'], 'AYBAR_DIR': str(DIR), 'AYBAR_ZONES': str(ZONES), 'AYBAR_RECUS': str(OUT / 'recus')}; RECUS = OUT / 'recus'; RECUS.mkdir(parents=True, exist_ok=True)
bad = []

def check(name, ok, info=''):
    print(('✓ ' if ok else '✗ ') + name + (f'   {info}' if info and not ok else ''), flush=True)
    if not ok: bad.append(name)
def until(f, s=6):
    end = time.time() + s
    while time.time() < end:
        try:
            if v := f(): return v
        except OSError: pass
        time.sleep(0.1)
    return False
def tray(): h = u.FindWindowW('Shell_TrayWnd', None); return bool(h and u.IsWindowVisible(h))
def zones():
    for _ in range(20):
        try: return [l.split('\t') for l in ZONES.read_text(encoding='utf8').splitlines()]
        except PermissionError: time.sleep(0.02)  # AyBar est en train de l'écrire
    return []
def zone(act, where=None):
    for n, a, x, y in zones():
        if a.startswith(act) and (where is None or n == where): return int(x), int(y)
def move(x, y): u.SetCursorPos(x, y); u.mouse_event(1, 1, 0, 0, 0); u.mouse_event(1, -1 & 0xffffffff, 0, 0, 0); time.sleep(0.12)
def click(p, right=False):
    move(*p); d, up = (8, 16) if right else (2, 4)
    u.mouse_event(d, 0, 0, 0, 0); time.sleep(0.05); u.mouse_event(up, 0, 0, 0, 0); time.sleep(0.7)
def settled():  # la barre ou un panneau bouge : les zones écrites sont périmées. Certaines animations ne finissent pas : 2 s au plus
    end = time.time() + 2
    while ZONES.with_suffix('.bouge').exists() and time.time() < end: time.sleep(0.03)
def go(act, where='panneau', right=False):  # attend que ce soit affiché, et que ça ne bouge plus
    settled(); p = until(lambda: zone(act, where), 10)
    for _ in range(12):
        time.sleep(0.2); settled(); q = zone(act, where)
        if q and q == p: break
        p = q or p
    if not p: print('introuvable :', act, [z[1] for z in zones() if z[0] == where][:40]); shot('99-introuvable')
    click(p, right)
def key(*k):
    for v in k: u.keybd_event(v, 0, 0, 0)
    for v in reversed(k): u.keybd_event(v, 0, 2, 0)
    time.sleep(0.08)
def text(s):
    for c in s: v = u.VkKeyScanW(ord(c)); key(*([16] if v >> 8 & 1 else []), v & 255)
def shot(n): ImageGrab.grab().save(OUT / f'{n}.png')
def panel(): return any(z[0] == 'panneau' for z in zones())
def close(): key(27); time.sleep(0.6); (key(27), time.sleep(0.6)) if panel() else None

# faux Discord : même tube, même protocole, un salon avec deux personnes
heard, salon, notifs, evts, served = [], [], [], [], []  # `salon` : qui y est quand on n'y est pas
def discord(ready=None):
    k = ctypes.WinDLL('kernel32', use_last_error=True); k.CreateNamedPipeW.restype = wintypes.HANDLE
    h = wintypes.HANDLE(k.CreateNamedPipeW(r'\\.\pipe\discord-ipc-0', 3, 0, 255, 65536, 65536, 0, None))
    if ready: ready.set()
    k.ConnectNamedPipe(h, None); known = False
    # comme le vrai : une place libre d'avance, pour qui ferme et rouvre aussitôt
    free = threading.Event(); threading.Thread(target=discord, args=(free,), daemon=True).start(); free.wait(5)
    def read(n):
        b = b''
        while len(b) < n:
            c = ctypes.create_string_buffer(n - len(b)); d = wintypes.DWORD()
            if not k.ReadFile(h, c, n - len(b), ctypes.byref(d), None) or not d.value: raise EOFError
            b += c.raw[:d.value]
        return b
    def send(v): b = json.dumps(v).encode(); d = wintypes.DWORD(); k.WriteFile(h, struct.pack('<II', 1, len(b)) + b, len(b) + 8, ctypes.byref(d), None)
    who = lambda i, n: {'nick': n, 'user': {'id': i, 'username': n}, 'voice_state': {}, 'volume': 100}
    vs = {'mute': False, 'deaf': False}
    room = lambda l: {'id': '9', 'guild_id': '8', 'name': 'Salon', 'voice_states': l}
    try:
        while True:
            op, n = struct.unpack('<II', read(8)); v = json.loads(read(n))
            if op == 0:
                # comme le vrai : la troisième connexion en trente secondes attend
                if len(served) > 1: time.sleep(max(0, served[-2] + 30 - time.time()))
                served.append(time.time())
                send({'cmd': 'DISPATCH', 'evt': 'READY', 'data': {}}); continue
            c, a = v['cmd'], v.get('args', {}); heard.append((c, a)); evts.append(v.get('evt'))
            if c == 'SET_VOICE_SETTINGS': vs.update(a)
            # comme le vrai : une autorisation ne se demande que sur une connexion neuve
            if c == 'AUTHORIZE' and known: send({'cmd': c, 'evt': 'ERROR', 'nonce': v['nonce'], 'data': {'code': 4002, 'message': 'Already authenticated'}}); continue
            known |= c == 'AUTHENTICATE'
            data = {'AUTHENTICATE': {'user': {'id': '1', 'username': 'Essai'}}, 'GET_VOICE_SETTINGS': vs, 'SET_VOICE_SETTINGS': vs, 'GET_GUILD': {'name': 'Serveur'},
                    'GET_SELECTED_VOICE_CHANNEL': room([who('1', 'Essai'), who('2', 'Léa')]), 'GET_CHANNEL': room([who(str(i + 5), n) for i, n in enumerate(salon)]),
                    'SELECT_VOICE_CHANNEL': room([who('1', 'Essai'), who('5', 'Messi')]) if a.get('channel_id') else None}.get(c, {})
            send({'cmd': c, 'nonce': v['nonce'], 'data': data})
            while notifs: send({'cmd': 'DISPATCH', 'evt': 'NOTIFICATION_CREATE', 'data': notifs.pop(0)})
    except EOFError: k.DisconnectNamedPipe(h); k.CloseHandle(h)
threading.Thread(target=discord, daemon=True).start()
(OUT / 'codes.json').write_text(json.dumps({'id': '1' * 18, 'secret': 's', 'access': 'jeton', 'refresh': '', 'expires': int(time.time()) + 86400}), encoding='utf8')
subprocess.run(['powershell', '-NoProfile', '-Command', f"Add-Type -AssemblyName System.Security; [IO.File]::WriteAllBytes('{DIR / 'discord.bin'}', [Security.Cryptography.ProtectedData]::Protect([IO.File]::ReadAllBytes('{OUT / 'codes.json'}'), $null, 'CurrentUser'))"], check=True)

# faux échange de jetons : ce que Discord rend après « Autoriser »
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
class Jetons(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_POST(self): self.rfile.read(int(self.headers.get('Content-Length') or 0)); b = json.dumps({'access_token': 'jeton2', 'refresh_token': 'r', 'expires_in': 604800}).encode(); self.send_response(200); self.send_header('Content-Length', str(len(b))); self.end_headers(); self.wfile.write(b)
jt = ThreadingHTTPServer(('127.0.0.1', 0), Jetons); threading.Thread(target=jt.serve_forever, daemon=True).start(); ENV['AYBAR_DISCORD'] = f'http://127.0.0.1:{jt.server_port}/'
# faux iCloud : un calendrier, un carnet d'adresses ; ce qu'AyBar envoie est gardé dans `ics`
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
ics, dav_log = {}, []
class Dav(BaseHTTPRequestHandler):
    protocol_version = 'HTTP/1.1'
    def log_message(self, *a): pass
    def handle_any(self):
        body = self.rfile.read(int(self.headers.get('Content-Length') or 0)).decode(); m, p = self.command, self.path; dav_log.append((m, p))
        esc = lambda s: s.replace('&', '&amp;').replace('<', '&lt;')
        one = lambda h, props: f'<response><href>{h}</href><propstat><prop>{props}</prop></propstat></response>'
        code, out = 207, ''
        if self.headers.get('Authorization') != 'Basic YXk6cHc=': code = 401
        elif m == 'PUT': ics[p] = body; code = 201
        elif m == 'GET': code, out = (200, ics[p]) if p in ics else (404, '')
        elif m == 'DELETE': ics.pop(p, None); code = 204
        elif 'principal' in body: out = one('/', '<current-user-principal><href>/moi/</href></current-user-principal>')
        elif 'calendar-home-set' in body: out = one('/moi/', '<calendar-home-set><href>/cal/</href></calendar-home-set>')
        elif 'addressbook-home-set' in body: out = one('/moi/', '<addressbook-home-set><href>/carnets/</href></addressbook-home-set>')
        elif p == '/cal/': out = one('/cal/perso/', '<displayname>Perso</displayname><resourcetype><collection/><calendar/></resourcetype>')
        elif p == '/carnets/': out = one('/carnets/1/', '<resourcetype><collection/><addressbook/></resourcetype>')
        elif m == 'PROPFIND': out = one('/carnets/1/', '') + one('/carnets/1/lea.vcf', '<getetag>1</getetag>')
        elif 'multiget' in body: out = one('/carnets/1/lea.vcf', '<address-data>BEGIN:VCARD\nFN:Léa\nBDAY:1996-' + time.strftime('%m-%d') + '\nEND:VCARD</address-data>')
        else: out = ''.join(one(h, f'<calendar-data>{esc(t)}</calendar-data>') for h, t in ics.items())
        b = (f'<multistatus xmlns="DAV:">{out}</multistatus>' if code == 207 else out).encode()
        self.send_response(code); self.send_header('Content-Length', str(len(b))); self.end_headers(); self.wfile.write(b)
    do_GET = do_PUT = do_DELETE = do_PROPFIND = do_REPORT = handle_any
dav = ThreadingHTTPServer(('127.0.0.1', 0), Dav); threading.Thread(target=dav.serve_forever, daemon=True).start()
ENV['AYBAR_ICLOUD'] = f'http://127.0.0.1:{dav.server_port}/'
# fausse météo : sept jours, pluie dans trois heures
class Meteo(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self):
        now = time.localtime().tm_hour; noon = time.time() + (12 - now) * 3600; day = [time.strftime('%Y-%m-%d', time.localtime(noon + i * 86400)) for i in range(7)]; n = range(168)
        b = json.dumps({'current': {'time': time.strftime('%Y-%m-%dT%H:%M'), 'temperature_2m': 9.4, 'apparent_temperature': 7, 'weather_code': 3, 'is_day': 1},
            'hourly': {'time': [f'{day[i // 24]}T{i % 24:02}:00' for i in n], 'temperature_2m': [8 + i % 24 / 4 for i in n], 'weather_code': [61 if i == now + 3 else 3 for i in n], 'is_day': [int(8 <= i % 24 < 17) for i in n], 'precipitation_probability': [80 if i == now + 3 else 5 for i in n]},
            'minutely_15': {'time': [time.strftime('%Y-%m-%dT%H:%M', time.localtime(time.time() + 60 + i * 900)) for i in range(12)], 'precipitation': [0, 0, 0.8] + [0.5] * 9},
            'daily': {'time': day, 'temperature_2m_max': [14 - i for i in range(7)], 'temperature_2m_min': [8 - i for i in range(7)], 'weather_code': [61, 3, 1, 0, 73, 95, 2], 'precipitation_probability_max': [80, 5, 0, 0, 60, 90, 10], 'precipitation_sum': [2.4, 0, 0, 0, 3, 12, 0], 'wind_speed_10m_max': [18] * 7, 'wind_gusts_10m_max': [34] * 7, 'uv_index_max': [1.2] * 7, 'sunrise': [f'{x}T08:22' for x in day], 'sunset': [f'{x}T17:02' for x in day]}} if 'forecast' in self.path else {'city': 'Lyon', 'latitude': 45.7, 'longitude': 4.8}).encode()
        self.send_response(200); self.send_header('Content-Length', str(len(b))); self.end_headers(); self.wfile.write(b)
ciel = ThreadingHTTPServer(('127.0.0.1', 0), Meteo); threading.Thread(target=ciel.serve_forever, daemon=True).start(); ENV['AYBAR_METEO'] = f'http://127.0.0.1:{ciel.server_port}'
def start(): return subprocess.Popen([str(EXE)], env=ENV)
# une app avec une icône cachée
ico = subprocess.Popen(['powershell', '-NoProfile', '-Command', "Add-Type -AssemblyName System.Windows.Forms, System.Drawing; $n = New-Object System.Windows.Forms.NotifyIcon; $n.Icon = [System.Drawing.SystemIcons]::Information; $n.Text = 'Essai AyBar'; $n.Visible = $true; [System.Windows.Forms.Application]::Run()"])
time.sleep(4)
p = start()
check('la barre apparaît', until(lambda: zone('Open(Start)', 'barre'), 15))
time.sleep(3)
check('la barre de Windows est cachée', not tray())
shot('01-barre')
m = psutil.Process(p.pid).memory_full_info(); print(f'MESURE au démarrage : privé {m.private / 1e6:.1f} Mo, occupé à lui seul {m.uss / 1e6:.1f} Mo')
for i, (act, name) in enumerate([('Open(Start)', 'demarrer'), ('Open(Folder', 'dossier'), ('Open(Media)', 'musique'), ('Open(Timer)', 'minuteur'), ('Open(Todos)', 'taches'), ('Open(Postit)', 'pense-bete'), ('Open(Sound)', 'son'), ('Open(Monitor)', 'ressources'), ('Open(System)', 'systeme'), ('Open(Agenda)', 'agenda'), ('Open(Ai)', 'ia'), ('Open(Foot)', 'foot'), ('Open(Lueur)', 'lueur')]):
    z = zone(act, 'barre')
    click(z); time.sleep(0.6)
    check(f'panneau {name} ouvert', until(panel, 3))
    shot(f'2{i:02}-{name}')
    if name == 'foot': check('foot : équipe lue sur ESPN', zone('TeamRemind(', 'panneau'))
    if name == 'systeme': check('icônes cachées reprises', zone('Tray(', 'panneau'))
    click(z)
    check(f'panneau {name} refermé par le même clic', until(lambda: not panel(), 3))
# recherche : calcul, puis app
go('Open(Start)', 'barre'); text('12*3'); time.sleep(0.6); shot('10-calcul'); key(13); time.sleep(0.5)
clip = subprocess.run(['powershell', '-NoProfile', '-Command', 'Get-Clipboard'], capture_output=True, text=True).stdout.strip()
check('calcul copié avec Entrée', clip == '36', clip)
# question à l'IA de Google : proposée en premier
go('Open(Start)', 'barre'); text('pourquoi le ciel est bleu'); time.sleep(1); shot('56-question'); rows = [z for z in zones() if z[1].startswith('Result(')]; check('question proposée', len(rows) >= 2, rows); close()
# nom des boutons sans texte, dans un panneau
go('Open(Start)', 'barre'); time.sleep(0.6); move(*zone('Sleep', 'panneau')); check('bulle : le bouton dit ce qu\'il fait', until(lambda: any(z[0] == 'bulle' and 'veille' in z[1] for z in zones()), 4), [z for z in zones() if z[0] == 'bulle']); shot('96-bulle')
move(*zone('Shutdown', 'panneau')); check('bulle : elle suit', until(lambda: any(z[0] == 'bulle' and 'teindre' in z[1] for z in zones()), 3)); close(); check('bulle : partie avec le panneau', until(lambda: not any(z[0] == 'bulle' for z in zones()), 3))
# touche Windows : Démarrer d'AyBar, prêt pour écrire
key(91); check('touche Windows : Démarrer d\'AyBar', until(panel, 3)); time.sleep(0.5); text('7*6'); time.sleep(0.6); shot('44-touche-windows'); key(13); time.sleep(0.5)
clip = subprocess.run(['powershell', '-NoProfile', '-Command', 'Get-Clipboard'], capture_output=True, text=True).stdout.strip()
check('touche Windows : on écrit tout de suite', clip == '42', clip)
key(91); until(panel, 3); time.sleep(0.4); key(91); check('touche Windows : une seconde fois referme', until(lambda: not panel(), 3))
key(91, 66); check('Win+B : Système', until(lambda: zone('Open(Screens)', 'panneau'), 3)); close()
# tâche en français
go('Open(Todos)', 'barre'); text('Dentiste demain 15h'); time.sleep(0.4); shot('11-tache'); key(13); time.sleep(0.9); close()
todo = json.loads((DIR / 'taches.json').read_text(encoding='utf8'))
check('tâche datée enregistrée', len(todo) == 1 and todo[0]['text'] == 'Dentiste' and todo[0]['min'] == 900, todo)
# modifiée : texte et priorité
go('Open(Todos)', 'barre'); go('TodoEdit(1)'); key(17, 65); text('Dentiste Paul demain 15h !!'); shot('97-modifier-tache'); key(13); check('tâche modifiée', until(lambda: (lambda t: len(t) == 1 and t[0]['text'] == 'Dentiste Paul' and t[0]['prio'] == 2 and t[0]['min'] == 900)(json.loads((DIR / 'taches.json').read_text(encoding='utf8'))), 5), (DIR / 'taches.json').read_text(encoding='utf8')); close()
# cochée puis décochée depuis la barre, sans ouvrir de panneau
todos = lambda: json.loads((DIR / 'taches.json').read_text(encoding='utf8'))
go('Open(Todos)', 'barre'); go('TodoPick(1)'); shot('105-priorite'); go('TodoPrio(1, 1)'); check('priorité choisie au drapeau', until(lambda: todos()[0]['prio'] == 1 and zone('TodoPick(1)', 'panneau'), 5), todos()); go('TodoMark'); go('TodoMark'); text('Loyer'); key(13)
check('priorité donnée en ajoutant', until(lambda: [(t['text'], t['prio']) for t in todos()] == [('Dentiste Paul', 1), ('Loyer', 2)], 5), todos()); shot('106-priorites'); move(*next((int(x), int(y)) for n, a, x, y in zones() if n == 'panneau' and a == 'TodoEdit(2)')); time.sleep(0.4); go('TodoDel(2)'); check('tâche retirée', until(lambda: len(todos()) == 1, 5), todos()); close(); until(lambda: zone('Todo(1)', 'barre'), 12)
go('Todo(1)', 'barre'); check('tâche cochée dans la barre', until(lambda: todos()[0]['done'] and not panel(), 4), todos()); go('Open(Todos)', 'barre'); go('Todo(1)'); check('tâche décochée', until(lambda: not todos()[0]['done'], 4)); close()
# minuteur tapé, mis en pause depuis la barre
go('Open(Timer)', 'barre'); text('12 min'); time.sleep(0.3); shot('67-minuteur'); key(13); time.sleep(0.6); check('minuteur tapé', until(lambda: zone('TimerStop', 'panneau'))); close(); go('TimerToggle', 'barre'); time.sleep(0.4); shot('68-pause'); go('Open(Timer)', 'barre'); go('TimerStop'); close()
# pense-bête : un clic, on écrit, il est encore là ensuite ; puis gardé en note
pb = lambda: json.loads((DIR / 'pense-bete.json').read_text(encoding='utf8')) if (DIR / 'pense-bete.json').exists() else None
go('Open(Postit)', 'barre'); text('code 48'); key(13); text('suite'); time.sleep(0.4); shot('69-pense-bete'); close(); check('pense-bête gardé', until(lambda: pb() == 'code 48\nsuite', 4), pb())
go('Open(Postit)', 'barre'); go('NoteClear'); check('pense-bête mis au clair (faux Claude)', until(lambda: pb() == '# Au clair', 10), pb()); shot('92-pense-bete-clair'); key(17, 90); check('Ctrl+Z le rend', until(lambda: pb() == 'code 48\nsuite', 5), pb()); close()
go('Open(Postit)', 'barre'); text(' et fin'); go('PostitClear'); close(); check('pense-bête effacé', until(lambda: pb() == '', 4), pb()); go('Restore', 'barre'); check('pense-bête rendu', until(lambda: pb() == 'code 48\nsuite et fin', 4), pb())
go('Open(Postit)', 'barre'); go('PostitKeep'); check('gardé en note', until(lambda: (OUT / 'notes' / 'code 48.md').exists() and pb() == '', 5), pb()); close()
# chronomètre : lancé, il compte, puis arrêté
# durée choisie aux boutons et à la molette, puis une minute de plus en route
run = lambda: json.loads((DIR / 'reglages.json').read_text(encoding='utf8')); go('Open(Timer)', 'barre'); go('ClockTab(0)'); m0 = run()['minutes']
go('Step(Minutes, 5)'); go('Step(Minutes, 1)'); check('minuteur : durée aux boutons', until(lambda: run()['minutes'] == m0 // 5 * 5 + 6, 5), (m0, run()['minutes'])); move(*zone('Dial(Minutes)', 'panneau')); u.mouse_event(0x800, 0, 0, 120, 0); check('minuteur : durée à la molette', until(lambda: run()['minutes'] == m0 // 5 * 5 + 7, 5), run()['minutes']); shot('88-minuteur-choix')
go(f"Timer({run()['minutes']})"); go('TimerAdd(1)'); check('minuteur : une minute de plus', until(lambda: run()['run'] and run()['run']['total'] > run()['minutes'] * 60, 5), run()['run']); shot('89-minuteur-plus'); go('TimerStop'); check('minuteur arrêté', until(lambda: run()['run'] is None, 5))
go('ClockTab(1)'); go('Chrono'); time.sleep(1.2); go('Lap'); shot('52-chrono'); ok = until(lambda: zone('TimerToggle', 'panneau')); go('TimerToggle'); go('TimerStop'); check('chronomètre', ok and until(lambda: zone('Chrono', 'panneau'))); close()
# test de débit : un vrai, chez Cloudflare
go('Open(System)', 'barre'); go('Open(Net)'); again = zone('SpeedTest', 'panneau'); click(again); time.sleep(4); shot('54-debit')
tests = lambda: json.loads((DIR / 'debits.json').read_text(encoding='utf8')); done = lambda: (DIR / 'debits.json').exists() and tests()[-1]['down'] > 1e6 and tests()[-1]['up'] > 1e6
# Cloudflare refuse parfois les machines de GitHub : AyBar s'arrête, le dit, et le bouton « Lancer le test » revient
check('test de débit, ou refus du serveur', until(lambda: done() or zone('SpeedTest', 'panneau') == again, 45)); time.sleep(0.5); shot('55-debit-fini'); close()
print('MESURE débit :', tests()[-1] if (DIR / 'debits.json').exists() else 'refusé par le serveur')
# réveil : même champ, puis il sonne à la minute suivante
soon = time.localtime(time.time() + 90); go('Open(Timer)', 'barre'); text(f'alarme {soon.tm_hour}h{soon.tm_min:02}'); key(13); time.sleep(0.8); shot('49-reveil')
go('Alarm(0)', right=True); shot('60-menu-reveil'); go('AlarmWake(0)'); go('Open(Timer)', 'barre'); go('Alarm(0)', right=True); go('AlarmSure(0)')
go('Open(Timer)', 'barre'); go('ClockTab(2)'); go('Focus25'); time.sleep(1.2); shot('61-focus'); ok = until(lambda: zone('TimerToggle', 'panneau')); go('TimerStop'); check('Focus', ok); close()
go('Open(System)', 'barre'); go('Open(Bluetooth)'); time.sleep(1); shot('62-bluetooth'); check('panneau Bluetooth', zone('Set("pods_pause"', 'panneau')); close()
al = json.loads((DIR / 'reveils.json').read_text(encoding='utf8')); check('réveil ajouté', len(al) == 1 and al[0]['min'] == soon.tm_hour * 60 + soon.tm_min and al[0]['sure'] and al[0]['wake'], al)
# arrêté tout de suite : en sonnant plus tard, il décalerait la barre sous un clic
check('le réveil sonne', until(lambda: zone('RingStop', 'barre'), 80)); shot('50-sonne'); go('RingStop', 'barre'); time.sleep(0.5)
check('un premier clic ne suffit pas', zone('RingStop', 'barre')); go('RingStop', 'barre'); check('réveil arrêté', until(lambda: not zone('RingStop', 'barre'), 3))
# agenda : sans iCloud, l'événement reste sur ce PC
go('Open(Agenda)', 'barre'); go('Focus(Plan)'); text('Piscine demain 18h'); key(13); time.sleep(0.8); shot('32-agenda')
mine_ev = lambda: (DIR / 'agenda.json').read_text(encoding='utf8') if (DIR / 'agenda.json').exists() else ''
check('agenda : événement gardé sur ce PC', until(lambda: 'SUMMARY:Piscine' in mine_ev() and 'T180000' in mine_ev(), 5), mine_ev())
go('CalEdit(Some'); go('PlanRule(2)'); go('PlanRemind(3)'); shot('98-agenda-options'); key(13)
check('agenda : répétition et rappel', until(lambda: 'RRULE:FREQ=WEEKLY' in mine_ev() and [60, False] in list(json.loads((DIR / 'reglages.json').read_text(encoding='utf8'))['events'].values()), 5), mine_ev())
go('Open(Calendars)'); shot('33-calendriers'); check('écran des calendriers', zone('CalLogin', 'panneau'))
# iCloud : relier, série, modifier, un jour en moins, supprimer
go('Focus(User)'); text('ay'); go('Focus(Pass)'); text('pw'); key(13)
check('iCloud relié, contacts compris', until(lambda: zone('CalToggle("contacts:")', 'panneau'), 8), dav_log); shot('57-icloud')
has = lambda *w: any(all(x in t for x in w) for t in ics.values())
go('Open(Agenda)'); go('Focus(Plan)'); text('Yoga chaque jour 23h55'); key(13)
check('iCloud : série ajoutée', until(lambda: has('SUMMARY:Yoga', 'T235500', 'RRULE:FREQ=DAILY'), 5), ics); time.sleep(1.2)
click(until(lambda: zone('CalEdit(Some', 'panneau'), 5) or (0, 0)); time.sleep(0.3); shot('58-modifier'); key(17, 65); text('Boxe 23h50'); key(13)
check('iCloud : série modifiée', until(lambda: has('SUMMARY:Boxe', 'T235000', 'RRULE'), 5), ics); time.sleep(1.2)
click(until(lambda: zone('CalEdit(Some', 'panneau'), 5) or (0, 0), right=True); shot('59-menu-agenda'); go('CalSkip(')
check('iCloud : un jour retiré', until(lambda: has('SUMMARY:Boxe', 'EXDATE'), 5), ics)
go('Open(Agenda)', 'barre'); go('Focus(Plan)'); text('Rdv 23h30' if time.strftime('%H:%M') < '23:25' else 'Rdv 23h59'); key(13)  # passé, il irait à demain; until(lambda: has('SUMMARY:Rdv'), 5); time.sleep(1.2)
click(until(lambda: zone('CalEdit(Some', 'panneau'), 5) or (0, 0), right=True); z = zone('CalDelete(', 'panneau'); z and click(z)
check('iCloud : événement supprimé', until(lambda: not has('SUMMARY:Rdv') and ('DELETE', next((p for m, p in dav_log if m == 'DELETE'), '')) in dav_log, 5), ics)
close()
# notes : créer, écrire sur plusieurs lignes, cliquer dans le texte, renommer
NOTES = OUT / 'notes'
go('Open(Postit)', 'barre'); go('Open(Notes)'); go('NoteNew'); time.sleep(0.6); text('un'); key(13); text('deux'); key(13); text('trois')
x, y = zone('Focus(Note)', 'panneau'); key(38); key(36); text('ici '); key(17, 90); key(17, 89); time.sleep(1.4); shot('36-note')
n = NOTES / 'Nouvelle note.md'
check('note écrite toute seule', n.exists() and n.read_bytes() == b'un\r\nici deux\r\ntrois', n.read_bytes() if n.exists() else 'absente')
go('NoteClear'); check('mise au clair (faux Claude)', until(lambda: n.read_bytes() == b'# Au clair', 8), n.read_bytes()); shot('42-au-clair')
go('Focus(Note)'); key(17, 90); time.sleep(1.2); check('Ctrl+Z la défait', n.read_bytes() == b'un\r\nici deux\r\ntrois', n.read_bytes())
go('Focus(NoteTitle)'); key(17, 65); text('courses'); key(13); time.sleep(0.8); close()
check('note renommée', (NOTES / 'courses.md').exists() and not n.exists(), list(NOTES.iterdir()))
# dessin : un trait à la souris, enregistré tout seul, puis annulé
from PIL import Image
go('Open(Postit)', 'barre'); time.sleep(0.6); go('NoteSwap'); time.sleep(0.8)
x, y = zone('Canvas', 'panneau'); move(x - 60, y); u.mouse_event(2, 0, 0, 0, 0)
for i in range(-60, 61, 12): move(x + i, y)
u.mouse_event(4, 0, 0, 0, 0); time.sleep(1.4); shot('43-dessin')
png = next(iter(NOTES.glob('Dessin du*.png')), None); mid = lambda: Image.open(png).convert('RGB').getpixel((372, 260))
check('dessin enregistré tout seul', png and mid() == (20, 20, 20), png and mid())
key(17, 90); time.sleep(1.2); check('Ctrl+Z efface le trait', png and mid() == (255, 255, 255), png and mid()); close()
# du texte au dessin et retour, sans rien perdre : le trait part juste avant la bascule
was = pb(); go('Open(Postit)', 'barre'); text('idee'); go('NoteSwap'); check('bascule : du texte au dessin du jour', until(lambda: zone('Canvas', 'panneau'), 5)); time.sleep(0.6)
x, y = zone('Canvas', 'panneau'); move(x - 60, y); u.mouse_event(2, 0, 0, 0, 0)
for i in range(-60, 61, 12): move(x + i, y)
u.mouse_event(4, 0, 0, 0, 0); go('NoteSwap'); check('bascule : retour au texte', until(lambda: zone('Focus(Postit)', 'panneau'), 6)); time.sleep(0.4); text(' suite'); shot('144-bascule')
check('bascule : texte gardé', until(lambda: pb() == was + 'idee suite', 5), pb()); check('bascule : trait gardé, un seul dessin', until(lambda: mid() == (20, 20, 20), 5) and len(list(NOTES.glob('Dessin du*.png'))) == 1, (mid(), list(NOTES.iterdir())))
go('NoteSwap'); check('bascule : le même dessin revient', until(lambda: zone('Canvas', 'panneau'), 5)); go('NoteSwap'); go('PostitClear'); close()
z = zone('RingStop', 'barre'); z and click(z)  # rappel de l'agenda
# mode cinéma : écran noir, un clic le rallume
black = lambda: ImageGrab.grab().resize((8, 8)).convert('L').getextrema()[1] < 8
go('Open(System)', 'barre'); go('Open(Screens)'); time.sleep(0.8); shot('37-ecrans')
v = next((int(x), int(y)) for n, a, x, y in zones() if n == 'panneau' and a.startswith('Veil(') and a.endswith(', 1)')); click(v); time.sleep(0.5); shot('38-assombri')
check('écran assombri, les clics passent', zone('Slide(Shade(0))', 'panneau')); close()
go('Open(System)', 'barre'); go('Open(Screens)'); time.sleep(0.4)
v = next((int(x), int(y)) for n, a, x, y in zones() if n == 'panneau' and a.startswith('Veil(') and a.endswith(', 2)')); click(v); close(); check('écran noir', until(black, 3)); shot('39-noir')
click((500, 300)); check('un clic le rallume', until(lambda: not black(), 3)); close()
# clic droit sur Discord
go('Open(Discord)', 'barre', right=True); shot('87-discord-menu'); check('Discord : clic droit', zone('Voice(Leave)', 'panneau') and zone('Solo', 'panneau') and zone('Small("discord")', 'panneau')); close()
# jauges de la barre : un disque en plus, puis en moins
gau = lambda: (json.loads((DIR / 'reglages.json').read_text(encoding='utf8'))['gauges'] or {}).get('', []); go('Open(Monitor)', 'barre'); go('Gauge("C:")'); check('jauge : disque dans la barre', until(lambda: gau() == ['cpu', 'ram', 'C:'], 5), gau()); time.sleep(1); shot('90-jauges'); go('Gauge("C:")'); check('jauge : retirée', until(lambda: gau() == ['cpu', 'ram'], 5), gau()); close()
go('Open(Monitor)', 'barre', right=True); check('jauges au clic droit', zone('Gauge("ram")', 'panneau')); shot('91-jauges-menu'); close()
# performances élevées, puis plan d'avant rendu ; carte graphique
plan = lambda: subprocess.run(['powercfg', '/getactivescheme'], capture_output=True, text=True).stdout.strip()
was = plan(); subprocess.run(['powercfg', '/setactive', '381b4222-f694-41f0-9685-ff5bb260df2e']); was = plan()
go('Open(Monitor)', 'barre'); time.sleep(4.5); shot('40-ressources'); go('Boost'); a = plan(); go('Boost'); close()
check('performances élevées puis retour', '8c5e7fda' in a and plan() == was, [was, a, plan()])
go('Open(Time)', 'barre'); time.sleep(0.5); shot('41-temps'); close()
# vocal Discord : salon, micro, sortie
go('Open(Discord)', 'barre'); shot('34-discord'); check('Discord : salon et personnes', zone('Slide(Voice(1))', 'panneau'))
go('Open(DiscordSet)'); time.sleep(0.6); shot('86-discord-pastilles'); go('Dc("unread"'); go('Dc("dot", "#00a8fc")'); go('Dc("size"'); check('Discord : pastilles réglées', until(lambda: (lambda d: d['unread'] and d['dot'] == '#00a8fc' and d['size'] == 's')(json.loads((DIR / 'reglages.json').read_text(encoding='utf8'))['discord']), 5)); go('Open(Discord)')
go('Voice(Mute(true))'); check('Discord : micro coupé', until(lambda: ('SET_VOICE_SETTINGS', {'mute': True}) in heard, 3), heard[-4:])
go('Voice(Leave)'); check('Discord : salon quitté', until(lambda: any(c == 'SELECT_VOICE_CHANNEL' for c, _ in heard) and not zone('Slide(Voice(1))'), 3), heard[-4:]); shot('35-discord-quitte'); close()
# les amis arrivent dans le salon : AyBar le dit, puis on les rejoint
check('vocal : salon retenu', until(lambda: conf()['room'] == {'id': '9', 'name': 'Salon', 'guild': 'Serveur'}, 4), conf()['room']); n = len(heard); until(lambda: any(c == 'GET_CHANNEL' for c, _ in heard[n:]), 15); time.sleep(1); check('vocal : rien à dire d\'un salon vide', not zone('NoticeOff', 'barre'))
salon[:] = ['Messi', 'Xavi']; check('vocal : prévenu', until(lambda: zone('NoticeOff', 'barre'), 15), heard[-3:]); shot('120-vocal-amis'); go('Open(Discord)', 'barre'); shot('121-vocal-panneau'); n = len(heard); go('Voice(Join(')
check('vocal : rejoint', until(lambda: any(c == 'SELECT_VOICE_CHANNEL' and a.get('channel_id') == '9' for c, a in heard[n:]) and zone('Slide(Voice(1))', 'panneau'), 6), heard[-4:]); go('Voice(Leave)'); time.sleep(1); close(); salon.clear(); move(700, 300); until(lambda: not zone('NoticeOff', 'barre'), 25); time.sleep(0.8)  # l'avis qui part décale les tuiles
# qui écrit : la conversation se lit ici, et s'ouvre dans Discord
note = lambda ch, who, s: {'channel_id': ch, 'title': who, 'body': s, 'message': {'content': s, 'author': {'id': '77', 'username': who, 'avatar': None}}}
go('Open(Discord)', 'barre'); shot('140-messages-activer'); go('Voice(Notes)'); check('messages : autorisation demandée puis acceptée', until(lambda: 'NOTIFICATION_CREATE' in evts, 12) and any(c == 'AUTHORIZE' and 'rpc.notifications.read' in a['scopes'] for c, a in heard), [h[0] for h in heard[-9:]]); check('messages : le vocal est toujours là', until(lambda: zone('Voice(Leave)', 'panneau'), 8)); go('Voice(Leave)'); time.sleep(0.8); close(); move(700, 300)
notifs.extend([note('55', 'Messi (#général)', 'on lance une partie ?'), note('66', 'Xavi', 'tu regardes le match'), note('66', 'Xavi', 'ça commence dans dix minutes')])
go('Open(Discord)', 'barre'); check('messages : deux conversations', until(lambda: zone('DcOpen("55")', 'panneau') and zone('DcOpen("66")', 'panneau'), 15), zones()[-9:]); shot('140-messages'); go('DcOpen("66")'); check('messages : conversation ouverte', until(lambda: zone('DcShow("66")', 'panneau'), 4)); shot('141-message-ouvert')
go('Voice(Read("66"))'); check('messages : lue', until(lambda: not zone('DcOpen("66")') and zone('DcOpen("55")'), 5)); go('DcOpen("55")'); go('DcShow("55")'); check('messages : salon ouvert dans Discord', until(lambda: ('SELECT_TEXT_CHANNEL', {'channel_id': '55', 'timeout': 5}) in heard, 6), heard[-3:]); time.sleep(5); [subprocess.run(['taskkill', '/f', '/im', x], capture_output=True) for x in ('msedge.exe', 'chrome.exe')]; time.sleep(1.5); close() if panel() else None; move(700, 300)
# vocal en tout petit : épinglé, il sert, il redevient grand
go('Open(Discord)', 'barre'); go('Voice(Join('); time.sleep(1); go('Mini(true)'); check('vocal mini : épinglé', until(lambda: [s[0] for s in conf()['stuck']] == ['discord-mini'], 4), conf()['stuck']); click((700, 200)); time.sleep(0.8); shot('132-vocal-mini')
go('Voice(Mute(false))', 'epingle') if zone('Voice(Mute(false))', 'epingle') else None; time.sleep(0.6); n = len(heard); go('Voice(Mute(true))', None); check('vocal mini : micro coupé', until(lambda: ('SET_VOICE_SETTINGS', {'mute': True}) in heard[n:], 4), heard[-3:]); go('Voice(Mute(false))', None); x_, y_ = [(int(x), int(y)) for n, a, x, y in zones() if a == 'Carry'][-1]; n = len(heard); move(x_, y_); [(u.mouse_event(0x800, 0, 0, 120, 0), time.sleep(0.15)) for _ in range(5)]; check('molette : volume d\'une personne, petit vocal', until(lambda: any(c == 'SET_USER_VOICE_SETTINGS' and a['volume'] > 100 for c, a in heard[n:]), 5), heard[-3:]); shot('143-molette-vocal'); go('Mini(false)', None); check('vocal mini : en grand', until(lambda: zone('Mini(true)', 'panneau'), 5)); n = len(heard); move(*zone('Slide(Voice(1))', 'panneau')); [(u.mouse_event(0x800, 0, 0, -120 & 0xffffffff, 0), time.sleep(0.15)) for _ in range(3)]; check('molette : volume d\'une personne, panneau', until(lambda: any(c == 'SET_USER_VOICE_SETTINGS' for c, a in heard[n:]), 5), heard[-3:]); shot('133-vocal-grand')
go('Voice(Leave)'); time.sleep(0.6); move(*zone('Carry', 'panneau')); go('Stick'); check('vocal mini : désépinglé', until(lambda: not conf()['stuck'], 4)); close(); move(700, 300); time.sleep(1)
# raccourci à deux étapes, et création d'un autre
go('Open(Deck)', 'barre'); shot('30-raccourcis'); go('Deck("r1")')
check('raccourci : les deux étapes sont faites', until(lambda: (OUT / 'commande.txt').exists() and (OUT / 'commande2.txt').exists(), 5))
go('Open(Deck)', 'barre'); go('DeckNew'); text('Essai'); go('DeckKind(2)'); text('ctrl+truc'); time.sleep(0.8); shot('31-raccourci'); close(); time.sleep(0.6)
go('Open(Deck)', 'barre'); click(until(lambda: zone('Deck("r1")', 'panneau'), 6), right=True); go('DeckBar("r1")'); check('raccourci posé sur la barre', until(lambda: zone('Deck("r1")', 'barre'), 5)); shot('100-raccourci-barre')
(OUT / 'commande.txt').unlink(missing_ok=True); go('Deck("r1")', 'barre'); check('raccourci lancé depuis la barre', until(lambda: (OUT / 'commande.txt').exists(), 5)); time.sleep(1)
go('Deck("r1")', 'barre', right=True); go('DeckBar("r1")'); check('raccourci retiré de la barre', until(lambda: not zone('Deck("r1")', 'barre'), 5))
deck = json.loads((DIR / 'reglages.json').read_text(encoding='utf8'))['deck']
check('raccourci créé et gardé', len(deck) == 2 and deck[1]['label'] == 'Essai' and deck[1]['steps'][0] == {'type': 'keys', 'value': 'ctrl+truc', 'wait': 0}, deck)
# couleur de dossier
pins = lambda: json.loads((DIR / 'reglages.json').read_text(encoding='utf8'))['pins']; inside = lambda: [x['name'] for x in next(p for p in pins() if p.get('id') == 'outils')['apps']]
import ctypes.wintypes
def title(h): t = ctypes.create_unicode_buffer(200); u.GetWindowTextW(h, t, 200); return t.value
def drag(a, b):
    move(*a); u.mouse_event(2, 0, 0, 0, 0); time.sleep(0.1)
    for i in range(1, 13): move(a[0] + (b[0] - a[0]) * i // 12, a[1] + (b[1] - a[1]) * i // 12)
    time.sleep(0.3)
def drop(): u.mouse_event(4, 0, 0, 0, 0); time.sleep(0.9)
go('Open(Folder', 'barre'); check('dossier : pas de couleurs sans le stylo', zone('Run(', 'panneau') and not zone('Color(', 'panneau'))
first, second = [(int(x), int(y)) for n, a, x, y in zones() if n == 'panneau' and a.startswith('Run(')][:2]; was = inside()
# posée au milieu d'une autre : un dossier dans le dossier, qui se défait sur place ; au bord : elle change de place
sub = lambda: [[y['name'] for y in x['apps']] for x in next(p for p in pins() if p.get('id') == 'outils')['apps'] if x.get('type') == 'folder']
drag(second, first); shot('170-sous-dossier-pose'); drop(); check('dossier : une app posée sur une autre fait un sous-dossier', until(lambda: sub() == [was], 5) and len(inside()) == 1, pins()); shot('171-sous-dossier'); go('DeleteFolder("d'); check('sous-dossier défait sur place', until(lambda: inside() == was, 5), pins()); time.sleep(0.6)
go('Open(Folder', 'barre'); until(lambda: zone('Run(', 'panneau'), 5); time.sleep(0.6); first, second = [(int(x), int(y)) for n, a, x, y in zones() if n == 'panneau' and a.startswith('Run(')][:2]
drag(first, (second[0] + (second[0] - first[0]) * 9 // 20, second[1])); shot('78-deplace'); drop(); check('dossier : une app change de place', until(lambda: inside() == was[::-1]) and zone('Run(', 'panneau'), (was, inside())); shot('79-deplacee')
go('Rename("outils")'); check('dossier : couleurs avec le stylo', until(lambda: zone('Color(', 'panneau'))); time.sleep(0.4)
go('Color("outils", "#9b5de5")', None); time.sleep(0.8); shot('12-couleur'); go('FolderDone'); check('dossier : stylo refermé', until(lambda: not zone('Color(', 'panneau')))
spot = zone('Run(', 'panneau'); name = inside()[0]; drag(spot, (spot[0], spot[1] - 300)); drop(); check('dossier : une app sortie va dans la barre', until(lambda: name not in inside() and name in [p['name'] for p in pins()]), pins()); close(); time.sleep(0.6)
# une app posée sur une autre : un dossier
reg_at = until(lambda: zone('App("' + (W + r'\regedit.exe').lower().replace('\\', '\\\\'), 'barre'), 5); other = zone('App("' + (W + r'\explorer.exe').lower().replace('\\', '\\\\'), 'barre')
both = lambda: [sorted(x['name'] for x in p['apps']) for p in pins() if p.get('name') == 'Dossier']
drag(reg_at, other); time.sleep(0.5); shot('99-pose-sur-app'); drop(); check('app posée sur une autre : dossier', until(lambda: both() == [['Explorateur', 'Regedit']], 5), pins()); shot('99-dossier-cree'); close(); time.sleep(0.4)
click(until(lambda: zone('Open(Folder("d', 'barre'), 5) or (0, 0), right=True); go('DeleteFolder('); check('dossier défait', until(lambda: not both() and 'Regedit' in [p['name'] for p in pins()], 5), pins()); time.sleep(0.6)
drag(until(lambda: zone('App("' + (W + r'\regedit.exe').lower().replace('\\', '\\\\'), 'barre'), 5), zone('Open(Folder', 'barre')); drop(); check('dossier : rangée de nouveau', until(lambda: name in inside()), pins()); move(600, 300)
check('couleur du dossier enregistrée', '#9b5de5' in (DIR / 'reglages.json').read_text(encoding='utf8'))
# une tuile en icône seule, puis en grand
until(lambda: zone('Open(Todos)', 'barre'), 12); time.sleep(0.6)  # « Annuler » prend la place des tâches pendant 8 s
wide = lambda: zone('Open(Agenda)', 'barre')[0] - zone('Open(Start)', 'barre')[0]; w0 = wide(); go('Open(Todos)', 'barre', right=True); shot('82-menu-tuile'); go('Small("todos")'); time.sleep(1.2)
check('tuile en icône seule', until(lambda: wide() < w0 - 60, 4) and json.loads((DIR / 'reglages.json').read_text(encoding='utf8'))['small'][''] == ['todos'], (w0, wide())); shot('83-icone-seule')
go('Open(Todos)', 'barre', right=True); go('Small("todos")'); check('tuile en grand', until(lambda: abs(wide() - w0) < 12, 5), (w0, wide())); time.sleep(0.5)
# limites de Claude en trois tailles
large = lambda: json.loads((DIR / 'reglages.json').read_text(encoding='utf8')); w0 = wide()
go('Open(Ai)', 'barre', right=True); shot('108-claude-tailles'); go('TileSize("ai", 2)'); check('Claude en grand', until(lambda: large()['large'][''] == ['ai'], 5)); time.sleep(1); shot('109-claude-grand')
go('Open(Ai)', 'barre', right=True); go('TileSize("ai", 0)'); check('Claude en petit', until(lambda: 'ai' in large()['small'][''] and not large()['large'][''], 5), large()['small']); time.sleep(0.8)
go('Open(Ai)', 'barre', right=True); go('TileSize("ai", 1)'); check('Claude en moyen', until(lambda: 'ai' not in large()['small'][''], 5), large()['small']); time.sleep(0.8)
# trois blocs : clic droit, puis une ligne glissée dans les réglages
tl = lambda: json.loads((DIR / 'reglages.json').read_text(encoding='utf8'))['tiles']; back = tl(); x0 = zone('Open(Foot)', 'barre')[0]
go('Open(Foot)', 'barre', right=True); shot('93-blocs-menu'); go('Side("foot", 2)'); check('tuile mise à droite', until(lambda: '|' in tl() and tl().index('foot') > len(tl()) - tl()[::-1].index('|') - 1, 5), tl()); time.sleep(0.8); check('elle a bougé', zone('Open(Foot)', 'barre')[0] > x0 + 60); shot('94-a-droite')
go('Open(Start)', 'barre'); go('Open(Settings)'); go('Tab(1)'); time.sleep(0.6); rows = [(a, int(x), int(y)) for n, a, x, y in zones() if n == 'panneau' and a.startswith('TileRow(')]; a2, b2 = rows[2], rows[3]; o0 = tl()
drag((a2[1] - 150, a2[2]), (b2[1] - 150, b2[2] + 14)); drop(); shot('95-ligne-glissee'); check('ligne glissée : ordre changé', until(lambda: tl() != o0 and sorted(tl()) == sorted(o0), 5), (o0, tl())); close()
go('Open(Foot)', 'barre', right=True); go('Side("foot", 1)'); check('tuile remise au milieu', until(lambda: tl().index('foot') < len(tl()) - tl()[::-1].index('|') - 1, 5), tl()); time.sleep(0.6)
# app ouverte dans un dossier : vue au survol, marquée dedans, et ramenée par un clic
subprocess.Popen([W + r'\regedit.exe']); reg_w = lambda: u.FindWindowW('RegEdit_RegEdit', None); until(reg_w, 20); time.sleep(2); u.ShowWindow(reg_w(), 6); time.sleep(0.8)
move(*zone('Open(Folder', 'barre')); check('dossier survolé : aperçu de ses fenêtres', until(lambda: any(z[0] == 'bulle' and z[1].startswith('Window(') for z in zones()), 5)); shot('103-dossier-survol')
go('Open(Folder', 'barre'); in_reg = lambda: next(((int(x), int(y)) for n, a, x, y in zones() if n == 'panneau' and a.startswith('Run(') and 'regedit' in a.lower()), None); until(in_reg, 5); time.sleep(0.6); shot('104-dossier-ouvert')
click(in_reg()); check('app déjà ouverte : le dossier la ramène', until(lambda: not u.IsIconic(reg_w()) and u.GetForegroundWindow() == reg_w(), 5)); subprocess.run(['taskkill', '/f', '/im', 'regedit.exe'], capture_output=True); move(600, 300); time.sleep(0.8)
# clic molette dans un dossier : l'app s'ouvre, le dossier reste, et se ferme quand la souris le quitte
def middle(p): move(*p); u.mouse_event(32, 0, 0, 0, 0); time.sleep(0.05); u.mouse_event(64, 0, 0, 0, 0); time.sleep(0.7)
go('Open(Folder', 'barre'); until(in_reg, 5); time.sleep(0.6); middle(in_reg()); check('molette : app ouverte, dossier resté', until(reg_w, 20) and time.sleep(2.5) is None and in_reg(), zones()[-5:]); shot('142-molette')
middle(in_reg()); check('molette : une seconde fois, toujours là', in_reg()); move(300, 200); check('molette : il se ferme quand la souris le quitte', until(lambda: not panel(), 4)); subprocess.run(['taskkill', '/f', '/im', 'regedit.exe'], capture_output=True); move(600, 300); time.sleep(0.8)
# apps : lancer, aperçu, réduire, remontrer
app = lambda: zone('App("' + (W + r'\System32\charmap.exe').lower().replace('\\', '\\\\'), 'barre')
def charmap():
    h = u.FindWindowW(None, 'Character Map') or u.FindWindowW('MyUGrid', None)
    if not h: h = next((w for w in tops() if exe(w).endswith('charmap.exe')), 0)
    return h
def tops():
    l = []; F = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)
    u.EnumWindows(F(lambda h, _: (l.append(h) if u.IsWindowVisible(h) else None) or True), 0); return l
def exe(h):
    d = wintypes.DWORD(); u.GetWindowThreadProcessId(h, ctypes.byref(d))
    try: return psutil.Process(d.value).exe().lower()
    except Exception: return ''
click(app())
check('une app se lance', until(charmap, 20)); until(lambda: u.GetForegroundWindow() == charmap() and u.GetWindowTextLengthW(charmap()), 15); time.sleep(2)  # machine lente : la fenêtre s'affiche après coup
h = charmap(); move(*app()); time.sleep(1.0); shot('13-apercu')
check('aperçu de la fenêtre', until(lambda: any(z[0] == 'bulle' and z[1].startswith('Window(') for z in zones()), 4))
click(app()); check('un clic la réduit', until(lambda: u.IsIconic(h), 3))
click(app()); check('un autre la ramène', until(lambda: not u.IsIconic(h) and u.GetForegroundWindow() == h, 3))
key(91, 0x33); check('Win+3 : la troisième case, réduite', until(lambda: u.IsIconic(h), 3)); key(91, 0x33); check('Win+3 : ramenée', until(lambda: not u.IsIconic(h), 3)); time.sleep(0.5)
click(app(), right=True); check('menu du clic droit', panel()); shot('14-menu'); close()
u.ShowWindow(h, 3); time.sleep(1.6); shot('15-agrandie')
r = wintypes.RECT(); u.GetWindowRect(h, ctypes.byref(r))
u.ShowWindow(h, 9); u.PostMessageW(h, 16, 0, 0); time.sleep(1)
# supprimer un raccourci, puis changer d'avis
decks = lambda: len(json.loads((DIR / 'reglages.json').read_text(encoding='utf8'))['deck'])
go('Open(Deck)', 'barre'); time.sleep(0.4); go('Deck("r1")', right=True); go('DeckDel("r1")'); close()
check('raccourci supprimé', until(lambda: decks() == 1, 4), decks()); shot('51-annuler')
go('Restore', 'barre'); check('suppression annulée', until(lambda: decks() == 2, 4), decks())
# petit chat (faux Claude) : deux questions, la seconde reprend la discussion
go('Open(Ai)', 'barre'); time.sleep(0.4); go('Open(Chat)'); go('ChatModel(0)'); check('chat : modèle choisi', until(lambda: json.loads((DIR / 'reglages.json').read_text(encoding='utf8'))['chat_model'] == 'haiku', 4)); go('Focus(Chat)'); text('salut'); key(13); check('chat : réponse', until(lambda: zone('ChatCopy(1)', 'panneau'), 10)); time.sleep(1.5)
text('encore'); key(13); check('chat : la suite', until(lambda: zone('ChatCopy(3)', 'panneau'), 10)); time.sleep(1); shot('63-chat'); go('ChatCopy(3)'); close()
clip = subprocess.run(['powershell', '-NoProfile', '-Command', 'Get-Clipboard'], capture_output=True, text=True).stdout.strip(); check('chat : copié, discussion reprise', 'encore' in clip and clip.endswith('--resume'), clip)
# sauvegarde : enregistrer, changer le fichier, le reprendre
SAVE = OUT / 'sauvegarde.json'
def options(): go('Open(Start)', 'barre'); go('Open(Settings)'); go('Tab(2)')
def typed():  # champ « Nom du fichier » de la fenêtre de Windows
    out = []
    @ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)
    def each(h, _):
        c = ctypes.create_unicode_buffer(64); u.GetClassNameW(h, c, 64)
        if c.value == 'Edit' and u.IsWindowVisible(h): b = ctypes.create_unicode_buffer(520); u.SendMessageW(wintypes.HWND(h), 13, 520, b); out.append(b.value)
        return True
    u.EnumChildWindows(wintypes.HWND(u.GetForegroundWindow()), each, 0); return out
def settings(act):
    options(); go(act); until(typed, 10); time.sleep(2)
    for _ in range(4):  # Windows perd parfois les premières lettres
        key(17, 65); text(str(SAVE)); time.sleep(0.5)
        if str(SAVE) in typed(): break
        print('nom retapé :', typed()); time.sleep(1.5)
    shot('64-' + act); key(13)
settings('Export'); check('sauvegarde enregistrée', until(SAVE.exists, 6)); time.sleep(0.5)
v = json.loads(SAVE.read_text(encoding='utf8')); v['fichiers']['reglages.json']['seconds'] = True; v['fichiers']['taches.json'][0]['text'] = 'Reprise'; SAVE.write_text(json.dumps(v), encoding='utf8'); close()
settings('Import'); check('sauvegarde reprise', until(lambda: conf()['seconds'] and conf()['replace'] and 'Reprise' in (DIR / 'taches.json').read_text(encoding='utf8'), 6), conf()); close(); time.sleep(1)
# dossiers des notes et des dessins, chacun le sien
MINE = {}
for art in ('false', 'true'):
    d = OUT / f'choix {art}'; d.mkdir(exist_ok=True); MINE[art] = str(d)
    go('Open(Postit)', 'barre'); go('Open(Notes)'); time.sleep(0.8); shot('84-dossiers'); go(f'NoteDir({art})'); until(typed, 10); time.sleep(2)
    for _ in range(4):
        key(17, 65); text(str(d)); time.sleep(0.5)
        if str(d) in typed(): break
        time.sleep(1.5)
    key(13); time.sleep(1.5)
    if u.GetForegroundWindow() and typed(): shot('85-choix'); key(13); time.sleep(1)
check('dossiers des notes et des dessins', until(lambda: conf()['notes'] == MINE['false'] and conf()['drawings'] == MINE['true'], 5), (conf()['notes'], conf()['drawings'])); close(); time.sleep(0.6)
# renommer une app
click(app(), right=True); go('NameApp'); text('Lettres'); shot('47-renommer'); key(13); time.sleep(1.2)
names = json.loads((DIR / 'reglages.json').read_text(encoding='utf8'))['names']; check('app renommée', any(k.endswith('charmap.exe') and v == 'Lettres' for k, v in names.items()), names)
# plein écran : la barre se range, revient avec la souris immobile au bord, puis repart
def shown():
    for h in tops():
        b = ctypes.create_unicode_buffer(64); u.GetClassNameW(h, b, 64); r = wintypes.RECT(); u.GetWindowRect(h, ctypes.byref(r))
        if b.value == 'AyBar2' and r.right - r.left > 1500: return True
    return False
move(600, 300); film = subprocess.Popen([sys.executable, '-c', "import tkinter; r = tkinter.Tk(); r.configure(bg='#223'); r.attributes('-fullscreen', True); r.after(200, r.focus_force); r.mainloop()"])
check('plein écran : barre rangée', until(lambda: not shown(), 10))
move(960, 1079); check('plein écran : revient au bord', until(shown, 5)); time.sleep(0.6); shot('48-au-bord')
move(600, 300); check('plein écran : repart', until(lambda: not shown(), 5))
# jeu sans bord : Windows peut faire passer la barre derrière tout. Affichée ne suffit pas, elle doit être devant, au bord comme après Alt+Tab
def barre():
    h = None
    while h := u.FindWindowExW(None, h, 'AyBar2', None):
        r = wintypes.RECT(); u.GetWindowRect(h, ctypes.byref(r))
        if r.right - r.left > 1500: return h
def devant(): s = zone('Open(Start)', 'barre'); return s and u.WindowFromPoint(wintypes.POINT(*s)) == barre()
def coule(): u.SetWindowPos(barre(), 1, 0, 0, 0, 0, 0x13)
coule(); move(960, 1079); check('jeu sans bord : barre devant au bord', until(devant, 6)); move(600, 300); until(lambda: not shown(), 5); coule()
autre = subprocess.Popen([sys.executable, '-c', "import tkinter; r = tkinter.Tk(); r.geometry('500x300+200+200'); r.after(200, r.focus_force); r.mainloop()"])
check('jeu sans bord : barre devant après Alt+Tab', until(devant, 10) and film.poll() is None); shot('48b-alt-tab'); coule(); check('jeu sans bord : elle repasse devant toute seule', until(devant, 4)); autre.kill(); time.sleep(1)
film.kill(); check('plein écran fini : barre là', until(shown, 5))
# alléger ce PC : couper le démarrage puis tout rendre, effets de Windows, priorité au jeu
import shutil, winreg
FAUX = OUT / 'Programmes'; (FAUX / 'Steam').mkdir(parents=True, exist_ok=True); steam, drive = FAUX / 'Steam' / 'steam.exe', FAUX / 'OneDrive.exe'
for f in (steam, drive): shutil.copy(W + r'\System32\cmd.exe', f)
fonds = [subprocess.Popen([str(f), '/k'], stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, creationflags=0x08000000) for f in (steam, drive)]
CV = r'Software\Microsoft\Windows\CurrentVersion'; RUN = winreg.CreateKey(winreg.HKEY_CURRENT_USER, CV + r'\Run')
for n in ('Steam', 'Avast'): winreg.SetValueEx(RUN, n, 0, winreg.REG_SZ, f'"{steam}" -silent')
def reg(key, name):
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, key) as k: return winreg.QueryValueEx(k, name)[0]
    except FileNotFoundError: return None
allowed = lambda n='Steam': (reg(CV + r'\Explorer\StartupApproved\Run', n) or b'\2')[0]; clear = lambda: reg(CV + r'\Themes\Personalize', 'EnableTransparency')
def moves(): v = ctypes.c_int(); u.SystemParametersInfoW(0x1042, 0, ctypes.byref(v), 0); return bool(v.value)
go('Open(Monitor)', 'barre'); time.sleep(1.2); go('Open(Lighten)'); check('alléger : liste', until(lambda: zone('Lighten("run:Steam"', 'panneau'), 10)); time.sleep(0.6); shot('76-alleger')
check('alléger : antivirus jamais proposé', not zone('Lighten("run:Avast"', 'panneau'))
go('LightenAll'); check('alléger : coupée comme le fait Windows', until(lambda: allowed() == 3) and allowed('Avast') == 2 and reg(CV + r'\Run', 'Steam'), allowed()); time.sleep(1.2); shot('77-allege')
check('alléger : retenue', until(lambda: conf()['cut'] == ['run:Steam']), conf()['cut']); go('LightenBack'); check('alléger : tout rendu', until(lambda: allowed() == 2 and not conf()['cut']), allowed()); time.sleep(1)
c0, m0 = clear() != 0, moves(); go('Clear('); check('transparence changée', until(lambda: (clear() != 0) != c0), clear()); time.sleep(1); go('Clear('); check('transparence rendue', until(lambda: (clear() != 0) == c0), clear())
go('Moves('); check('animations changées', until(lambda: moves() != m0)); time.sleep(1); go('Moves('); check('animations rendues', until(lambda: moves() == m0)); close()
class Eco(ctypes.Structure): _fields_ = [('v', ctypes.c_ulong), ('mask', ctypes.c_ulong), ('state', ctypes.c_ulong)]
def eco(pid):
    k = ctypes.WinDLL('kernel32'); k.OpenProcess.restype = ctypes.c_void_p; h = k.OpenProcess(0x1000, False, pid); s = Eco(1); k.GetProcessInformation(ctypes.c_void_p(h), 4, ctypes.byref(s), 12); k.CloseHandle(ctypes.c_void_p(h)); return s.state & 1
GAME = r'System\GameConfigStore\Children\aybar-essai'; winreg.SetValueEx(winreg.CreateKey(winreg.HKEY_CURRENT_USER, GAME), 'MatchedExeFullPath', 0, winreg.REG_SZ, sys.executable)
go('Open(Agenda)', 'barre'); go('Focus(Plan)'); text('Kine dans 28 min'); key(13); time.sleep(1.5); close()  # de quoi remplir le résumé après la partie
was = plan(); move(600, 300); film = subprocess.Popen([sys.executable, '-c', "import tkinter; r = tkinter.Tk(); r.configure(bg='#132'); r.attributes('-fullscreen', True); r.after(200, r.focus_force); r.mainloop()"])
check('jeu : performances élevées', until(lambda: '8c5e7fda' in plan(), 15), plan()); check('jeu : le fond passe après', until(lambda: eco(fonds[1].pid)) and not eco(fonds[0].pid), [eco(f.pid) for f in fonds])
time.sleep(5); film.kill(); check('jeu fini : tout est rendu', until(lambda: plan() == was and not eco(fonds[1].pid), 10), [plan(), eco(fonds[1].pid)])
# réglages par jeu : celui-ci est retenu, son volume est mis puis rendu
check('jeu : retenu', len(conf()['games']) == 1 and 'python' in conf()['games'][0]['key'], conf()['games']); until(lambda: zone('Open(Agenda)', 'panneau'), 16); close(); until(lambda: not panel(), 5); time.sleep(1)
go('Open(Monitor)', 'barre'); go('Open(Games)'); go('GameOpen('); go('GameSet('); check('jeu : volume réglé', until(lambda: conf()['games'][0]['vol'] is not None, 4), conf()['games']); shot('134-jeux'); close()
film = subprocess.Popen([sys.executable, '-c', "import tkinter; r = tkinter.Tk(); r.configure(bg='#132'); r.attributes('-fullscreen', True); r.after(200, r.focus_force); r.mainloop()"]); check('jeu : volume mis', until(lambda: conf()['before'] and conf()['before']['vol'] is not None, 15), conf()['before']); time.sleep(5); film.kill(); check('jeu fini : volume rendu', until(lambda: conf()['before'] is None, 8), conf()['before'])
winreg.DeleteKey(winreg.HKEY_CURRENT_USER, GAME)
for n in ('Steam', 'Avast'): winreg.DeleteValue(RUN, n)
for f in fonds: f.kill()
check('barre revenue après le jeu', until(shown, 5))
check('après la partie : résumé tout seul', until(lambda: zone('Open(Agenda)', 'panneau'), 20), zones()[-6:]); front = exe(u.GetForegroundWindow()); shot('110-apres-partie')
check('résumé : ne prend pas le clavier', front != str(EXE).lower(), front); check('résumé : part tout seul', until(lambda: not panel(), 25))
go('Open(Agenda)', 'barre'); p_ = until(lambda: next(((int(x), int(y)) for n, a, x, y in zones() if n == 'panneau' and 'CalEdit(Some' in a and 'Kine' in a), None), 6); click(p_ or (0, 0), right=True); go('CalDelete('); time.sleep(0.6); close()  # sinon il prend la place des tâches
# nouveautés : AyBar 2, le passage, puis AyBar 1 replié
options(); go('Open(News)'); time.sleep(0.6); shot('56-nouveautes'); go('News(0)')
def bottom(): move(*zone('News(', 'panneau')); [(u.mouse_event(0x800, 0, 0, -120 & 0xffffffff, 0), time.sleep(0.03)) for _ in range(40)]; time.sleep(0.8)
last = lambda: max(int(a[5:-1]) for n, a, *_ in zones() if n == 'panneau' and a.startswith('News('))
bottom(); n0 = last(); check('nouveautés : AyBar 1 se déplie', until(lambda: zone('OldNews', 'panneau'))); go('OldNews'); time.sleep(0.6); bottom(); check('nouveautés : versions d\'AyBar 1', until(lambda: last() > n0 + 5), (n0, last())); shot('57-nouveautes-v1'); close()
# mesure au repos
move(600, 300); time.sleep(4)
q = psutil.Process(p.pid)
spent = lambda: {x.id: x.user_time + x.system_time for x in q.threads()}; before = spent()
for i in range(3):
    a = q.cpu_times(); t = time.time(); time.sleep(15); b = q.cpu_times()
    m = q.memory_full_info()
    print(f'MESURE aybar2 #{i + 1} : privé {m.private / 1e6:.1f} Mo, occupé à lui seul {m.uss / 1e6:.1f} Mo, occupé {m.rss / 1e6:.1f} Mo, processeur {(b.user + b.system - a.user - a.system) / (time.time() - t) * 100:.2f} % d\'un cœur, exe {EXE.stat().st_size / 1e6:.2f} Mo', flush=True)
def module(tid):  # bibliothèque où le fil a commencé
    k = ctypes.WinDLL('kernel32'); k.OpenThread.restype = k.OpenProcess.restype = ctypes.c_void_p; at = ctypes.c_uint64(); mods = (ctypes.c_uint64 * 512)(); n = ctypes.c_uint32(); info = (ctypes.c_uint64 * 3)(); s = ctypes.create_unicode_buffer(260)
    ctypes.windll.ntdll.NtQueryInformationThread(ctypes.c_void_p(k.OpenThread(0x40, False, tid)), 9, ctypes.byref(at), 8, None); h = ctypes.c_void_p(k.OpenProcess(0x410, False, q.pid)); k.K32EnumProcessModules(h, mods, ctypes.sizeof(mods), ctypes.byref(n))
    for m in mods[:n.value // 8]:
        k.K32GetModuleInformation(h, ctypes.c_void_p(m), ctypes.byref(info), 24)
        if m <= at.value < m + (info[1] & 0xffffffff): k.K32GetModuleBaseNameW(h, ctypes.c_void_p(m), s, 260); return s.value
    return '?'
after = spent(); used = {k: round(v - before.get(k, 0), 2) for k, v in after.items()}
face = next((u.GetWindowThreadProcessId(h, None) for h in tops() if exe(h) == str(EXE).lower()), 0)
print('MESURE fils au repos (s, en 45 s) : interface', used.pop(face, '?'), ', autres', sorted(((v, module(k)) for k, v in used.items() if v > 0.02), reverse=True))
check('toujours en marche', p.poll() is None)
# arrêt brutal : le gardien rend la barre de Windows
p.kill(); check('tué : la barre de Windows revient', until(tray, 6)); shot('16-apres-arret')
# étagère : deux fichiers posés, repris au démarrage
SH = OUT / 'etagere'; (SH / 'arrivee').mkdir(parents=True, exist_ok=True); shelf = [str(SH / 'affiche.txt'), str(SH / 'devis.txt')]
for f in shelf: Path(f).write_text(Path(f).stem, encoding='utf8')
c = conf(); c['stop_at'] = int(time.time()) - 60; c['shelf'] = shelf; c['stuck'] = [['discord', 900, 300]]; (DIR / 'reglages.json').write_text(json.dumps(c), encoding='utf8')
p = start(); until(lambda: not tray(), 12); time.sleep(2)
check('relancé : barre cachée de nouveau', until(lambda: not tray(), 3))  # Explorer la remontre un instant, transparente
check('arrêt : rappel montré', until(lambda: zone('StopLater', 'panneau'), 10), zones()[-6:]); shot('136-arret'); go('StopIn(0)'); check('arrêt : fini', until(lambda: conf()['stop_at'] == 0, 4), conf()['stop_at']); time.sleep(1)
check('épinglé : revient au lancement', until(lambda: zone('Stick', 'epingle'), 6), zones()[-6:]); shot('129-epingle-relance'); go('Stick', 'epingle'); check('épinglé puis désépinglé après relance', until(lambda: not conf()['stuck'], 4)); close()
import ctypes.wintypes
def title(h): t = ctypes.create_unicode_buffer(200); u.GetWindowTextW(h, t, 200); return t.value
def drag(a, b):
    move(*a); u.mouse_event(2, 0, 0, 0, 0); time.sleep(0.2)
    for i in range(1, 25): u.SetCursorPos(a[0] + (b[0] - a[0]) * i // 24, a[1] + (b[1] - a[1]) * i // 24); u.mouse_event(1, 1, 0, 0, 0); u.mouse_event(1, -1 & 0xffffffff, 0, 0, 0); time.sleep(0.03)
    time.sleep(0.6); u.mouse_event(4, 0, 0, 0, 0); time.sleep(1.2)
go('Open(Shelf)', 'barre'); check('étagère : reprise', zone('ShelfItem(1)', 'panneau')); shot('111-etagere')
drag(zone('ShelfItem(0)', 'panneau'), zone('Open(Shelf)', 'barre')); check('étagère : lâché sur la barre', until(lambda: conf()['shelf'] == shelf[::-1], 5), conf()['shelf']); close()
subprocess.Popen(['explorer.exe', str(SH / 'arrivee')]); dest = until(lambda: next((h for h in tops() if title(h).startswith('arrivee')), 0), 15); time.sleep(2)
u.ShowWindow(dest, 9); u.SetWindowPos(dest, 0, 80, 60, 900, 600, 4); time.sleep(1); at_ = zone('Open(Shelf)', 'barre'); go('Open(Shelf)', 'barre'); check('un clic sur une tuile ne la fait pas glisser', zone('Open(Shelf)', 'barre') == at_, (at_, zone('Open(Shelf)', 'barre'))); drag(until(lambda: zone('ShelfItem(1)', 'panneau')), (700, 400))
check('étagère : copié ailleurs, original gardé', until(lambda: (SH / 'arrivee' / 'affiche.txt').exists(), 8) and Path(shelf[0]).exists(), list((SH / 'arrivee').iterdir())); shot('112-etagere-lache'); close()
u.PostMessageW(dest, 16, 0, 0); time.sleep(0.6); go('Open(Shelf)', 'barre'); go('ShelfClear'); check('étagère vidée, fichiers intacts', until(lambda: not conf()['shelf'] and not zone('Open(Shelf)', 'barre')) and all(Path(f).exists() for f in shelf))
# « ça bug » : le rapport arrive dans le presse-papiers, sans le nom de la personne
go('Open(Start)', 'barre'); text('signaler'); time.sleep(0.8); key(13); go('Focus(Bug)'); text('essai du rapport'); go('Report'); import tkinter; tk = tkinter.Tk(); tk.withdraw(); rep = until(lambda: (lambda s: 'Journal' in s and s)(tk.clipboard_get()), 5) or ''; tk.destroy()
check('ça bug : rapport copié', 'essai du rapport' in rep and rep.startswith('AyBar 2.0.0') and 'Windows' in rep, rep[:400]); check('ça bug : rien de personnel', os.environ['USERNAME'].lower() not in rep.lower(), rep[-600:]); (OUT / 'rapport.txt').write_text(rep, encoding='utf8'); shot('135-bug'); close()
# une idée : écrite sur deux lignes, copiée, brouillon gardé
close() if panel() else None
go('Open(Start)', 'barre'); text('proposer'); time.sleep(0.8); key(13); check('idée : panneau ouvert', until(lambda: zone('Focus(Idea)', 'panneau'), 5)); text('une manette'); key(13); text('et sa batterie'); shot('155-idee'); go('IdeaCopy'); tk = tkinter.Tk(); tk.withdraw(); rep_ = until(lambda: (lambda s: 'manette' in s and s)(tk.clipboard_get()), 5) or ''; tk.destroy()
check('idée : copiée avec la version', rep_.startswith('Idée pour AyBar (2.') and rep_.replace('\r', '').endswith('une manette\net sa batterie'), rep_); close()
# météo complète : depuis l'agenda, un autre jour, puis retour
go('Open(Agenda)', 'barre'); shot('156-meteo-agenda'); go('Open(Weather)'); check('météo : sept jours', until(lambda: zone('Sky(6)', 'panneau'), 5), zones()[-9:]); go('Sky(2)'); time.sleep(0.5); shot('156-meteo'); go('Open(Agenda)', 'panneau'); check('météo : retour à l\'agenda', until(lambda: zone('Focus(Plan)', 'panneau'), 5))
close(); go('Open(Agenda)', 'barre'); go('Open(Weather)'); go('Set("rain"'); check('pluie : annoncée avant', until(lambda: zone('NoticeGo', 'barre'), 12)); shot('157-pluie'); close(); go('NoticeGo', 'barre'); check('pluie : l\'annonce ouvre la météo', until(lambda: zone('Sky(6)', 'panneau'), 5)); close()
# pourquoi ça rame : mesure en vrai, une réponse, puis retour
go('Open(Start)', 'barre'); text('rame'); time.sleep(0.8); key(13); check('ça rame : mesuré', until(lambda: zone('LagAgain', 'panneau'), 25), zones()[-6:]); shot('158-rame'); go('LagBack'); check('ça rame : retour aux ressources', until(lambda: zone('Boost', 'panneau'), 5)); close()
# téléchargement : rien tant qu'il n'est pas fini, puis dans la barre ; gardés, deux photos deviennent un PDF
from PIL import Image as Im
part = RECUS / 'recto.jpg.crdownload'; Im.effect_noise((2400, 1600), 60).convert('RGB').save(part, 'JPEG', quality=95); time.sleep(2.5); check('téléchargement : pas annoncé avant la fin', not zone('Open(Shelf)', 'barre'))
part.rename(RECUS / 'recto.jpg'); check('téléchargement : dans la barre', until(lambda: zone('Open(Shelf)', 'barre'), 8)); shot('159-recu'); go('Open(Shelf)', 'barre'); go('GotKeep(0)'); check('téléchargement : gardé', until(lambda: conf()['shelf'] == [str(RECUS / 'recto.jpg')], 5), conf()['shelf']); close()
Im.effect_noise((900, 1300), 60).convert('RGB').save(RECUS / 'verso.jpg', quality=95); time.sleep(2); go('Open(Shelf)', 'barre'); go('GotKeep(0)'); until(lambda: len(conf()['shelf']) == 2, 5); shot('160-papiers'); go('Paper(true)'); PDF = RECUS / 'recto (réuni).pdf'
check('papiers : un seul PDF, à la place des deux', until(lambda: conf()['shelf'] == [str(PDF)] and PDF.read_bytes()[:5] == b'%PDF-', 25), conf()['shelf']); check('papiers : originaux gardés', (RECUS / 'recto.jpg').exists() and (RECUS / 'verso.jpg').exists()); big = PDF.stat().st_size if PDF.exists() else 0; time.sleep(0.6); shot('161-pdf')
go('Paper(false)'); check('papiers : allégé', until(lambda: 'allégé' in conf()['shelf'][0] and 0 < Path(conf()['shelf'][0]).stat().st_size < big, 25), (conf()['shelf'], big)); shot('162-allege'); go('ShelfClear'); close()
close()
# espace de travail : retient les fenêtres, les rouvre à leur place
box = lambda h: (lambda r: (u.GetWindowRect(h, ctypes.byref(r)), (r.left, r.top, r.right - r.left, r.bottom - r.top))[1])(ctypes.wintypes.RECT())
paint = lambda: next((h for h in tops() if exe(h).endswith('mspaint.exe') and box(h)[2] > 400), 0)
subprocess.Popen(['mspaint.exe']); h = until(paint, 15); time.sleep(1.5); u.ShowWindow(h, 9); u.SetWindowPos(h, 0, 220, 90, 840, 560, 4); time.sleep(1.5); at = box(h)
go('Open(Deck)', 'barre'); go('Open(Spaces)'); time.sleep(0.6); shot('149-espace-modeles'); go('SpaceFrom(3)'); neuf = until(lambda: next((b for b in conf()['deck'] if b['label'] == 'Cours et devoirs'), None), 5)
check('modèle : espace rempli', neuf and [p[0] for p in neuf['mood']['panels']] == ['timer', 'todos'] and neuf['mood']['panels'][0][1] < neuf['mood']['panels'][1][1] and neuf['mood']['quiet'], neuf); shot('150-espace-modele'); go(f'DeckDel("{neuf["id"]}")'); check('modèle : supprimé', until(lambda: all(b['id'] != neuf['id'] for b in conf()['deck']), 5))
go('Open(Spaces)'); go('SpaceNew'); time.sleep(0.6); shot('113-espace'); space = lambda: next((b for b in conf()['deck'] if b.get('wins')), None)
check('espace : fenêtres retenues', until(lambda: space() and any(w['app'] == 'mspaint.exe' for w in space()['wins'])), space()); close()
u.PostMessageW(h, 16, 0, 0); check('espace : Paint fermé', until(lambda: not paint(), 8)); time.sleep(1)
go('Open(Deck)', 'barre'); go(f'Deck("{space()["id"]}")'); check('espace : Paint rouvert à sa place', until(lambda: paint() and all(abs(a - b) < 12 for a, b in zip(box(paint()), at)), 20), (box(paint()) if paint() else 0, at)); shot('114-espace-ouvert'); subprocess.run(['taskkill', '/f', '/im', 'mspaint.exe'], capture_output=True); time.sleep(1)
# espace : ambiance, app réduite, app ajoutée ; un second clic rend tout
sid = space()['id']; mine_ = lambda: next(b for b in conf()['deck'] if b['id'] == sid); pins = lambda: {z[1] for z in zones() if z[0] == 'epingle'}
go('Open(Deck)', 'barre'); go(f'Deck("{sid}")', right=True); go(f'Open(DeckEdit("{sid}"))')
while len(mine_()['wins']) > 1: n = len(mine_()['wins']); go(f'SpaceDel({0 if mine_()["wins"][0]["app"] != "mspaint.exe" else 1})'); until(lambda: len(mine_()['wins']) < n, 4) or sys.exit('SpaceDel sans effet')
if not mine_()['wins'][0].get('low'): go('SpaceLow(0)')
go('Focus(DeckValue)'); text('notepad'); time.sleep(0.6); shot('145-espace-ajout'); key(13); check('espace : app ajoutée', until(lambda: len(mine_()['wins']) == 2, 4), mine_()['wins'])
go('SpaceTab(1)'); go('SpacePin("sound")'); go('SpacePin("timer")'); shot('146-espace-ambiance'); check('espace : réglé', until(lambda: [p[0] for p in mine_()['mood']['panels']] == ['sound', 'timer'] and mine_()['wins'][0].get('low'), 4), mine_()); close(); move(700, 300)
mini = lambda: next((h for h in tops() if exe(h).endswith('mspaint.exe') and u.IsIconic(h)), 0)
go('Open(Deck)', 'barre'); go(f'Deck("{sid}")'); check('espace : panneaux épinglés', until(lambda: pins() and sorted(s[0] for s in conf()['stuck']) == ['sound', 'timer'] and conf()['live'] and conf()['live']['panels'] == ['sound', 'timer'], 8), (pins(), conf()['live']))
check('espace : app lancée puis réduite', until(mini, 25)); check('espace : la suivante arrive', until(lambda: any(exe(h).endswith('notepad.exe') for h in tops()), 30)); check('espace : tout est prêt', until(lambda: zone('NoticeOff', 'barre'), 8)); time.sleep(2.5); check('espace : toujours réduite', bool(mini())); shot('147-espace-lance')
go('Open(Deck)', 'barre'); time.sleep(0.6); shot('148-espace-actif'); go(f'Deck("{sid}")'); check('espace : quitté, tout est rendu', until(lambda: not pins() and conf()['live'] is None and not conf()['stuck'], 6), (pins(), conf()['live'], conf()['stuck'])); check('espace : les apps restent', bool(mini()))
subprocess.run(['taskkill', '/f', '/im', 'mspaint.exe'], capture_output=True); subprocess.run(['taskkill', '/f', '/im', 'notepad.exe'], capture_output=True); time.sleep(1)
# ménage : range sans écraser, annule, nettoie ce qui dort
import tempfile
def old(f, t='x', days=5):
    f.parent.mkdir(parents=True, exist_ok=True); f.write_text(t, encoding='utf8'); k = ctypes.WinDLL('kernel32'); k.CreateFileW.restype = ctypes.c_void_p
    h = ctypes.c_void_p(k.CreateFileW(str(f), 0x100, 7, None, 3, 0x02000000, None)); n = int((time.time() - days * 86400 + 11644473600) * 1e7); ft = (ctypes.c_uint32 * 2)(n & 0xffffffff, n >> 32); k.SetFileTime(h, ctypes.byref(ft), None, ctypes.byref(ft)); k.CloseHandle(h)
HOME_ = Path.home(); TRI = HOME_ / 'Documents' / 'À trier' / 'Documents'; TMP = Path(tempfile.gettempdir()).resolve()
old(HOME_ / 'Downloads' / 'aybar-devis.pdf', 'neuf'); old(TRI / 'aybar-devis.pdf', 'ancien'); old(HOME_ / 'Desktop' / 'aybar-photo.png'); (HOME_ / 'Desktop' / 'aybar-projets').mkdir(exist_ok=True); (HOME_ / 'Downloads' / 'aybar-recent.pdf').write_text('x'); old(TMP / 'aybar-dort.log', 'z' * 300000); (TMP / 'aybar-recent.log').write_text('x')
go('Open(Monitor)', 'barre'); go('Open(Tidy)'); check('ménage : lu', until(lambda: zone('TidyGo', 'panneau'), 40)); time.sleep(0.6); shot('115-menage')
go('TidyGo'); check('ménage : rangé sans écraser', until(lambda: (TRI / 'aybar-devis (2).pdf').exists(), 20) and (TRI / 'aybar-devis.pdf').read_text() == 'ancien', list(TRI.iterdir()))
check('ménage : le reste ne bouge pas', (HOME_ / 'Desktop' / 'aybar-projets').is_dir() and (HOME_ / 'Downloads' / 'aybar-recent.pdf').exists() and not (HOME_ / 'Desktop' / 'aybar-photo.png').exists()); until(lambda: zone('TidyBack', 'panneau'), 15); time.sleep(1); shot('116-menage-range')
go('TidyBack'); check('ménage : tout remis', until(lambda: (HOME_ / 'Downloads' / 'aybar-devis.pdf').exists() and (HOME_ / 'Desktop' / 'aybar-photo.png').exists(), 15) and (HOME_ / 'Downloads' / 'aybar-devis.pdf').read_text() == 'neuf'); time.sleep(3)
go('TidyClean'); check('ménage : nettoyé, le récent reste', until(lambda: not (TMP / 'aybar-dort.log').exists(), 60) and (TMP / 'aybar-recent.log').exists()); time.sleep(3); shot('117-menage-nettoye')
old(TMP / 'aybar-dort2.log', 'z' * 300000); go('Open(Monitor)', 'barre'); go('Open(Tidy)'); until(lambda: zone('TidyAll', 'panneau'), 40); shot('125-tout-faire'); go('TidyAll'); check('ménage : tout faire', until(lambda: not (TMP / 'aybar-dort2.log').exists() and not (HOME_ / 'Downloads' / 'aybar-devis.pdf').exists(), 60) and (TRI / 'aybar-devis (2).pdf').exists()); time.sleep(3); go('TidyBack'); until(lambda: (HOME_ / 'Downloads' / 'aybar-devis.pdf').exists(), 15); time.sleep(3)
go('Side("tidy"'); check('ménage : sur la barre', until(lambda: zone('Open(Tidy)', 'barre'), 5)); go('Open(Tidy)', 'barre', right=True); check('ménage : clic droit', zone('TidyGo', 'panneau') and zone('TidyClean', 'panneau')); shot('118-menage-menu'); close()
log_ = lambda: (DIR / 'aybar.log').read_text(encoding='utf8')
# gros fichiers oubliés : trouvés, puis à la corbeille en deux clics
big = HOME_ / 'Videos' / 'aybar-gros.mkv'; old(big, days=200); open(big, 'r+b').truncate(120_000_000); old(HOME_ / 'Videos' / 'aybar-petit.mkv', days=200)
k = ctypes.WinDLL('kernel32'); k.CreateFileW.restype = ctypes.c_void_p; h = ctypes.c_void_p(k.CreateFileW(str(big), 0x100, 7, None, 3, 0, None)); n = int((time.time() - 200 * 86400 + 11644473600) * 1e7); ft = (ctypes.c_uint32 * 2)(n & 0xffffffff, n >> 32); k.SetFileTime(h, ctypes.byref(ft), ctypes.byref(ft), ctypes.byref(ft)); k.CloseHandle(h)
go('Open(Tidy)', 'barre'); go('Open(Big)'); check('gros fichiers : trouvé', until(lambda: zone('BigAsk(0)', 'panneau'), 20) and not zone('BigAsk(1)', 'panneau')); go('BigAsk(0)'); check('gros fichiers : demande avant', until(lambda: zone('BigBin(0)', 'panneau'), 4) and big.exists()); shot('119-gros')
go('BigBin(0)'); check('gros fichiers : à la corbeille', until(lambda: not big.exists(), 10)); time.sleep(1); shot('120-gros-parti'); close()
# grand rangement : un plan, changé à la main, appliqué, annulé
DOC, IMG = HOME_ / 'Documents', HOME_ / 'Pictures'; old(DOC / 'Facture aybar.pdf'); old(DOC / 'CV aybar.pdf'); old(IMG / 'aybar-mystere.png')
go('Open(Tidy)', 'barre'); go('Open(Sort)'); check('grand rangement : plan', until(lambda: zone('SortGo', 'panneau'), 30) and (DOC / 'Facture aybar.pdf').exists()); time.sleep(0.6); shot('126-grand-plan')
go('SortOpen(None)'); go('SortTick('); shot('127-grand-coche'); go('SortPick(true)'); time.sleep(0.6); shot('128-grand-choix'); go('SortNew'); time.sleep(0.4); text('Mes trouvailles'); key(13); time.sleep(0.6); shot('129-grand-nomme')
go('SortGo'); check('grand rangement : appliqué', until(lambda: list(DOC.rglob('Factures/Facture aybar.pdf')) and list(DOC.rglob('Stage et emploi/CV aybar.pdf')) and [d for r_ in (DOC, IMG) for d in r_.glob('Mes trouvailles/*')], 20), [str(x) for x in DOC.rglob('*aybar*')]); until(lambda: zone('TidyBack', 'panneau'), 15); time.sleep(3); shot('130-grand-fait')
go('TidyBack'); check('grand rangement : tout remis', until(lambda: all(f.exists() for f in (DOC / 'Facture aybar.pdf', DOC / 'CV aybar.pdf', IMG / 'aybar-mystere.png')) and not (DOC / 'Factures').exists(), 15)); time.sleep(2); close()
# rangement tout seul : personne devant le PC, puis retour
old(HOME_ / 'Downloads' / 'aybar-seul.pdf'); go('Open(Tidy)', 'barre'); go('TidyAuto'); close(); u.SetCursorPos(600, 300)
check('rangement tout seul', until(lambda: (TRI / 'aybar-seul.pdf').exists() and conf()['tidy_at'] > 0, 30)); time.sleep(4); move(620, 320); time.sleep(1.5); shot('121-rangement-seul')
# texte à l'écran
ecrit = subprocess.Popen([sys.executable, '-c', "import tkinter; r = tkinter.Tk(); r.geometry('800x200+200+200'); r.attributes('-topmost', True); tkinter.Label(r, text='BONJOUR AYBAR 2026', font=('Arial', 40), bg='white', fg='black').pack(expand=True, fill='both'); r.mainloop()"]); time.sleep(3)
subprocess.run(['powershell', '-NoProfile', '-Command', 'Set-Clipboard vide']); go('Open(System)', 'barre'); go('ReadText'); time.sleep(1.2); shot('122-texte-zone'); drag((210, 240), (990, 420)); lu = lambda: subprocess.run(['powershell', '-NoProfile', '-Command', 'Get-Clipboard'], capture_output=True, text=True).stdout.strip()
got = until(lambda: 'BONJOUR' in lu().upper(), 12); shot('123-texte-lu'); check('texte lu à l\'écran', got or "texte à l'écran :" in log_().lower(), lu()); print('TEXTE LU :', lu()); ecrit.kill()
go('Open(System)', 'barre'); go('ReadText'); time.sleep(0.8); key(27); time.sleep(0.6); check('texte : Échap renonce', not any(title(h).startswith('Entoure') for h in tops()))
# barre partagée : rien de personnel, puis reprise et annulée
SAVE = OUT / 'barre.json'; settings('ShareBar'); check('barre partagée', until(SAVE.exists, 6)); time.sleep(0.5); v = SAVE.read_text(encoding='utf8'); close()
check('barre partagée : rien de personnel', not any(w in v for w in ('Users', 'claude\\\\', 'http', '\\\\')), v[:600]); v = json.loads(v); was_ = conf()['tiles']; v['tiles'] = ['start', 'apps', 'clock']; v['size'] = 'l'; SAVE.write_text(json.dumps(v), encoding='utf8')
settings('Import'); check('barre reprise', until(lambda: conf()['tiles'] == ['start', 'apps', 'clock'] and conf()['size'] == 'l', 20), conf()['tiles']); close(); time.sleep(1); shot('124-barre-reprise')
go('Restore', 'barre'); check('barre reprise : annulée', until(lambda: conf()['tiles'] == was_ and conf()['size'] != 'l', 6), conf()['tiles'])
# Lueur : le vrai installeur de GitHub, puis le panneau simple
import urllib.request
def glow(): return json.loads(urllib.request.urlopen('http://127.0.0.1:6743/status', timeout=3).read())
go('Open(Lueur)', 'barre'); shot('101-lueur-proposer'); log_ = lambda: (DIR / 'aybar.log').read_text(encoding='utf8')
for turn in range(4):  # GitHub refuse parfois le téléchargement à cette machine partagée
    lost = log_().count('Téléchargement impossible'); go('GlowGet'); ok = until(lambda: zone('GlowFull', 'panneau') or log_().count('Téléchargement impossible') > lost, 180) and zone('GlowFull', 'panneau')
    if ok: break
    print('Lueur : pas téléchargé, essai', turn + 1); time.sleep(30)
time.sleep(3); shot('102-lueur-couleurs')
check('Lueur installé, panneau simple', (ok and conf()['glow_simple']) or (not ok and 'Téléchargement impossible' in log_()), (DIR / 'aybar.log').read_text(encoding='utf8')[-300:])
if ok:
    go('Lueur(Color('); time.sleep(1.5); g = glow(); check('Lueur : couleur choisie depuis AyBar', g['mode'] == 'static', g)
    subprocess.run([str(Path(os.environ['LOCALAPPDATA']) / 'Programs' / 'Lueur' / 'Lueur.exe'), '--quit'], timeout=30)
close()
go('Open(Agenda)', 'barre', right=True); shot('17-menu-barre'); z = zone('Quit', 'panneau')
check('menu de la barre', z)
if z: click(z)
check('quitter : AyBar s\'arrête', until(lambda: p.poll() is not None, 5)); check('quitter : la barre de Windows revient', until(tray, 5))
if p.poll() is None: p.kill()
# tout premier lancement, avec les réglages d'un faux AyBar 1 : l'accueil s'ouvre seul, l'original ne bouge pas
DATA = OUT / 'neuf'; (DATA / 'AyBar').mkdir(parents=True, exist_ok=True); v1 = DATA / 'AyBar' / 'config.json'
(v1.parent / 'notes.md').write_text('à ne pas perdre', encoding='utf8')
(v1.parent / 'claude-cache.json').write_text(json.dumps({'accounts': [{'dir': str(Path.home() / '.claude'), 'name': 'Essai', 'plan': 'Pro', 'session': {'pct': 85, 'resetsAt': (time.time() + 7200) * 1000}}]}), encoding='utf8')
v1.write_text(json.dumps({'mode': 'light', 'spotifyPins': [{'uri': 'spotify:playlist:71Mkd9dYKJv7Dc25aZnzNc', 'type': 'playlist', 'name': 'Route', 'art': ''}], 'notesDir': str(OUT / 'notes'), 'widgets': ['start', 'apps', 'notes', 'clock'], 'pins': [{'type': 'folder', 'id': 'd1', 'name': 'Outils', 'color': '#3478f6', 'apps': [{'name': 'Regedit', 'path': W + r'\regedit.exe'}]}, {'name': 'Explorateur', 'path': W + r'\explorer.exe'}]}), encoding='utf8')
# une app épinglée dans la barre de Windows : AyBar 1 la montrait sans l'écrire dans ses réglages
TB = DATA / 'Microsoft/Internet Explorer/Quick Launch/User Pinned/TaskBar'; TB.mkdir(parents=True, exist_ok=True)
subprocess.run(['powershell', '-NoProfile', '-Command', f"$l = (New-Object -ComObject WScript.Shell).CreateShortcut('{TB / 'Caracteres.lnk'}'); $l.TargetPath = '{W}\\System32\\charmap.exe'; $l.Save()"], check=True)
was = v1.read_bytes(); ZONES.unlink()
p = subprocess.Popen([str(EXE)], env={**ENV, 'APPDATA': str(DATA), 'AYBAR_DIR': str(DATA / 'AyBar 2')})
check('premier lancement : accueil', until(lambda: ZONES.exists() and zone('Close', 'panneau'), 15)); time.sleep(0.8); shot('45-accueil')
check('premier lancement : la barre de Windows reste', tray())
check('limite à 85 % : avis dans la barre', until(lambda: zone('NoticeOff', 'barre'), 8)); shot('53-avis')
go('Close'); check('accueil refermé', until(lambda: not panel(), 3)); shot('46-au-dessus')
new = json.loads((DATA / 'AyBar 2' / 'reglages.json').read_text(encoding='utf8'))
check('note rapide et playlists reprises', (OUT / 'notes' / "Note d'AyBar 1.md").exists() and new['playlists'] == [{'name': 'Route', 'uri': 'spotify:playlist:71Mkd9dYKJv7Dc25aZnzNc'}], new['playlists'])
check('apps reprises, original intact', [x['name'] for x in new['pins']][:3] == ['Caracteres', 'Explorateur', 'Outils'] and 'notes' in new['tiles'] and v1.read_bytes() == was, new)
go('Open(Agenda)', 'barre', right=True); go('Quit'); check('accueil : quitter', until(lambda: p.poll() is not None, 5)); p.kill() if p.poll() is None else None
# PC neuf, sans AyBar 1 : la barre se remplit toute seule et prend la place de celle de Windows
# faux Twitch : le code est « tapé » à la deuxième demande ; `direct` : les chaînes en cours
direct, demandes = [], []
class Twitch(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def rend(self, code, v, kind='application/json'):
        b = v if isinstance(v, bytes) else json.dumps(v).encode()
        self.send_response(code); self.send_header('Content-Type', kind); self.send_header('Content-Length', str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_POST(self):
        q = self.rfile.read(int(self.headers.get('Content-Length') or 0)).decode(); demandes.append((self.path, q))
        if self.path == '/oauth2/device': self.rend(200, {'device_code': 'd1', 'user_code': 'ABCDEFGH', 'verification_uri': 'https://www.twitch.tv/activate', 'interval': 1, 'expires_in': 600})
        elif sum('device_code=d1' in x[1] for x in demandes) < 2: self.rend(400, {'status': 400, 'message': 'authorization_pending'})
        else: self.rend(200, {'access_token': 'a', 'refresh_token': 'r', 'expires_in': 14400})
    def do_GET(self):
        demandes.append((self.path, self.headers.get('Authorization') or ''))
        if self.path == '/oauth2/validate': self.rend(200, {'user_id': '7', 'login': 'essai'})
        elif self.path.startswith('/helix/streams/followed'): self.rend(200, {'data': direct})
        elif self.path.startswith('/helix/channels/followed'): self.rend(200, {'data': [{'broadcaster_id': '1', 'broadcaster_login': 'lapote', 'broadcaster_name': 'LaPote'}, {'broadcaster_id': '2', 'broadcaster_login': 'kamet0', 'broadcaster_name': 'Kameto'}], 'pagination': {}})
        elif self.path.startswith('/helix/users'): self.rend(200, {'data': [{'id': '1', 'profile_image_url': f'http://127.0.0.1:{tw.server_port}/image'}]})
        else: self.rend(404, {})
tw = ThreadingHTTPServer(('127.0.0.1', 0), Twitch); threading.Thread(target=tw.serve_forever, daemon=True).start()
# faux TVmaze : le prochain épisode sort dans `sortie`
sortie = [0]
class Tv(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self):
        at = lambda t: time.strftime('%Y-%m-%dT%H:%M:%S+00:00', time.gmtime(t)); ep = lambda i, n, t: {'id': i, 'season': 3, 'number': n, 'airstamp': at(t)}
        s = {'id': 7, 'name': 'Severance', 'status': 'Running', 'premiered': '2022-02-18', 'image': None}
        b = json.dumps(([] if 'atelier' in self.path else [{'show': s}]) if self.path.startswith('/search') else {**s, '_embedded': {'previousepisode': ep(1, 4, sortie[0] - 9e5), 'nextepisode': ep(2, 5, sortie[0]), 'episodes': [ep(8, 3, sortie[0] - 2e6), ep(1, 4, sortie[0] - 9e5), ep(2, 5, sortie[0]), ep(9, 6, sortie[0] + 3e5)]}}).encode()
        self.send_response(200); self.send_header('Content-Length', str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_POST(self):  # AniList : le titre français d'un anime
        self.rfile.read(int(self.headers.get('Content-Length') or 0)); b = json.dumps({'data': {'Page': {'media': [{'title': {'english': 'Witch Hat', 'romaji': 'Tongari'}}]}}}).encode()
        self.send_response(200); self.send_header('Content-Length', str(len(b))); self.end_headers(); self.wfile.write(b)
tv = ThreadingHTTPServer(('127.0.0.1', 0), Tv); threading.Thread(target=tv.serve_forever, daemon=True).start()
# faux Transitous : une gare, le RER D dans les deux sens, un train supprimé puis un en retard
gare = []
class Trains(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self):
        gare.append((self.path, self.headers.get('User-Agent') or '')); at = lambda m: time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime(time.time() + m * 60 + 30))
        st = lambda d, to, plan, m, off=False: {'mode': 'REGIONAL_RAIL', 'routeId': 'D', 'directionId': d, 'headsign': 'ROPE', 'routeShortName': 'D', 'routeColor': '00643c', 'tripTo': {'name': to}, 'realTime': True, 'cancelled': off, 'place': {'name': 'Gare de Lyon', 'scheduledDeparture': at(plan), 'departure': at(m), 'track': '3'}}
        b = json.dumps([{'type': 'STOP', 'id': 'g1', 'name': 'Gare de Lyon', 'modes': ['REGIONAL_RAIL'], 'areas': [{'name': 'Paris', 'default': True}]}] if '/geocode' in self.path else {'stopTimes': [st('1', 'Melun', 4, 4, True), st('1', 'Corbeil', 7, 9), st('0', 'Orry', 5, 5), st('1', 'Melun', 24, 24)]}).encode()
        self.send_response(200); self.send_header('Content-Length', str(len(b))); self.end_headers(); self.wfile.write(b)
rer = ThreadingHTTPServer(('127.0.0.1', 0), Trains); threading.Thread(target=rer.serve_forever, daemon=True).start()
# faux OBS : un journal, un profil, et F9 qui sauve un clip
OBS = OUT / 'obs'; (OBS / 'logs').mkdir(parents=True, exist_ok=True); (OBS / 'basic' / 'profiles' / 'Clips').mkdir(parents=True, exist_ok=True); OLOG = OBS / 'logs' / '2026-12-29 18-00-00.txt'
(OBS / 'user.ini').write_text('[Basic]\nProfile=Clips\nProfileDir=Clips\n', encoding='utf8'); (OBS / 'basic' / 'profiles' / 'Clips' / 'basic.ini').write_text('[General]\nName=Clips\n[SimpleOutput]\nRecRB=true\nRecRBTime=60\n[Hotkeys]\nReplayBuffer={"ReplayBuffer.Save": [{"key": "OBS_KEY_F9"}]}\n', encoding='utf8')
def olog(s):
    with OLOG.open('a', encoding='utf8') as f: f.write(f'18:00:00.000: {s}\n')
def clips():  # comme OBS : le clavier est regardé toutes les 25 ms
    n, was = 0, False
    while True:
        on = bool(u.GetAsyncKeyState(0x78) & 0x8000)
        if on and not was: n += 1; time.sleep(0.4); olog(f"[ffmpeg muxer: 'Replay'] Wrote replay buffer to 'D:/Clips/essai {n}.mp4'")
        was = on; time.sleep(0.025)
threading.Thread(target=clips, daemon=True).start(); olog('Profil lu')
NEUF = OUT / 'pc-neuf'; NEUF.mkdir(exist_ok=True); ZONES.unlink(missing_ok=True); F2 = NEUF / 'AyBar 2' / 'reglages.json'
NEUF_ENV = {**ENV, 'APPDATA': str(NEUF), 'AYBAR_DIR': str(NEUF / 'AyBar 2'), 'AYBAR_IDS': ',essai', 'AYBAR_OBS': str(OBS), 'AYBAR_SERIES': f'http://127.0.0.1:{tv.server_port}', 'AYBAR_TRANSPORTS': f'http://127.0.0.1:{rer.server_port}', 'AYBAR_TWITCH': f'http://127.0.0.1:{tw.server_port}'}; p = subprocess.Popen([str(EXE)], env=NEUF_ENV)
check('PC neuf : accueil', until(lambda: ZONES.exists() and zone('Install', 'panneau'), 20)); mine = lambda: json.loads(F2.read_text(encoding='utf8'))
check('PC neuf : apps rangées', until(lambda: any(x['type'] == 'folder' for x in mine()['pins']) and mine()['pins'], 25), mine()); time.sleep(1.5); shot('72-pc-neuf')
names = [x['name'] for x in mine()['pins']]; print('rangement :', [(x['name'], [y['name'] for y in x.get('apps', [])]) for x in mine()['pins']])
check('PC neuf : navigateur et fichiers en premier', len(names) > 2 and 'Explorateur de fichiers' in names[:2] or 'File Explorer' in names[:2], names)
check('PC neuf : la barre de Windows laisse sa place', not tray() and mine()['replace'])
check('PC neuf : ni Claude, ni foot, ni LED d\'office', not {'ai', 'foot', 'lueur'} & set(mine()['tiles']), mine()['tiles'])
# barres de base : un clic pose toute la barre, puis on repart de celle d'avant
start_ = F2.read_text(encoding='utf8'); go('Base(1)'); check('accueil : barre Été', until(lambda: {'foot', 'series', 'twitch', 'monitor'} <= set(mine()['tiles']) and not {'ai', 'transit', 'lueur'} & set(mine()['tiles']) and zone('Open(Foot)', 'barre'), 6), mine()['tiles']); shot('172-accueil-ete')
go('Base(3)'); check('accueil : barre Hiver', until(lambda: 'transit' in mine()['tiles'] and 'foot' not in mine()['tiles'] and zone('Open(Transit)', 'barre'), 6), mine()['tiles']); check('accueil : aucun profil créé', mine()['profiles'] == [], mine()['profiles'])
time.sleep(1.5); p.kill(); p.wait(); F2.write_text(start_, encoding='utf8'); ZONES.unlink(missing_ok=True); p = subprocess.Popen(p.args, env=NEUF_ENV); until(lambda: zone('Open(Start)', 'barre'), 20); go('Open(Start)', 'barre'); go('Open(Settings)'); go('Tab(2)'); go('Open(Welcome)')
go('Want("ai")'); check('accueil : Claude ajouté à sa place', until(lambda: (lambda t: t.index('ai') == t.index('monitor') + 1)(mine()['tiles']) and zone('Open(Ai)', 'barre'), 5), mine()['tiles']); shot('107-accueil-choix'); go('Want("ai")'); check('accueil : Claude retiré', until(lambda: 'ai' not in mine()['tiles'], 5))
go('Want("travail")'); check('accueil : cours ou travail retiré', until(lambda: not {'todos', 'notes', 'timer', 'clip'} & set(mine()['tiles']), 5), mine()['tiles']); go('Want("travail")'); check('accueil : cours ou travail remis', until(lambda: {'todos', 'notes', 'timer', 'clip'} <= set(mine()['tiles']), 5), mine()['tiles'])
go('Want("twitch")'); check('accueil : Twitch ajouté', until(lambda: zone('Open(Twitch)', 'barre'), 5), mine()['tiles'])
go('Want("series")'); check('accueil : séries ajoutées', until(lambda: zone('Open(Series)', 'barre'), 5), mine()['tiles'])
go('Want("transit")'); check('accueil : transports ajoutés', until(lambda: zone('Open(Transit)', 'barre'), 5), mine()['tiles'])
go('Want("obs")'); check('accueil : clips ajoutés', until(lambda: zone('Open(Obs)', 'barre'), 5), mine()['tiles'])
check('copie du jour', (lambda l: len(l) == 1 and (l[0] / 'reglages.json').exists())(list((NEUF / 'AyBar 2' / 'copies').iterdir())))
go('Close'); go('Open(Folder(', 'barre'); shot('73-dossier-neuf'); check('PC neuf : un dossier s\'ouvre', zone('Run(', 'panneau') or zone('App(', 'panneau')); close()
go('Open(Start)', 'barre'); go('Open(Settings)'); go('Tab(1)'); n = len(mine()['pins'])
go('ArrangeAsk'); go('Arrange'); check('refaire ma barre', until(lambda: zone('Restore', 'barre'), 15)); time.sleep(3); shot('74-refaite'); go('Restore', 'barre'); time.sleep(1); check('refaire : annulé', len(mine()['pins']) == n, (n, len(mine()['pins'])))
# Everything : installé tout seul, puis relancé s'il se ferme. Ici et pas plus tard : l'installeur passe devant, et fermerait un panneau de la suite
ev = lambda: u.FindWindowW('EVERYTHING_TASKBAR_NOTIFICATION', None); move(700, 300)
def wait_ev(s): return until(lambda: move(700 + int(time.time()) % 9, 300) or ev(), s)
check('Everything installé tout seul', wait_ev(150), (NEUF / 'AyBar 2' / 'aybar.log').read_text(encoding='utf8')[-400:]); time.sleep(3); shot('80-everything')
sv = subprocess.run(['sc', 'query', 'Everything'], capture_output=True, text=True).stdout; check('Everything : service', 'RUNNING' in sv, sv)
subprocess.run(['taskkill', '/f', '/im', 'Everything.exe'], capture_output=True); time.sleep(1); print('fermé :', not ev()); check('Everything relancé', wait_ev(80)); time.sleep(8)
# Twitch : relié avec un code, chaînes en direct, alerte au début d'une chaîne
direct.append({'type': 'live', 'user_id': '1', 'user_login': 'lapote', 'user_name': 'LaPote', 'game_name': 'League of Legends', 'title': 'Essai', 'viewer_count': 84, 'started_at': '2026-12-29T18:00:00Z'})
go('Open(Twitch)', 'barre'); shot('110-twitch-relier'); go('TwitchLogin'); check('Twitch : relié', until(lambda: (NEUF / 'AyBar 2' / 'twitch.bin').exists(), 20), demandes)
time.sleep(2); [subprocess.run(['taskkill', '/f', '/im', x], capture_output=True) for x in ('msedge.exe', 'chrome.exe')]; time.sleep(2); close() if panel() else None
go('Open(Twitch)', 'barre'); check('Twitch : chaîne en direct', until(lambda: zone('OpenUrl("https://www.twitch.tv/lapote")', 'panneau'), 8), demandes[-4:]); shot('111-twitch'); check('Twitch : discrète sans être choisie', not zone('TwitchBell('))
go('Focus(Channel)'); text('lap'); go('TwitchTop("1")'); check('Twitch : chaîne prioritaire, avec sa cloche', until(lambda: mine()['twitch_top'] == ['1'] and mine()['twitch'] == ['1'] and zone('TwitchBell("1")', 'panneau'), 5), (mine()['twitch_top'], mine()['twitch']))
go('Focus(Channel)'); text('kam'); key(13); check('Twitch : prioritaire même hors ligne', until(lambda: mine()['twitch_top'] == ['1', '2'] and zone('OpenUrl("https://www.twitch.tv/kamet0")', 'panneau'), 6), mine()['twitch_top']); time.sleep(1); shot('111-twitch-priorites')
drag(zone('TwitchRow(1)'), zone('TwitchRow(0)')); check('Twitch : ordre changé en glissant', until(lambda: mine()['twitch_top'] == ['2', '1'], 4), mine()['twitch_top']); drag(zone('TwitchRow(1)'), zone('TwitchRow(0)')); check('Twitch : ordre remis', until(lambda: mine()['twitch_top'] == ['1', '2'], 4), mine()['twitch_top'])
for k in range(4): was = mine()['twitch_top']; drag(zone('TwitchRow(1)'), zone('TwitchRow(0)')); check(f'Twitch : ordre changé, encore ({k + 1})', until(lambda: mine()['twitch_top'] == was[::-1], 4), (was, mine()['twitch_top']))
go('TwitchTop("2")'); time.sleep(0.6); close()
direct_, direct[:] = list(direct), []; go('Open(Twitch)', 'barre'); until(lambda: len([d for d in demandes if 'streams' in d[0]]) > 2, 6); time.sleep(1); check('Twitch : hors ligne, mais toujours là', until(lambda: zone('OpenUrl("https://www.twitch.tv/lapote")', 'panneau'), 6), zones()[-9:]); shot('111-twitch-hors-ligne'); close(); direct[:] = direct_
go('Open(Twitch)', 'barre'); check('Twitch : prévenu au début', until(lambda: zone('NoticeOff', 'barre'), 8)); close(); shot('112-twitch-alerte')
move(*zone('Open(Start)', 'barre')); time.sleep(17); check('annonce : la barre ne bouge pas sous la souris', zone('NoticeOff', 'barre')); move(700, 300); check('annonce : elle part avec la souris', until(lambda: not zone('NoticeOff', 'barre'), 4))
# transports : une gare, une ligne dans un sens, le temps à pied
go('Open(Transit)', 'barre'); shot('151-transports-vide'); go('Focus(Stop)'); text('gare de lyon'); key(13); check('transports : gare trouvée', until(lambda: zone('TransitStop(0)', 'panneau'), 8), gare[-2:]); go('TransitStop(0)'); check('transports : deux sens', until(lambda: zone('TransitPick(1)', 'panneau'), 8), gare[-2:]); shot('152-transports-lignes'); go('TransitPick(1)')
check('transports : ligne suivie', until(lambda: [(l['short'], l['dir'], l['to']) for l in mine()['transit']] == [('D', '1', 'Melun, Corbeil')], 5), mine()['transit']); go('TransitBack'); check('transports : panneau de mes lignes', until(lambda: zone('TransitWalk(0)', 'panneau'), 5)); time.sleep(1.5); shot('153-transports')
go('TransitWalk(0)'); check('transports : temps à pied', until(lambda: mine()['transit'][0]['walk'] == 3, 4), mine()['transit']); check('transports : on dit qui on est', all('AyBar/' in g[1] and 'github.com' in g[1] for g in gare), gare[:2]); close(); time.sleep(1); shot('154-transports-barre')
go('Open(Transit)', 'barre'); go('TripOpen(0)'); go('TripTime(0, 5)'); go('TripDay(0, 5)'); check('trajet : heure et jours', until(lambda: (mine()['transit'][0]['leave'], mine()['transit'][0]['days']) == (485, 63), 4), mine()['transit']); time.sleep(0.4); shot('163-trajet'); close()
# le même départ dans une minute, avec le train de dans quatre minutes supprimé
time.sleep(1.5); p.kill(); p.wait(); c = mine(); now_ = time.localtime(); c['transit'][0].update(walk=0, days=127, leave=now_.tm_hour * 60 + now_.tm_min + 1); F2.write_text(json.dumps(c), encoding='utf8'); ZONES.unlink(missing_ok=True); p = subprocess.Popen(p.args, env=NEUF_ENV)
def nudge(): move(700 + int(time.time() * 5) % 9, 300); return zone('NoticeGo', 'barre')
check('trajet : train supprimé annoncé', until(nudge, 40)); shot('164-trajet-supprime'); z = zone('NoticeGo', 'barre'); z and click(z); check('trajet : l\'annonce ouvre Transports', until(lambda: zone('TripOpen(0)', 'panneau'), 6)); close()
# jours comptés jusqu'à un événement
d_ = time.localtime(time.time() + 5 * 86400); go('Open(Agenda)', 'barre'); go('Focus(Plan)'); text(f'Partiel {d_.tm_mday}/{d_.tm_mon:02}'); go('PlanCount'); key(13); check('jours : comptés', until(lambda: [(v[0], v[1]['d']) for v in mine()['counts'].values()] == [('Partiel', d_.tm_mday)], 6), mine()['counts']); time.sleep(0.6); close(); shot('165-jours')
# profils de barre : un modèle, son grand minuteur, retour à la barre d'avant, au clavier, puis supprimé
before = mine()['tiles']; go('Open(Agenda)', 'barre', right=True); go('Open(Profiles)'); shot('166-profils'); go('ProfileNew(Some(0))'); check('profil : Étude mis', until(lambda: len(mine()['profiles']) == 2 and mine()['profile'] != 'habituel' and 'timer' in mine()['tiles'] and 'twitch' not in mine()['tiles'], 6), mine()['tiles'])
text('Revision'); check('profil : nommé', until(lambda: mine()['profiles'][1]['name'] == 'Revision', 4), mine()['profiles'][1]['name']); shot('167-profil'); close(); check('profil : grand minuteur', until(lambda: zone('Focus25', 'barre'), 5), zones()[-12:]); go('Focus25', 'barre'); check('profil : Focus lancé de la barre', until(lambda: zone('TimerStop', 'barre'), 5)); time.sleep(1); shot('168-profil-focus'); go('TimerStop', 'barre')
go('Open(Agenda)', 'barre', right=True); shot('169-profil-menu'); go('Profile("habituel")'); check('profil : barre d\'avant rendue', until(lambda: mine()['tiles'] == before and mine()['profile'] == 'habituel', 5), mine()['tiles']); time.sleep(1.5)
key(17, 18, 16, 80); check('profil : changé au clavier', until(lambda: mine()['profile'] != 'habituel', 5), mine()['profile']); time.sleep(3.5)
go('Open(Agenda)', 'barre', right=True); go('Tab(1)'); go('Open(Profile('); go('ProfileDel('); check('profil : supprimé, barre d\'avant intacte', until(lambda: mine()['profiles'] == [] and mine()['tiles'] == before, 6), (mine()['profile'], mine()['tiles'])); close()
go('Open(Agenda)', 'barre', right=True); go('Open(Profiles)'); go('ProfileBase(3)'); check('profil : barre de base, avec le logo', until(lambda: [(x['name'], x['icon'], x['color']) for x in mine()['profiles'][1:]] == [('Hiver', 'logo', '')] and 'transit' in mine()['tiles'] and 'foot' not in mine()['tiles'], 6), mine()['profiles']); shot('173-profil-base'); go('ProfileDel('); check('profil : base supprimée', until(lambda: mine()['profiles'] == [] and mine()['tiles'] == before, 6), mine()['tiles']); close()
go('Open(Transit)', 'barre'); go('TransitDel(0)'); check('transports : retirée', until(lambda: not mine()['transit'], 4), mine()['transit']); close()
# recherche d'un réglage, puis boutons au clavier
go('Open(Start)', 'barre'); text('pastilles'); time.sleep(0.8); shot('113-recherche-reglage'); key(13); check('recherche : réglage ouvert', until(lambda: zone('Dc(', 'panneau'), 5), zones()[:5]); time.sleep(0.6)
key(9); time.sleep(0.3); shot('114-clavier'); key(13); check('clavier : Tab puis Entrée', until(lambda: zone('Open(DiscordSet)', 'panneau'), 5), [z for z in zones() if z[0] == 'panneau'][:5]); close()
# séries : cherchée, suivie, annoncée à l'heure, vue
sortie[0] = time.time() + 30; go('Open(Series)', 'barre'); check('série : animes du moment', until(lambda: zone('SeriesTry(', 'panneau'), 8)); go('Focus(Serie)'); text('atelier'); key(13); check('série : titre français trouvé', until(lambda: zone('SeriesAdd(0)', 'panneau'), 8)); shot('122-serie-francais'); go('SeriesAdd(0)'); check('série : suivie', until(lambda: [(s['name'], s['seen']) for s in mine()['series']] == [('Severance', 1)], 8), mine()['series']); shot('122-serie'); close(); move(700, 300)
time.sleep(max(0, sortie[0] - time.time() - 3)); s, had_ = zone('Open(Start)', 'barre'), bool(zone('NoticeOff', 'barre')); i = 0
while time.time() < sortie[0] + 4: i += 1; move(s[0] + i % 2 * 3, s[1])
# pas encore annoncée, même si une autre annonce est passée entre-temps ; elle attend alors que l'autre s'en aille (15 s, et plus sous la souris)
check('annonce : attend la fin du geste', (mine()['series'][0]['told'] == 1 or bool(zone('NoticeOff', 'barre')) == had_) and zone('Open(Start)', 'barre') == s, (mine()['series'], s, zone('Open(Start)', 'barre'))); move(700, 300)
check('série : annoncée à la sortie', until(lambda: mine()['series'][0]['told'] == 2 and zone('NoticeOff', 'barre'), 45), mine()['series']); time.sleep(0.6); shot('123-serie-sortie'); go('Open(Series)', 'barre'); go('SeriesStep(7, 1)'); check('série : vue', until(lambda: mine()['series'][0]['seen'] == 2, 4), mine()['series']); go('SeriesOpen(7)'); go('SeriesStep(7, -1)'); go('SeriesStep(7, -1)'); check('série : on peut reculer', until(lambda: mine()['series'][0]['seen'] == 8, 4), mine()['series']); shot('123-serie-ouverte'); go('SeriesSeen(7)'); check('série : tout vu', until(lambda: mine()['series'][0]['seen'] == 2, 4), mine()['series']); close(); move(700, 300); until(lambda: not zone('NoticeOff', 'barre'), 25); time.sleep(0.8)
# panneau épinglé : il reste, on s'en sert, on le déplace, puis il redevient normal
go('Open(Twitch)', 'barre'); move(*until(lambda: zone('TwitchBell("1")', 'panneau'), 6)); go('Stick'); check('épinglé : retenu', until(lambda: [s[0] for s in mine()['stuck']] == ['twitch'], 4), mine()['stuck']); click((700, 200)); time.sleep(0.8); check('épinglé : reste ouvert', zone('TwitchBell("1")', 'epingle') and not panel(), zones()[-6:]); shot('126-epingle')
go('Open(Series)', 'barre'); check('épinglé : un autre panneau s\'ouvre à côté', until(lambda: zone('Focus(Serie)', 'panneau') and zone('TwitchBell("1")', 'epingle'), 5)); shot('127-epingle-deux'); close(); check('épinglé : Échap ne ferme que l\'autre', until(lambda: not panel(), 4) and zone('TwitchBell("1")', 'epingle'))
a = zone('Carry', 'epingle'); drag(a, (a[0] - 380, a[1] - 300)); b = zone('Carry'); check('épinglé : déplacé', b and abs(b[0] - a[0] + 380) < 12 and abs(b[1] - a[1] + 300) < 12 and mine()['stuck'], (a, b)); shot('128-epingle-deplace'); click((700, 200)); time.sleep(0.6)
n = len(mine()['twitch']); go('TwitchBell("1")', 'epingle'); check('épinglé : un clic dedans marche', until(lambda: len(mine()['twitch']) != n, 4)); go('TwitchBell("1")'); time.sleep(0.6)
go('Stick'); check('désépinglé', until(lambda: not mine()['stuck'], 4)); click((700, 200)); check('désépinglé : se ferme comme avant', until(lambda: not panel() and not zone('TwitchBell('), 5), zones()[-6:])
# icônes cachées : en fermer deux à la suite, sans rouvrir le panneau
ICO = OUT / 'icone.ps1'; ICO.write_text("Add-Type -AssemblyName System.Windows.Forms, System.Drawing; $n = New-Object Windows.Forms.NotifyIcon; $n.Icon = [Drawing.SystemIcons]::Shield; $n.Text = 'Essai'; $m = New-Object Windows.Forms.ContextMenu; [void]$m.MenuItems.Add('Fermer', { $n.Visible = $false; [Windows.Forms.Application]::Exit() }); $n.ContextMenu = $m; $n.Visible = $true; [Windows.Forms.Application]::Run()", encoding='utf-8-sig')
trays = lambda: {a: (int(x), int(y)) for n, a, x, y in zones() if n == 'panneau' and a.startswith('Tray(')}
go('Open(System)', 'barre'); time.sleep(1); had = set(trays()); fond = [subprocess.Popen(['powershell', '-NoProfile', '-Sta', '-WindowStyle', 'Hidden', '-ExecutionPolicy', 'Bypass', '-File', str(ICO)]) for _ in range(2)]
check('icônes : deux de plus', until(lambda: len(set(trays()) - had) == 2, 30), trays()); time.sleep(1)
if not panel(): go('Open(System)', 'barre'); time.sleep(0.6)
for i in range(2):
    alive = sum(f.poll() is None for f in fond); k = next(iter(set(trays()) - had), None); k and click(trays()[k], right=True); mh = until(lambda: (lambda h: h and u.IsWindowVisible(h) and h)(u.FindWindowW('#32768', None)), 5); check(f'icônes : menu {i + 1} ouvert, panneau toujours là', mh and panel(), (k, mh)); shot(f'13{i}-icone-menu')
    r = wintypes.RECT(); mh and u.GetWindowRect(mh, ctypes.byref(r)); click(((r.left + r.right) // 2, (r.top + r.bottom) // 2)); check(f'icônes : app {i + 1} fermée, panneau resté', until(lambda: sum(f.poll() is None for f in fond) == alive - 1, 8) and until(lambda: len(set(trays()) - had) == alive - 1, 6) and panel(), (alive, trays()))
click((700, 200)); check('icônes : un clic ailleurs ferme le panneau', until(lambda: not panel(), 5)); [f.kill() for f in fond]
# mode soirée : notifications coupées, puis tout est rendu
go('Open(System)', 'barre'); go('Evening("go")'); check('soirée : notifications de Windows coupées', until(lambda: mine()['evening']['on'] and mine()['evening']['profile'], 8), mine()['evening']); check('soirée : dans la barre', until(lambda: zone('Open(Evening)', 'barre'), 4)); shot('124-soiree'); go('Evening("go")')
check('soirée : tout est rendu', until(lambda: not mine()['evening']['on'] and mine()['evening']['profile'] is None and not zone('Open(Evening)', 'barre'), 6), mine()['evening']); close()
# bilan de la semaine : l'image arrive dans le presse-papiers
go('Open(Time)', 'barre'); go('Open(Week)'); time.sleep(0.6); go('WeekGo(1)') if zone('WeekGo(1)') and not zone('WeekCopy') else None; go('WeekCopy'); im = until(ImageGrab.grabclipboard, 5); check('bilan : image copiée', im and im.size[0] == 864, im); im and im.save(OUT / '125-bilan-image.png'); shot('125-bilan'); close()  # le nom des apps du Store se lit sur l'image
# clips d'OBS : ils tournent, un clic en sauve un, puis ils s'arrêtent
import shutil
fobs = OUT / 'faux' / 'obs64.exe'; shutil.copy(W + r'\System32\PING.EXE', fobs); olog('==== Replay Buffer Start ===='); q = subprocess.Popen([str(fobs), '-n', '300', '127.0.0.1'], stdout=subprocess.DEVNULL)
check('clips : vus en marche', until(lambda: zone('ObsSave', 'barre'), 15)); go('ObsSave', 'barre'); check('clips : sauvé en un clic', until(lambda: zone('NoticeOff', 'barre'), 8) and 'essai 1.mp4' in OLOG.read_text(encoding='utf8')); shot('137-clip'); move(700, 300)
until(lambda: not zone('NoticeOff', 'barre'), 25); olog('==== Replay Buffer Stop ===='); check('clips : arrêt signalé', until(lambda: zone('NoticeOff', 'barre') and zone('Open(Obs)', 'barre'), 15)); shot('138-clip-arret'); until(lambda: not zone('NoticeOff', 'barre'), 25)
olog('==== Shutting down ===='); check('clips : OBS bloqué, signalé', until(lambda: zone('NoticeOff', 'barre'), 30)); shot('139-clip-bloque'); go('Open(Obs)', 'barre'); go('ObsStart'); check('clips : OBS bloqué, arrêté', until(lambda: q.poll() is not None, 6)); close(); move(700, 300); until(lambda: not zone('NoticeOff', 'barre'), 30); time.sleep(1); q.kill() if q.poll() is None else None
# direct : la barre reste à l'image ; les panneaux perso n'y sont plus, si on l'a demandé
import shutil
obs = OUT / 'faux' / 'obs64.exe'; shutil.copy(W + r'\System32\PING.EXE', obs); at = zone('Open(Start)', 'barre')
def orange(): return sum(r > 220 and 80 < g < 140 and 40 < b < 110 for r, g, b in ImageGrab.grab((at[0] - 16, at[1] - 16, at[0] + 16, at[1] + 16)).convert('RGB').getdata())
def seen(act, name):  # le panneau change-t-il l'image, là où il est ouvert ?
    move(700, 300); time.sleep(0.6); a = ImageGrab.grab().convert('RGB'); go(act, 'barre'); ok = until(panel, 5); time.sleep(0.8); b = ImageGrab.grab().convert('RGB'); shot(name)
    l = [(int(x), int(y)) for n, _, x, y in zones() if n == 'panneau']; close()
    return bool(ok and l) and sum(a.getpixel(p) != b.getpixel(p) for p in l) > len(l) / 2
OLOG = OBS / 'logs' / '2026-12-29 23-00-00.txt'; olog('==== Replay Buffer Start ===='); q = subprocess.Popen([str(obs), '-n', '300', '127.0.0.1'], stdout=subprocess.DEVNULL); time.sleep(12)  # un OBS en bonne santé : aucune alerte ne décale la barre
check('direct : rien de caché sans le demander', not mine()['stream'] and orange() > 200 and seen('Open(Agenda)', '115-direct-sans'))
go('Open(Start)', 'barre'); go('Open(Settings)'); go('Tab(0)'); go('Set("stream"'); check('direct : réglage gardé', until(lambda: mine()['stream'], 4)); close()
check('direct : agenda absent de l\'image', not seen('Open(Agenda)', '116-direct-agenda')); check('direct : barre et Twitch à l\'image', orange() > 200 and seen('Open(Twitch)', '117-direct-twitch'))
go('Open(Agenda)', 'barre'); check('direct : l\'agenda marche toujours', until(panel, 5)); close()
olog('==== Shutting down ===='); q.kill(); time.sleep(12); check('direct fini : agenda à l\'image', seen('Open(Agenda)', '118-direct-fini'))
go('Open(Start)', 'barre'); text('charmap'); check('fichiers trouvés', until(lambda: sum(a.startswith('Result(') for n, a, x, y in zones()) > 4, 90)); time.sleep(0.5); shot('81-fichiers'); close()
go('Open(Agenda)', 'barre', right=True); go('Quit'); check('PC neuf : quitter rend la barre de Windows', until(lambda: p.poll() is not None and tray(), 8)); p.kill() if p.poll() is None else None
# installer, se mettre à jour (fausse version), redémarrer, désinstaller
import hashlib, winreg
HOME = Path(os.environ['LOCALAPPDATA']) / 'Programs' / 'AyBar 2'; INST = HOME / 'AyBar 2.exe'; LNK = DATA / r'Microsoft\Windows\Start Menu\Programs\AyBar 2.lnk'; LNK.parent.mkdir(parents=True, exist_ok=True)
newer = EXE.read_bytes() + b'\0' * 64; sha = hashlib.sha256(newer).hexdigest()
class Maj(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self):
        b = newer if self.path == '/exe' else b'[]' if done else json.dumps([{'tag_name': 'v9.0.0', 'draft': False, 'assets': [{'name': 'AyBar-2.exe', 'browser_download_url': f'http://127.0.0.1:{maj.server_port}/exe', 'digest': 'sha256:' + sha}]}]).encode()
        self.send_response(200); self.send_header('Content-Length', str(len(b))); self.end_headers(); self.wfile.write(b)
done = []  # une fois la mise à jour prise, plus rien à proposer : sinon AyBar la reprend sans fin
maj = ThreadingHTTPServer(('127.0.0.1', 0), Maj); threading.Thread(target=maj.serve_forever, daemon=True).start()
def key_there():
    try: winreg.CloseKey(winreg.OpenKey(winreg.HKEY_CURRENT_USER, r'Software\Microsoft\Windows\CurrentVersion\Uninstall\AyBar 2')); return True
    except OSError: return False
def running():
    for q in psutil.process_iter(['exe', 'cmdline']):
        if (q.info['exe'] or '').lower() == str(INST).lower() and '--garde' not in (q.info['cmdline'] or []): return q.pid
# passage depuis AyBar 1 : il installe les fichiers, se ferme, et AyBar 2 prend sa place avec son accueil
E1 = {**ENV, 'APPDATA': str(DATA), 'AYBAR_DIR': str(DATA / 'AyBar 2')}
q = subprocess.run([str(EXE), '--installer'], env=E1, capture_output=True, text=True, timeout=60); check('passage : fichiers installés, rien de lancé', q.returncode == 0 and INST.exists() and LNK.exists() and not running(), q.stderr)
ZONES.unlink(missing_ok=True); old = subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(4)'])
new = subprocess.Popen([str(INST), '--apres', str(old.pid), '--passage', '--remplacer', '--demarrage'], env=E1); time.sleep(2)
check('passage : attend la fin d\'AyBar 1', not ZONES.exists() and old.poll() is None)
check('passage : accueil ouvert', until(lambda: ZONES.exists() and zone('Tour(true)', 'panneau'), 20)); time.sleep(0.8); shot('70-passage'); go('Tour(true)'); check('passage : prise en main', until(lambda: zone('Tour(false)', 'panneau'))); shot('71-prise-en-main'); go('Close')
c = json.loads((DATA / 'AyBar 2' / 'reglages.json').read_text(encoding='utf8')); k = winreg.OpenKey(winreg.HKEY_CURRENT_USER, r'Software\Microsoft\Windows\CurrentVersion\Run')
check('passage : remplace la barre et démarre avec Windows', c['replace'] and c['login'] and not tray() and str(INST).lower() in winreg.QueryValueEx(k, 'AyBar 2')[0].lower(), c)
q = subprocess.run([str(EXE), '--installer'], env=E1, capture_output=True, text=True, timeout=60); check('passage refait : l\'AyBar 2 ouvert se ferme d\'abord', q.returncode == 0 and new.poll() is not None and not running() and until(tray, 6), q.stderr)
ZONES.unlink(missing_ok=True); p = subprocess.Popen([str(EXE)], env={**ENV, 'APPDATA': str(DATA), 'AYBAR_DIR': str(DATA / 'AyBar 2'), 'AYBAR_MAJ': f'http://127.0.0.1:{maj.server_port}/'})
until(lambda: ZONES.exists() and zone('Open(Start)', 'barre'), 15); time.sleep(1.5); options(); shot('65-installer'); go('Install')
one = until(running, 10); check('installé et relancé', one and p.poll() is not None and LNK.exists() and key_there(), (one, LNK.exists(), key_there()))
check('installé : la prise en main s\'ouvre', until(lambda: zone('Tour(false)', 'panneau'), 12)); shot('65b-installe')
check('mise à jour téléchargée et vérifiée', until(lambda: hashlib.sha256(INST.read_bytes()).hexdigest() == sha, 25)); time.sleep(1.5); options(); time.sleep(0.4); shot('66-mise-a-jour'); done.append(1); go('Relaunch')
two = until(lambda: (q := running()) and q != one and q, 12); check('redémarré sur la nouvelle version', two, (one, two)); time.sleep(3)
check('ancien fichier effacé', until(lambda: not (HOME / 'ancien.exe').exists(), 110))
subprocess.run([str(EXE)], env={**ENV, 'APPDATA': str(DATA), 'AYBAR_DIR': str(DATA / 'AyBar 2')}, timeout=20); check('fichier rouvert : AyBar se montre', until(lambda: zone('Tab(1)', 'panneau'), 8)); shot('67-rouvert')
# version à l'essai qui plante : elle repart, puis l'ancienne revient et la ratée n'est plus reprise
(HOME / 'essai.txt').write_text('9.0.0 2'); (HOME / 'ancien.exe').write_bytes(EXE.read_bytes()); was = running(); psutil.Process(was).kill()
check('version ratée : l\'ancienne revient seule', until(lambda: hashlib.sha256(INST.read_bytes()).hexdigest() != sha and (q := running()) and q != was, 25), (was, running(), sorted(x.name for x in HOME.iterdir()))); check('version ratée : refusée', (HOME / 'refusee.txt').exists() and (HOME / 'refusee.txt').read_text() == '9.0.0'); time.sleep(3)
subprocess.run([str(INST), '--desinstaller', '--sans-question'], env={**os.environ, 'APPDATA': str(DATA)}); check('désinstallé', until(lambda: not running() and not HOME.exists() and not LNK.exists() and not key_there(), 15), (running(), HOME.exists(), LNK.exists(), key_there()))
check('réglages gardés', (DATA / 'AyBar 2' / 'reglages.json').exists())
ico.kill()
used = json.loads((DIR / 'temps.json').read_text(encoding='utf8'))['days']; day = next(iter(used.values()), {})
check('temps d\'écran compté', sum(day.get('apps', {}).values()) >= 30 and sum(day['hours']) == sum(day['apps'].values()), used)
log = (DIR / 'aybar.log').read_text(encoding='utf8'); print(log)
check('journal sans erreur', 'ERREUR' not in log)
print(f'{len(bad)} échec(s)'); sys.exit(bool(bad))

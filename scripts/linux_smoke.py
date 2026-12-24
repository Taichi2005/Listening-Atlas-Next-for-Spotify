"""CI-only anonymous Linux WebView launch of the final media-free Debian payload."""
from pathlib import Path
import json, os, sqlite3, subprocess, tempfile, zipfile
from linux_deb import read_deb, FILES, PLUGIN, require

root = Path(__file__).resolve().parents[1]
version = json.loads((root/'package.json').read_text(encoding='utf-8'))['version']
zip_path = root/'artifacts'/f'Listening-Atlas-Next-{version}-Linux-x64.zip'
with tempfile.TemporaryDirectory(prefix='atlas-linux-smoke-') as tmp:
    sandbox = Path(tmp)
    with zipfile.ZipFile(zip_path) as z:
        names = [n for n in z.namelist() if n.endswith('.deb')]
        require(len(names) == 1 and names[0] == Path(names[0]).name, 'invalid smoke package name')
        deb = sandbox/'smoke.deb'
        deb.write_bytes(z.read(names[0]))
    payload, _ = read_deb(deb, {name:mode for name,mode in FILES.items() if name != PLUGIN})
    executable = sandbox/'listening-atlas-next'
    mode, data = payload['usr/bin/listening-atlas-next']
    executable.write_bytes(data)
    executable.chmod(mode)
    env = dict(os.environ)
    for key in ('HOME','XDG_CONFIG_HOME','XDG_DATA_HOME','XDG_CACHE_HOME','XDG_RUNTIME_DIR'):
        p=sandbox/key.lower()
        p.mkdir(mode=0o700)
        env[key]=str(p)
    env.update(GSETTINGS_BACKEND='memory', LIBGL_ALWAYS_SOFTWARE='1')
    with (sandbox/'run.log').open('wb') as log:
        result = subprocess.run(['xvfb-run','-a','dbus-run-session','--','timeout','--kill-after=3s','25s',str(executable),'--portable'],env=env,cwd=sandbox,stdout=log,stderr=log,timeout=45)
    require(result.returncode==124, 'WebView did not stay running through the controlled timeout')
    db=sandbox/'ListeningAtlasNext.Data/index.sqlite3'
    require(db.is_file(),'anonymous frontend did not initialize profile registry')
    with sqlite3.connect(db) as c:
        require(c.execute('PRAGMA quick_check').fetchone() == ('ok',),'anonymous profile registry failed integrity check')
        require(c.execute('SELECT COUNT(*) FROM profiles').fetchone() == (0,),'unexpected profile in anonymous registry')
    require(not (sandbox/'ListeningAtlasNext.Data/online-provider-pause.json').exists(),'unexpected online provider activity')
    print('Media-free Debian executable launched in a CI virtual display; anonymous local profile registry initialized. No profile, no online image consent. Physical desktop GUI not tested.')

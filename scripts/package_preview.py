"""Package only named deliverables for the native OS; never collect a workspace tree."""
from pathlib import Path
import hashlib, json, os, platform, subprocess, sys, zipfile
from notices import ROOT

version=json.loads((ROOT/'package.json').read_text(encoding='utf-8'))['version']
system=platform.system()
arch={'AMD64':'x64','x86_64':'x64','arm64':'arm64','aarch64':'arm64'}.get(platform.machine(),platform.machine())
host=next(l.split(': ',1)[1] for l in subprocess.check_output(['rustc','-vV'],text=True).splitlines() if l.startswith('host: '))
release=ROOT/'src-tauri'/'target'/'release'
out=ROOT/'artifacts'
out.mkdir(exist_ok=True)
notice=out/'THIRD_PARTY_NOTICES.txt'
subprocess.run([sys.executable,str(ROOT/'scripts'/'notices.py'),str(notice),host],check=True)
label={'Darwin':'macOS','Windows':'Windows','Linux':'Linux'}[system]
name=f'Listening-Atlas-Next-{version}-{label}-{arch}'
archive=out/(name+'.zip')
if system=='Windows':
    payload=[(release/'listening-atlas-next.exe','Listening Atlas Next.exe')]
elif system=='Darwin':
    matches=list((release/'bundle'/'macos').glob('*.app'))
    if len(matches)!=1: raise SystemExit('Expected one built .app')
    app=matches[0]
    payload=[]
    for path in sorted(app.rglob('*')):
        if path.is_symlink(): raise SystemExit('Manual review needed for app symlink')
        if path.is_file(): payload.append((path, path.relative_to(app.parent).as_posix()))
else:
    matches=list((release/'bundle'/'deb').glob('*.deb'))
    if len(matches)!=1: raise SystemExit('Expected one built .deb')
    payload=[(matches[0],matches[0].name)]
documentation = [(ROOT/'docs'/n, 'docs/'+n) for n in ('atlas-cover.svg','demo-overview.png','demo-discovery.png','demo-technical.png','demo-artwork.png')]
with zipfile.ZipFile(archive,'w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
    for path,rel in payload+[(ROOT/'README.md','README.md'),(notice,notice.name)]+documentation:
        z.write(path,rel)
digest=hashlib.sha256(archive.read_bytes()).hexdigest()
(out/(archive.name+'.sha256')).write_text(f'{digest}  {archive.name}\n',encoding='ascii')
print(f'{archive.name}: {archive.stat().st_size} bytes; SHA-256 {digest}')
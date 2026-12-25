"""Package only named deliverables for the native OS; never collect a workspace tree."""
from pathlib import Path
import hashlib, io, json, os, platform, subprocess, sys, tarfile, tempfile, zipfile
from notices import ROOT
from readme_links import verify_readme_links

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
    # No asset:// audio/video path is used by Atlas; discard only Tauri's
    # prebuilt media plugin after verifying every remaining Debian member.
    from linux_deb import rebuild_without_media
    cleaned=tempfile.TemporaryDirectory(prefix='atlas-clean-deb-')
    deb=Path(cleaned.name)/matches[0].name
    rebuild_without_media(matches[0],deb,version)
    payload=[(deb,deb.name)]
# Fail closed if a developer's build path leaked through rustc, native linking, or bundle metadata.
# This runs before archiving, including CI-produced bundles, and prints only the relative asset name.
private_paths={
    'workspace':str(ROOT.resolve()),
    'home':str(Path.home().resolve()),
    'cargo':str(Path(os.environ.get('CARGO_HOME',Path.home()/'.cargo')).resolve()),
    'rustup':str(Path(os.environ.get('RUSTUP_HOME',Path.home()/'.rustup')).resolve())
}
needles={}
for category,raw in private_paths.items():
    if len(raw)<5: continue
    for path_variant in {raw,raw.replace(chr(92),'/'),raw.replace('/',chr(92))}:
        for enc in ('utf-8','utf-16le'):
            needle=path_variant.encode(enc)
            needle=needle.lower() if system=='Windows' else needle
            needles.setdefault(needle,set()).add(category)
def audit_bytes(content,rel):
    content=content.lower() if system=='Windows' else content
    categories=sorted({c for needle,kinds in needles.items() if needle in content for c in kinds})
    if categories:
        raise SystemExit('Refusing to package an embedded local build path in '+rel+' (category: '+', '.join(categories)+')')
for path,rel in payload:
    audit_bytes(path.read_bytes(),rel)
    if system=='Linux' and path.suffix=='.deb':
        # Debian payload/control archives are compressed. Read tar members
        # in memory via the official dpkg tool, never extract to the workstation.
        for option in ('--fsys-tarfile','--ctrl-tarfile'):
            raw=subprocess.check_output(['dpkg-deb',option,str(path)])
            with tarfile.open(fileobj=io.BytesIO(raw),mode='r:') as tar:
                for member in tar:
                    audit_bytes(member.name.encode('utf-8'),rel+' member name')
                    if member.isfile():
                        stream=tar.extractfile(member)
                        if stream is None: raise SystemExit('Cannot inspect Debian payload')
                        # Print only a controlled relative basename and category; never raw path bytes.
                        basename=member.name.rsplit('/',1)[-1]
                        safe=basename if len(basename)<128 and all(c.isascii() and (c.isalnum() or c in '._-') for c in basename) else 'payload'
                        audit_bytes(stream.read(),rel+' member '+safe)

documentation = [(ROOT/'docs'/n, 'docs/'+n) for n in ('atlas-cover.svg','demo-overview.png','demo-dashboard.png','demo-detail.png','demo-year.png','demo-discovery.png','demo-technical.png','demo-artwork.png','languages.md','demo-language-ja.png','demo-language-en.png','demo-language-zh-cn.png','demo-language-zh-tw.png','demo-language-ko.png','demo-habits.png','demo-time-machine.png','demo-retention.png','demo-mix.png','demo-studio.png','demo-studio-receipt.png','demo-studio-card.png','demo-history-update.png','demo-day-hours.png','demo-day-minutes.png','demo-day-selection.png','demo-day-records.png','demo-playlists.png','demo-playlist-detail.png','demo-playlist-restore.png','readme/README.ja.md','readme/README.zh-CN.md','readme/README.zh-TW.md','readme/README.ko.md')]
verify_readme_links({rel:path.read_bytes() for path,rel in [(ROOT/'README.md','README.md')]+documentation})
with zipfile.ZipFile(archive,'w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
    for path,rel in payload+[(ROOT/'README.md','README.md'),(notice,notice.name)]+documentation:
        z.write(path,rel)
digest=hashlib.sha256(archive.read_bytes()).hexdigest()
(out/(archive.name+'.sha256')).write_text(f'{digest}  {archive.name}\n',encoding='ascii')
print(f'{archive.name}: {archive.stat().st_size} bytes; SHA-256 {digest}')

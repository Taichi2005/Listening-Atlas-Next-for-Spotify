"""Collect third-party notices from *installed, locked* dependencies, without network.
Usage: python scripts/notices.py <output> x86_64-pc-windows-msvc
Build tooling may also be named; inclusion does not imply authorship or endorsement.
"""
from pathlib import Path
import json, os, re, subprocess, sys, tomllib

ROOT = Path(__file__).resolve().parents[1]
HEAD = "Listening Atlas Next: third-party software notices\nVersions are drawn from the locked build. Some entries include build-only dependencies.\n"
blocks, seen = [], set()

def add(kind, name, version, license_id, directory, extra=None):
    key = kind, name, version
    if key in seen:
        return
    seen.add(key)
    # Only license/notice documents shipped by the dependency, never local configuration.
    documents = {p for p in directory.iterdir() if p.is_file() and re.match(r"(?i)^(licen[cs]e|copying|notice|copyright)(?:$|[._ -])", p.name)}
    if extra:
        doc = (directory / extra).resolve()
        if doc.is_file() and doc.is_relative_to(directory.resolve()):
            documents.add(doc)
    lines = [f"\n{'='*72}\n{kind}: {name} {version}\nDeclared license: {license_id or 'see upstream package'}\n"]
    for p in sorted(documents):
        if p.stat().st_size > 2_000_000:
            raise ValueError(f"unexpectedly large license text: {name}")
        raw=p.read_bytes()
        if b"\0" in raw:
            continue
        lines.extend([f"\n-- {p.name} --\n", raw.decode("utf-8-sig", errors="replace").strip(), "\n"])
    blocks.append((key, "".join(lines)))

def npm_module(base,name):
    for parent in [base,*base.parents]:
        f=parent / 'node_modules' / name / 'package.json'
        if f.is_file(): return f.resolve()
        if parent == ROOT: break
    return None

def npm_scan(path):
    d=json.loads(path.read_text(encoding="utf-8"))
    if ('npm',d['name'],d['version']) in seen: return
    add('npm',d['name'],d['version'],d.get('license'),path.parent)
    for name in d.get('dependencies',{}):
        child=npm_module(path.parent,name)
        if not child: raise SystemExit(f"missing installed dependency: {name}")
        npm_scan(child)

if __name__ == "__main__":
    output, target = sys.argv[1:3]
    for dep in json.loads((ROOT/'package.json').read_text(encoding='utf-8'))['dependencies']:
        npm_scan(npm_module(ROOT,dep))
    metadata=json.loads(subprocess.check_output(['cargo','metadata','--offline','--locked','--manifest-path',str(ROOT/'src-tauri'/'Cargo.toml'),'--format-version','1','--filter-platform',target],cwd=ROOT))
    for pkg in metadata["packages"]:
        if pkg.get("source","") and pkg["source"].startswith("registry+"):
            add("Cargo",pkg["name"],pkg["version"],pkg.get("license"),Path(pkg["manifest_path"]).parent,pkg.get("license_file"))
    out=Path(output)
    out.parent.mkdir(parents=True,exist_ok=True)
    out.write_text(HEAD+"".join(b for _,b in sorted(blocks)),encoding="utf-8",newline="\n")
    print(f"{len(blocks)} dependency notices; {out.stat().st_size} bytes")
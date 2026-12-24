"""Rebuild a Tauri Debian package without its unused asset:// media-only plugin.

The Atlas uses no asset://, audio or video. Validate an exact package layout,
then keep every other payload byte, mode and control field. Never extract an
untrusted tar path; materialize only our allowlisted names in a temporary root.
"""
from pathlib import Path
import hashlib, io, re, subprocess, tarfile, tempfile

PLUGIN = 'usr/lib/Listening Atlas Next/gstreamer-1.0/libgsttauriasset.so'
FILES = {
    'usr/bin/listening-atlas-next': 0o755,
    'usr/share/applications/Listening Atlas Next.desktop': 0o644,
    'usr/share/icons/hicolor/32x32/apps/listening-atlas-next.png': 0o644,
    'usr/share/icons/hicolor/128x128/apps/listening-atlas-next.png': 0o644,
    'usr/share/icons/hicolor/256x256@2/apps/listening-atlas-next.png': 0o644,
    PLUGIN: 0o644,
}
DIRS = {p.as_posix(): 0o755 for name in FILES for p in Path(name).parents if p != Path('.')}
CONTROL = {'control': 0o644, 'md5sums': 0o644}


def require(condition, message):
    if not condition:
        raise SystemExit('Debian package layout verification: ' + message)


def manifest(raw, files, dirs, *, label):
    entries = {}
    with tarfile.open(fileobj=io.BytesIO(raw), mode='r:') as tar:
        for member in tar:
            name = member.name.removeprefix('./').rstrip('/')
            if name in ('', '.'):
                require(member.isdir() and member.mode == 0o755 and member.uid == member.gid == 0, 'invalid root')
                continue
            require(name not in entries, 'duplicate member')
            require(member.uid == member.gid == 0, 'non-root package ownership')
            require(not member.pax_headers or set(member.pax_headers) <= {'mtime', 'atime', 'ctime'}, 'unexpected extended metadata')
            if name in dirs:
                require(member.isdir() and member.mode == dirs[name], 'unexpected directory type or mode')
                entries[name] = (member.mode, None)
            else:
                require(name in files and member.isfile() and member.mode == files.get(name), 'unexpected file path, type or mode')
                require(0 < member.size <= 128 * 1024 * 1024, 'unexpected file size')
                stream = tar.extractfile(member)
                require(stream is not None, 'unreadable member')
                data = stream.read()
                require(len(data) == member.size, 'truncated member')
                entries[name] = (member.mode, data)
    require(set(entries) == (set(files) | set(dirs)), 'unexpected ' + label + ' members')
    return entries


def md5_table(raw, payload):
    table = {}
    for line in raw.decode('ascii').splitlines():
        m = re.fullmatch(r'([0-9a-f]{32})  (.+)', line)
        require(m is not None, 'invalid md5sums format')
        digest, name = m.groups()
        require(name in payload and payload[name][1] is not None and name not in table, 'unexpected md5sums member')
        require(hashlib.md5(payload[name][1], usedforsecurity=False).hexdigest() == digest, 'payload MD5 mismatch')
        table[name] = digest
    require(set(table) == {name for name, (_, data) in payload.items() if data is not None}, 'incomplete md5sums')
    return table


def reduced_control(raw, version, removed_size):
    # Require the original package identity; preserve all metadata except Installed-Size.
    text = raw.decode('utf-8')
    for field, value in [('Package','listening-atlas-next'), ('Version',version), ('Architecture','amd64')]:
        require(re.findall(r'^' + field + r': (.*)$', text, flags=re.M) == [value], 'unexpected package identity')
    sizes = re.findall(r'^Installed-Size: ([0-9]+)$', text, flags=re.M)
    require(len(sizes) == 1, 'invalid Installed-Size')
    # Approximate KiB size as specified by Debian: all directories are retained.
    new_size = int(sizes[0]) - ((removed_size + 1023) // 1024)
    require(new_size > 0, 'invalid reduced Installed-Size')
    return re.sub(r'^Installed-Size: [0-9]+$', 'Installed-Size: ' + str(new_size), text, count=1, flags=re.M).encode('utf-8')


def read_deb(path, files):
    data = manifest(subprocess.check_output(['dpkg-deb', '--fsys-tarfile', str(path)]), files, DIRS, label='payload')
    ctrl = manifest(subprocess.check_output(['dpkg-deb', '--ctrl-tarfile', str(path)]), CONTROL, {}, label='control')
    md5_table(ctrl['md5sums'][1], data)
    return data, ctrl


def rebuild_without_media(source, destination, version):
    original, control = read_deb(source, FILES)
    plugin = original[PLUGIN][1]
    require(plugin.startswith(b'\x7fELF'), 'expected ELF media-only plugin')
    kept = {name: entry for name, entry in original.items() if name != PLUGIN}
    sums = md5_table(control['md5sums'][1], original)
    wanted_ctrl = {
        'control': (CONTROL['control'], reduced_control(control['control'][1], version, len(plugin))),
        'md5sums': (CONTROL['md5sums'], ''.join(digest + '  ' + name + '\n' for name, digest in sums.items() if name != PLUGIN).encode('ascii')),
    }
    with tempfile.TemporaryDirectory(prefix='atlas-deb-root-') as tmp:
        root = Path(tmp)
        root.chmod(0o755)
        # All names originate from static allowlists; no tar extraction.
        for name in sorted(DIRS, key=lambda n:(n.count('/'), n)):
            p = root / name
            p.mkdir()
            p.chmod(DIRS[name])
        for name, (mode, content) in kept.items():
            if content is not None:
                p = root / name
                p.write_bytes(content)
                p.chmod(mode)
        (root / 'DEBIAN').mkdir()
        (root / 'DEBIAN').chmod(0o755)
        for name, (mode, content) in wanted_ctrl.items():
            p = root / 'DEBIAN' / name
            p.write_bytes(content)
            p.chmod(mode)
        subprocess.run(['dpkg-deb', '--build', '--root-owner-group', str(root), str(destination)], check=True, stdout=subprocess.DEVNULL)
    new_payload, new_ctrl = read_deb(destination, {name: mode for name, mode in FILES.items() if name != PLUGIN})
    require(new_payload == kept, 'non-media payload altered')
    require(new_ctrl == wanted_ctrl, 'unexpected control changes')
    subprocess.run(['dpkg-deb','--info',str(destination)], check=True, stdout=subprocess.DEVNULL)
    subprocess.run(['dpkg-deb','--contents',str(destination)], check=True, stdout=subprocess.DEVNULL)
    print('Debian package: removed only unused asset:// media plugin; remaining paths/modes/bytes, control and MD5 verified.')

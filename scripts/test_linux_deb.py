"""Synthetic tests for Debian manifest validation and precise single-member removal."""
import hashlib, io, tarfile, unittest
from linux_deb import manifest, md5_table, reduced_control, rebuild_without_media, FILES, DIRS, CONTROL, PLUGIN
from pathlib import Path
import shutil, subprocess, tempfile


def tar(entries):
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode='w') as t:
        for name, mode, data in entries:
            m = tarfile.TarInfo(name)
            m.mode = mode
            if data is None:
                m.type = tarfile.DIRTYPE
                t.addfile(m)
            else:
                m.size = len(data)
                t.addfile(m, io.BytesIO(data))
    return raw.getvalue()


class DebTests(unittest.TestCase):
    def test_manifest_rejects_traversal_wrong_mode_missing_and_duplicate(self):
        files = {'usr/bin/a': 0o755}
        dirs = {'usr': 0o755, 'usr/bin': 0o755}
        good = [('usr',0o755,None),('usr/bin',0o755,None),('usr/bin/a',0o755,b'a')]
        self.assertEqual(manifest(tar(good),files,dirs,label='test')['usr/bin/a'],(0o755,b'a'))
        for bad in (good+[('../x',0o644,b'x')], good+[good[-1]], good[:-1], good[:-1]+[('usr/bin/a',0o4755,b'a')]):
            with self.assertRaises(SystemExit):
                manifest(tar(bad),files,dirs,label='test')

    def test_md5_completeness_and_identity(self):
        files={'usr/bin/a':(0o755,b'a'),'usr':(0o755,None)}
        digest=hashlib.md5(b'a',usedforsecurity=False).hexdigest()
        self.assertEqual(md5_table((digest+'  usr/bin/a\n').encode(),files),{'usr/bin/a':digest})
        for bad in (b'',b'0'*32+b'  usr/bin/a\n', (digest+'  ../a\n').encode()):
            with self.assertRaises(SystemExit):
                md5_table(bad,files)
        control=b'Package: listening-atlas-next\nVersion: 0.4.0\nArchitecture: amd64\nInstalled-Size: 100\nDescription: dummy\n'
        self.assertEqual(reduced_control(control,'0.4.0',1025),control.replace(b'Size: 100',b'Size: 98'))
        with self.assertRaises(SystemExit):
            reduced_control(control,'0.3.0',10)

    @unittest.skipUnless(shutil.which('dpkg-deb'), 'dpkg-deb is Linux-only')
    def test_actual_dpkg_roundtrip(self):
        with tempfile.TemporaryDirectory(prefix='atlas-deb-test-') as tmp:
            root=Path(tmp)/'root'
            root.mkdir()
            root.chmod(0o755)
            for name in sorted(DIRS,key=lambda x:(x.count('/'),x)):
                p=root/name
                p.mkdir()
                p.chmod(DIRS[name])
            sums=[]
            for name,mode in FILES.items():
                data=b'\x7fELFfake' if name==PLUGIN else b'anonymous:'+name.encode()
                p=root/name
                p.write_bytes(data)
                p.chmod(mode)
                sums.append(hashlib.md5(data,usedforsecurity=False).hexdigest()+'  '+name+'\n')
            (root/'DEBIAN').mkdir()
            (root/'DEBIAN/control').write_text('Package: listening-atlas-next\nVersion: 0.4.0\nArchitecture: amd64\nInstalled-Size: 100\nMaintainer: Atlas\nDescription: fixture only\n',encoding='ascii')
            (root/'DEBIAN/md5sums').write_text(''.join(sums),encoding='ascii')
            for p in (root/'DEBIAN/control',root/'DEBIAN/md5sums'):
                p.chmod(0o644)
            src=Path(tmp)/'original.deb'
            dst=Path(tmp)/'reduced.deb'
            subprocess.run(['dpkg-deb','--build','--root-owner-group',str(root),str(src)],check=True,stdout=subprocess.DEVNULL)
            rebuild_without_media(src,dst,'0.4.0')


if __name__=='__main__':
    unittest.main()

// Explicit argv keeps cargo's --locked after Tauri's separator on Windows and Unix.
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { homedir } from 'node:os';
import { resolve, sep } from 'node:path';
const root = fileURLToPath(new URL('../', import.meta.url));
const cli = fileURLToPath(new URL('../node_modules/@tauri-apps/cli/tauri.js', import.meta.url));
const kind = process.argv[2] ?? 'portable';
if (!['portable','app','deb'].includes(kind)) throw new Error('Use portable, app or deb');
const format = kind === 'portable' ? ['--no-bundle'] : ['--bundles',kind];
// Release binaries must not embed the developer's account name or checkout.
// Cargo's encoded delimiter keeps paths containing spaces as a single rustc arg.
const home=homedir();
const flags=process.env.CARGO_ENCODED_RUSTFLAGS
  ? process.env.CARGO_ENCODED_RUSTFLAGS.split('\x1f')
  : (process.env.RUSTFLAGS??'').trim().split(/\s+/).filter(Boolean);
const mappings=[
  [home,'/build/user'],
  [process.env.CARGO_HOME||resolve(home,'.cargo'),'/build/cargo'],
  [process.env.RUSTUP_HOME||resolve(home,'.rustup'),'/build/rustup'],
  [resolve(root),'/build/workspace']
];
for(const [from,to] of mappings){
  if(!from||from.length<4)throw new Error('Invalid build path remapping');
  flags.push('--remap-path-prefix='+from+'='+to);
  if(sep==='\\')flags.push('--remap-path-prefix='+from.replaceAll('\\','/')+'='+to);
}
if(process.platform==='win32')flags.push('-Clink-arg=/PDBALTPATH:%_PDB%');
const env={...process.env,CARGO_ENCODED_RUSTFLAGS:flags.join('\x1f')};
// C/C++ dependencies can also embed __FILE__ or compiler debug paths.
// Unix GCC/Clang prefix maps cover native objects that Rust remapping alone cannot.
if(process.platform!=='win32'){
  const nativeFlags=mappings.flatMap(([from,to])=>[
    '-ffile-prefix-map='+from+'='+to,
    '-fdebug-prefix-map='+from+'='+to,
    '-fmacro-prefix-map='+from+'='+to
  ]).map(x=>JSON.stringify(x)).join(' ');
  for(const key of ['CFLAGS','CXXFLAGS'])env[key]=[env[key]||'',nativeFlags].filter(Boolean).join(' ');
  env.CC_SHELL_ESCAPED_FLAGS='1';
}
const result = spawnSync(process.execPath, [cli,'build',...format,'--ci','--','--locked'], {cwd:root,stdio:'inherit',shell:false,env});
if (result.error) throw result.error;
process.exitCode = result.status ?? 1;

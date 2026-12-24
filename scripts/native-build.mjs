// Explicit argv keeps cargo's --locked after Tauri's separator on Windows and Unix.
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
const root = fileURLToPath(new URL('../', import.meta.url));
const cli = fileURLToPath(new URL('../node_modules/@tauri-apps/cli/tauri.js', import.meta.url));
const kind = process.argv[2] ?? 'portable';
if (!['portable','app','deb'].includes(kind)) throw new Error('Use portable, app or deb');
const format = kind === 'portable' ? ['--no-bundle'] : ['--bundles',kind];
const result = spawnSync(process.execPath, [cli,'build',...format,'--ci','--','--locked'], {cwd:root,stdio:'inherit',shell:false});
if (result.error) throw result.error;
process.exitCode = result.status ?? 1;

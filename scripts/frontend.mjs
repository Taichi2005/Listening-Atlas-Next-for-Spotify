// Tauri build hook: use the project's locked Vite, without a global package manager.
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
const root = fileURLToPath(new URL('../', import.meta.url));
const vite = fileURLToPath(new URL('../node_modules/vite/bin/vite.js',import.meta.url));
if (!['build','dev'].includes(process.argv[2])) throw new Error('Expected build or dev');
const child=spawn(process.execPath,[vite,...(process.argv[2]==='build'?['build']:[])],{cwd:root,stdio:'inherit'});
child.on('error',()=>{process.exitCode=1});
child.on('exit',code=>{process.exitCode=code??1});
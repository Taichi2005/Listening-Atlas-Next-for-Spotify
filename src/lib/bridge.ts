import { invoke } from '@tauri-apps/api/core';

export interface Profile { id: string; name: string }
export interface Job { id: string; phase:'running'|'done'|'cancelled'|'error'; done:number; total:number; label:string; error?:string; result?:any }
/** The frontend never receives ZIP paths or filesystem permissions. */
export const profiles = () => invoke<Profile[]>('profiles');
export const createProfile = (name:string) => invoke<Profile>('create_profile',{name});
export const pickAndImport = (id:string) => invoke<string|null>('pick_and_import',{id});
export const status = (job:string) => invoke<Job>('job_status',{job});
export const cancel = (job:string) => invoke<void>('cancel_job',{job});
export const query = (id:string,view:string,opts:Record<string,unknown>={}) => invoke<any>('query',{id,view,opts});
export const mark = (id:string,key:string,value:boolean) => invoke<void>('mark',{id,key,value});
/** Accepts a validated 22-character track ID or Spotify track URI, never an arbitrary URL. */
export const openTrack = (id:string) => invoke<void>('open_track',{id});
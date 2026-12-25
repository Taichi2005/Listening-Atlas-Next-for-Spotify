import {query} from './bridge'; import {errorMessageKey} from './i18n';
export class ScopedQuery<T> {
 raw=$state<T|null>(null);
 pending=$state(false);
 error=$state('');
 private generation=0;
 private owner='';
 private signature='';
 private latest:{id:string;view:string;opts:Record<string,unknown>}|null=null;
 async load(id:string,view:string,opts:Record<string,unknown>,preserve=false) {
  const g=++this.generation;
  const same=preserve&&this.owner===id&&this.signature===JSON.stringify([view,...Object.entries(opts).filter(([k])=>!['offset','limit','calendarOffset','calendarLimit'].includes(k))]);
  this.owner=id;this.signature=JSON.stringify([view,...Object.entries(opts).filter(([k])=>!['offset','limit','calendarOffset','calendarLimit'].includes(k))]);
  this.latest={id,view,opts:{...opts}};this.pending=Boolean(id);this.error='';
  if(!same)this.raw=null;
  if(!id)return;
  try{const value=await query(id,view,opts);if(g!==this.generation)return;if(!value||typeof value!=='object')throw Error('Unexpected result');this.raw=value as T;}
  catch(e){if(g===this.generation)this.error=errorMessageKey(e);}
  finally{if(g===this.generation)this.pending=false;}
 }
 retry(){const last=this.latest;if(last)void this.load(last.id,last.view,last.opts);}
 stop(){this.generation++;this.owner='';this.latest=null;this.raw=null;this.pending=false;this.error='';}
}

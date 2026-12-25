import {dimensions,type CardModel,type CardLine} from './model';

const fonts='system-ui, "Segoe UI", "Noto Sans CJK JP", "Noto Sans CJK SC", "Noto Sans CJK KR", "Apple SD Gothic Neo", sans-serif';
const palettes={
 light:{bg:'#F5F1E7',paper:'#FFFCF6',ink:'#18222B',muted:'#526066',accent:'#005D55',accent2:'#D3E9E0',stroke:'#C9D1C9',hero:'#143E3E',heroText:'#F2FAF6',heroMuted:'#CBE5DC',soft:'#EDF0E7'},
 dark:{bg:'#102329',paper:'#192F36',ink:'#F4F6ED',muted:'#B4C7C9',accent:'#A6E8CB',accent2:'#274F48',stroke:'#426061',hero:'#263F41',heroText:'#E7FFF2',heroMuted:'#B8D9D4',soft:'#233D42'}
};
type Palette=typeof palettes.light;
type Box={x:number;y:number;w:number;h:number};
function round(c:CanvasRenderingContext2D,b:Box,r=24){
 const {x,y,w,h}=b;const z=Math.max(0,Math.min(r,w/2,h/2));
 c.beginPath();c.moveTo(x+z,y);c.lineTo(x+w-z,y);c.quadraticCurveTo(x+w,y,x+w,y+z);c.lineTo(x+w,y+h-z);c.quadraticCurveTo(x+w,y+h,x+w-z,y+h);c.lineTo(x+z,y+h);c.quadraticCurveTo(x,y+h,x,y+h-z);c.lineTo(x,y+z);c.quadraticCurveTo(x,y,x+z,y);c.closePath();
}
function fill(c:CanvasRenderingContext2D,b:Box,color:string,r=20){c.fillStyle=color;round(c,b,r);c.fill();}
function line(c:CanvasRenderingContext2D,x:number,y:number,w:number,color:string,dashed=false){c.strokeStyle=color;c.lineWidth=1.6;c.setLineDash(dashed?[8,8]:[]);c.beginPath();c.moveTo(x,y);c.lineTo(x+w,y);c.stroke();c.setLineDash([]);}
const setFont=(c:CanvasRenderingContext2D,size:number,weight=500)=>{c.font=`${weight} ${size}px ${fonts}`;};
function fitText(c:CanvasRenderingContext2D,value:string,maxWidth:number,size:number,min:number,weight:number):{value:string;size:number}{
 let used=size;setFont(c,used,weight);
 while(used>min&&c.measureText(value).width>maxWidth){used=Math.max(min,used-2);setFont(c,used,weight);}
 if(c.measureText(value).width<=maxWidth)return {value,size:used};
 const chars=Array.from(value);let out='';
 for(const ch of chars){if(c.measureText(out+ch+'…').width>maxWidth)break;out+=ch;}
 return {value:out+'…',size:used};
}
function text(c:CanvasRenderingContext2D,value:string,x:number,y:number,w:number,size:number,color:string,weight=500,min=Math.min(size,18),align:CanvasTextAlign='left'){
 if(w<=0)return;
 const fitted=fitText(c,value,w,size,min,weight);setFont(c,fitted.size,weight);c.fillStyle=color;c.textAlign=align;c.textBaseline='middle';
 c.save();c.beginPath();c.rect(align==='right'?x-w:align==='center'?x-w/2:x,y-size*0.80,w,size*1.6);c.clip();c.fillText(fitted.value,x,y);c.restore();
}
function mark(c:CanvasRenderingContext2D,p:Palette,x:number,y:number,scale:number){
 // Original atlas mark, purely geometric. No external assets or service logos.
 c.save();c.translate(x,y);c.scale(scale,scale);
 c.fillStyle=p.accent;c.beginPath();c.arc(11,11,10,0,Math.PI*2);c.fill();
 c.strokeStyle=p.paper;c.lineWidth=2.5;c.beginPath();c.moveTo(5,13);c.lineTo(9,9);c.lineTo(13,12);c.lineTo(17,6);c.stroke();c.restore();
}
function header(c:CanvasRenderingContext2D,m:CardModel,p:Palette,w:number,margin:number,story:boolean){
 const x=margin,y=56,wide=m.ratio==='wide';
 mark(c,p,x,y-9,1.6);
 text(c,'LISTENING ATLAS  /  STUDIO',x+48,y+9,w-2*margin-60,24,p.accent,750,18);
 text(c,m.title,x,y+78,w-2*margin,story?74:wide?65:60,p.ink,800,36);
 text(c,m.period+'  ·  '+m.media+'  ·  JST',x,y+142,w-2*margin,story?29:27,p.muted,550,17);
 line(c,x,y+178,w-2*margin,p.stroke,m.kind==='receipt');
}
function footer(c:CanvasRenderingContext2D,m:CardModel,p:Palette,x:number,y:number,w:number,story:boolean){
 line(c,x,y,w,p.stroke,m.kind==='receipt');
 text(c,m.source+'  ·  '+m.zeroLabel+': '+m.zeroValue,x,y+27,w,story?26:22,p.ink,650,17);
 text(c,m.missing,x,y+54,w,story?23:20,p.muted,500,16);
 text(c,m.coverageNote,x,y+81,w,story?23:20,p.muted,500,16);
 text(c,m.foot,x,y+108,w,story?23:20,p.muted,500,16);
}
function total(c:CanvasRenderingContext2D,m:CardModel,p:Palette,b:Box){
 fill(c,b,p.hero,26);
 const pad=26;const valueSize=Math.min(84,b.h*.41);
 text(c,m.totalLabel+' · '+m.metric,b.x+pad,b.y+b.h*.22,b.w-pad*2,Math.min(30,b.h*.15),p.heroMuted,650,18);
 text(c,m.total,b.x+pad,b.y+b.h*.64,b.w-pad*2,valueSize,p.heroText,800,32);
 // Orbit motif: restrained decorative bands placed behind nothing important.
}
function fan(c:CanvasRenderingContext2D,m:CardModel,p:Palette,b:Box){
 fill(c,b,p.hero,26);
 const pad=26,head=m.rows[0],has=Boolean(head),tiny=b.h<200;
 if(!has){text(c,m.noRanks,b.x+pad,b.y+b.h/2,b.w-pad*2,34,p.heroText,700,20);return;}
 const long=b.h>=320;
 text(c,m.rankOne+' · '+m.group,b.x+pad,b.y+b.h*.16,b.w-pad*2,Math.min(32,b.h*.15),p.heroMuted,700,18);
 text(c,head.name,b.x+pad,b.y+b.h*.42,b.w-pad*2,Math.min(66,b.h*.25),p.heroText,800,26);
 if(head.detail)text(c,head.detail,b.x+pad,b.y+b.h*.60,b.w-pad*2,Math.min(29,b.h*.13),p.heroMuted,500,18);
 text(c,head.value+'  ·  '+m.metric,b.x+pad,b.y+b.h*(head.detail ? .81:.74),b.w-pad*2,Math.min(37,b.h*.16),p.heroText,650,20);
 if(long&&!tiny){c.fillStyle=p.heroMuted;c.globalAlpha=0.35;for(let i=0;i<5;i++){c.beginPath();c.arc(b.x+b.w-pad-i*12,b.y+pad,3,0,Math.PI*2);c.fill();}c.globalAlpha=1;}
}
function tiles(c:CanvasRenderingContext2D,m:CardModel,p:Palette,b:Box,cols:number){
 const gap=10,count=m.tiles.length,rows=Math.ceil(count/cols),cw=(b.w-gap*(cols-1))/cols,ch=(b.h-gap*(rows-1))/rows;
 m.tiles.forEach((t,i)=>{
  const x=b.x+(i%cols)*(cw+gap),y=b.y+Math.floor(i/cols)*(ch+gap),pad=16;
  fill(c,{x,y,w:cw,h:ch},i===0?p.accent2:p.soft,18);
  text(c,t.label,x+pad,y+ch*.25,cw-pad*2,Math.min(26,ch*.23),p.muted,650,16);
  text(c,t.value,x+pad,y+ch*.68,cw-pad*2,Math.min(49,ch*.41),p.ink,800,21);
 });
}
function rankRow(c:CanvasRenderingContext2D,p:Palette,r:CardLine,x:number,y:number,w:number,h:number){
 const size=Math.max(19,Math.min(h>=100?44:30,h*.42)),pad=8,rankW=Math.min(50,w*.12),valueW=Math.min(w*.41,220);
 text(c,String(r.rank).padStart(2,'0'),x+pad,y+h*(r.detail&&h>=48?.39:.48),rankW,Math.min(size,26),p.accent,780,17);
 const left=x+rankW+pad+8,right=x+w-pad;
 text(c,r.name,left,y+h*(r.detail&&h>=48?.34:.48),w-rankW-valueW-pad*3-10,size,p.ink,680,17);
 if(r.detail&&h>=48)text(c,r.detail,left,y+h*.72,w-rankW-valueW-pad*3-10,Math.max(16,Math.min(21,h*.24)),p.muted,500,16);
 text(c,r.value,right,y+h*.48,valueW,size,p.ink,760,16,'right');
 line(c,x+pad,y+h,w-pad*2,p.stroke);
}
function ranks(c:CanvasRenderingContext2D,m:CardModel,p:Palette,b:Box,list:CardLine[],preferTwo=false){
 text(c,m.rankHeading,b.x,b.y+16,b.w,26,p.accent,800,17);
 const y=b.y+40,h=b.h-40;
 if(!list.length){text(c,m.noRanks,b.x+8,y+36,b.w-16,28,p.muted,600,18);return;}
 const cols=preferTwo&&list.length>5?2:1,gap=18,rows=Math.ceil(list.length/cols),cw=(b.w-gap*(cols-1))/cols;
 const rowH=Math.min(m.ratio==='story'?(rows<=3?245:rows<=5?185:120):76,h/rows);
 list.forEach((item,i)=>rankRow(c,p,item,b.x+Math.floor(i/rows)*(cw+gap),y+(i%rows)*rowH,cw,rowH));
}
/** Paints the same local Canvas for preview and the explicitly requested PNG.
 * Only display-ready fields arrive here, not profiles, raw events, IDs or URLs.
 * No SVG, HTML, image fetch, font loading, external asset or script interpretation.
 */
export function paintStudio(canvas:HTMLCanvasElement,m:CardModel):void{
 const [w,h]=dimensions[m.ratio];
 canvas.width=w;canvas.height=h;
 const c=canvas.getContext('2d',{alpha:false});if(!c)throw new Error('Canvas unavailable');
 const p=palettes[m.theme],margin=m.ratio==='wide'?64:62,story=m.ratio==='story',wide=m.ratio==='wide';
 c.fillStyle=p.bg;c.fillRect(0,0,w,h);
 fill(c,{x:22,y:22,w:w-44,h:h-44},p.paper,36);
 header(c,m,p,w,margin,story);
 const body={x:margin,y:256,w:w-2*margin,h:h-256-164};const footY=h-154;
 if(wide){
   const gap=26,leftW=Math.min(585,body.w*.40),rightW=body.w-leftW-gap;
   const a={x:body.x,y:body.y,w:leftW,h:body.h},r={x:body.x+leftW+gap,y:body.y,w:rightW,h:body.h};
   if(m.kind==='wall'){tiles(c,m,p,a,2);ranks(c,m,p,r,m.rows,true);}
   else if(m.kind==='fan'){fan(c,m,p,{...a,h:a.h*.68});total(c,m,p,{...a,y:a.y+a.h*.68+14,h:a.h*.32-14});ranks(c,m,p,r,m.rows,true);}
   else {total(c,m,p,{...a,h:a.h*.47});tiles(c,m,p,{...a,y:a.y+a.h*.47+13,h:a.h*.53-13},2);ranks(c,m,p,r,m.rows,true);}
 }else if(m.kind==='wall'){
   const th=story?460:224;tiles(c,m,p,{...body,h:th},story?2:3);
   ranks(c,m,p,{...body,y:body.y+th+26,h:body.h-th-26},m.rows,!story);
 }else{
   const heroH=story?(m.kind==='fan'?355:260):m.kind==='fan'?180:155;
   if(m.kind==='fan')fan(c,m,p,{...body,h:heroH});else total(c,m,p,{...body,h:heroH});
   let next=body.y+heroH+16;
   if(m.kind==='fan'){
     const totalH=story?160:98;total(c,m,p,{...body,y:next,h:totalH});next+=totalH+16;
   }else if(story){
     const tilesH=280;tiles(c,m,p,{...body,y:next,h:tilesH},3);next+=tilesH+16;
   }
   const section={...body,y:next,h:body.y+body.h-next};
   ranks(c,m,p,section,m.rows,!story&&m.rows.length>5);
 }
 footer(c,m,p,margin,footY,w-margin*2,story);
}

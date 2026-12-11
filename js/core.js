/* The bridge to the Rust core (core/ in the repo, compiled to core.wasm): the place data, time zone maths, the query
   parser and the clock and date strings. chart.js and app.js import all of that from here, under the names the old
   JavaScript modules used. In return the core asks this file for what only the browser knows: time zone offsets
   (Intl, so the browser's time zone data stays in charge), which zone ids exist, and Unicode folding for accents. */
const enc=new TextEncoder(),dec=new TextDecoder();
let X;
const mem=()=>new Uint8Array(X.memory.buffer);  // fresh each time: the core's memory can grow and move
const read=(p,n)=>dec.decode(mem().subarray(p,p+n));

/* ---------- what the core asks the browser ---------- */
const FMT=new Map();  // one formatter per zone: building one is the slow part, so checking a zone keeps it for later
function fmt(tz){
  let f=FMT.get(tz);
  if(!f){f=new Intl.DateTimeFormat('en-US',{timeZone:tz,hourCycle:'h23',year:'numeric',month:'numeric',day:'numeric',hour:'numeric',minute:'numeric',second:'numeric'});FMT.set(tz,f)}
  return f;
}
function tzOK(tz){try{fmt(tz);return true}catch(e){return false}}
function offsetMin(tz,t){
  const o={};
  for(const x of fmt(tz).formatToParts(new Date(t)))o[x.type]=x.value;
  const u=Date.UTC(+o.year,+o.month-1,+o.day,+o.hour%24,+o.minute,+o.second);
  return Math.round((u-Math.floor(t/1000)*1000)/60000);
}
const host={
  offset:(p,n,t)=>offsetMin(read(p,n),t),
  tz_ok:(p,n)=>tzOK(read(p,n))?1:0,
  fold:(p,n,out,cap)=>{  // lower case, accents dropped; if it doesn't fit, say how much room it needs
    const b=enc.encode(read(p,n).toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g,''));
    if(b.length>cap)return -b.length;
    mem().set(b,out);return b.length;
  }
};
X=(await WebAssembly.instantiate(await (await fetch(new URL('core.wasm',import.meta.url))).arrayBuffer(),{host})).instance.exports;

/* ---------- calling the core ---------- */
/* strings go in as (pointer, length) and are freed after; a text result is read from the core's output buffer */
function call(f,...args){
  const a=[],held=[];
  for(const v of args){
    if(typeof v!=='string'){a.push(v);continue}
    const b=enc.encode(v),p=X.wt_alloc(b.length);
    mem().set(b,p);a.push(p,b.length);held.push([p,b.length]);
  }
  try{return X[f](...a)}finally{for(const [p,n] of held)X.wt_free(p,n)}
}
const text=(f,...a)=>{const n=call(f,...a);return read(X.wt_out(),n)};
const json=(f,...a)=>JSON.parse(text(f,...a));
const zone=p=>p.fixed!=null?[+p.fixed,'']:[NaN,p.tz||''];  // a place as the core takes it

/* ---------- tables ---------- */
let zones=[],dev='UTC';
try{zones=Intl.supportedValuesOf('timeZone')}catch(e){}
try{dev=Intl.DateTimeFormat().resolvedOptions().timeZone||'UTC'}catch(e){}
const T=json('wt_init',zones.join('\n'),dev);
const {MON,WD,WDL,DEFAULTS}=T,LOCAL=T.local,BYNAME=new Map(T.byName.map(p=>[p.name,p]));

/* ---------- time zone maths ---------- */
function wall(p,t){
  call('wt_wall',...zone(p),t);
  const v=new Float64Array(X.memory.buffer,X.wt_nums(),8);
  return{y:v[0],mo:v[1],d:v[2],h:v[3],mi:v[4],wd:v[5],off:v[6],day:v[7]};
}
const toInstant=(p,y,mo,d,h,mi)=>call('wt_to_instant',...zone(p),y,mo,d,h,mi);
const stdOff=(p,y)=>call('wt_std_off',...zone(p),y);
const isDST=(p,t)=>call('wt_is_dst',...zone(p),t)===1;
const abbrFor=(p,t)=>text('wt_abbr',...zone(p),t);
const keyOf=p=>text('wt_key',...zone(p));
const canon=tz=>text('wt_canon',tz);
const fmtOff=off=>text('wt_fmt_off',off);
const offToken=off=>text('wt_off_token',off);
const fixedPlace=off=>json('wt_fixed_place',off);

/* ---------- clock and date strings (fmt is '12' or '24') ---------- */
const pad=n=>text('wt_pad',n);
const timeParts=(h,mi,fmt)=>text('wt_time_parts',h,mi,fmt==='24'?1:0).split('\u0001');
const timeStr=(h,mi,fmt)=>text('wt_time_str',h,mi,fmt==='24'?1:0);
const dateStr=w=>text('wt_date_str',w.y,w.mo,w.d,w.wd,new Date().getFullYear());
const durStr=ms=>text('wt_dur_str',ms);

/* ---------- reading queries ---------- */
const parse=(raw,now)=>json('wt_parse',String(raw),now);
const setMer=(s,m)=>text('wt_set_mer',s,m);
const resolvePlace=s=>json('wt_resolve',s);

export {MON,WD,WDL,DEFAULTS,BYNAME,LOCAL,pad,canon,tzOK,wall,toInstant,stdOff,isDST,abbrFor,fmtOff,offToken,fixedPlace,keyOf,timeParts,timeStr,dateStr,durStr,parse,setMer,resolvePlace};

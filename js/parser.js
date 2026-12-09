/* Reading what people type. The place table and the browser's zone ids are built into a name index (names, aliases,
   abbreviations, zone ids); parse() normalises the text, takes out the places and zones it names, then the date,
   am or pm and the time, and resolves them to an instant. Also exports the places by name and LOCAL, the viewer's zone. */
import {DATA,SKIP} from './data.js';
import {canon,tzOK,wall,toInstant,fixedPlace,offToken} from './timezone.js';

/* ---------- places and the name index ---------- */
const BYNAME=new Map(),INDEX=new Map(),TZFIRST=new Map();
function norm(raw){
  return String(raw).toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g,'')
    .replace(/[−–—]/g,'-')
    .replace(/(^|[^a-z])([ap])\.\s?m\.?(?![a-z])/g,'$1$2m')
    .replace(/[‘’']/g,'')
    .replace(/\bo\s?clock\b/g,' ')
    .replace(/→|=>|->/g,' to ')
    .replace(/\.(?!\d)/g,' ')
    .replace(/[,;!?()[\]{}"“”@|]/g,' ')
    .replace(/\s+/g,' ').trim();
}
function addAlias(alias,p,kind){const k=norm(alias);if(k&&!INDEX.has(k))INDEX.set(k,{place:p,kind})}
DATA.split('\n').forEach(line=>{
  const [name,tz,la,lo,al='']=line.split(';');
  if(!tzOK(tz))return;
  const p={name,tz,lat:+la,lon:+lo};
  BYNAME.set(name,p);
  if(!TZFIRST.has(canon(tz)))TZFIRST.set(canon(tz),p);
  al.split(',').forEach(a=>{if(!a)return;const [w,kind='']=a.split(':');addAlias(w,p,kind)});
  addAlias(name,p,'');
});
try{
  for(const tz of Intl.supportedValuesOf('timeZone')){
    if(!tz.includes('/')||/^(Etc|Antarctica|SystemV|US|Canada|Mexico|Brazil|Chile)\//.test(tz))continue;
    const city=tz.split('/').pop().replace(/_/g,' '),k=norm(city);
    const rep=TZFIRST.get(canon(tz)),p=rep&&norm(rep.name)===k?rep:{name:city,tz,lat:null,lon:null};
    addAlias(tz,p,'');
    if(k.length>2&&!SKIP.has(k))addAlias(k,p,'');
  }
}catch(e){}
const KEYS=[...INDEX.keys()].sort((a,b)=>b.length-a.length);
let devTz='UTC';
try{devTz=Intl.DateTimeFormat().resolvedOptions().timeZone||'UTC'}catch(e){}
if(!tzOK(devTz))devTz='UTC';
const devRep=TZFIRST.get(canon(devTz));
const LOCAL={name:'Your time',tz:devTz,lat:devRep?devRep.lat:null,lon:devRep?devRep.lon:null,local:true};
const P_UTC=BYNAME.get('UTC')||{name:'UTC',tz:'UTC',lat:51.48,lon:0};

/* ---------- parsing ---------- */
const NUMW={one:1,two:2,three:3,four:4,five:5,six:6,seven:7,eight:8,nine:9,ten:10,eleven:11,twelve:12,thirteen:13,fourteen:14,fifteen:15,sixteen:16,seventeen:17,eighteen:18,nineteen:19,twenty:20,thirty:30,forty:40,fourty:40,fifty:50};
const MONS='january|jan|february|febuary|feb|march|mar|april|apr|may|june|jun|july|jul|august|aug|september|sept|sep|october|oct|november|nov|december|dec';
const MONIDX={jan:0,feb:1,mar:2,apr:3,may:4,jun:5,jul:6,aug:7,sep:8,oct:9,nov:10,dec:11};
const DUR='((?:\\d+(?:\\.\\d+)?\\s*(?:hours|hour|hrs|hr|h|minutes|minute|mins|min|m)\\b\\s*(?:and\\s+)?)+)';
const RE_NOWPM=new RegExp('\\bnow\\s*([+-])\\s*'+DUR),RE_IN=new RegExp('\\bin\\s+'+DUR),RE_LATER=new RegExp(DUR+'\\s*(?:from now|later)\\b'),RE_AGO=new RegExp(DUR+'\\s*ago\\b');
const RE_DM=new RegExp('\\b(\\d{1,2})(?:st|nd|rd|th)?\\s+(?:of\\s+)?('+MONS+')\\b(?:\\s+(\\d{4})\\b)?');
const RE_MD=new RegExp('\\b('+MONS+')\\s+(\\d{1,2})(?:st|nd|rd|th)?\\b(?!\\s*(?:[:.h]\\d|am\\b|pm\\b|a\\b|p\\b|h\\b|mins?\\b|minutes?\\b|hours?\\b|hrs?\\b|to\\b|past\\b|after\\b|before\\b|till?\\b|until\\b))(?:\\s+(\\d{4})\\b)?');
const RE_REL=/\b(?:(\d{1,2})\s*(minutes|minute|mins|min|m)?|(quarter|half))\s+(to|till|til|until|before|of|past|after)\s+(\d{1,2})(?:[:.](\d{2}))?\b/g;
const FILL=new Set('at in on the to from for is it its what whats when time times zone timezone local standard daylight summer please pls convert conversion show me and a an of by around about approx approximately exactly sharp right this next coming vs versus equals eq will be would hrs hr h st o clock'.split(' '));
const durMs=s=>{let ms=0;s.replace(/(\d+(?:\.\d+)?)\s*(hours|hour|hrs|hr|h|minutes|minute|mins|min|m)\b/g,(m,n,u)=>{ms+=n*(u[0]==='h'?36e5:6e4);return m});return ms};
const leftovers=s=>s.split(/[^a-z0-9]+/).filter(w=>w&&!FILL.has(w));

function extractZones(s){
  const hits=[];
  s=s.replace(/\b(?:utc|gmt)\s*([+-])\s*(\d{1,2})(?:[:.]?(\d{2}))?\b/g,(m0,sg,hh,mm,pos)=>{
    const off=(sg==='-'?-1:1)*(hh*60+(+mm||0));
    if(Math.abs(off)<=840)hits.push({pos,place:fixedPlace(off),typed:offToken(off),kind:'a'});
    return' '.repeat(m0.length);
  });
  s=s.replace(/(^|\s)([+-])(\d{2}):?(\d{2})\b/g,(m0,b,sg,hh,mm,pos)=>{
    const off=(sg==='-'?-1:1)*(hh*60+(+mm));
    if(Math.abs(off)>840)return m0;
    hits.push({pos,place:fixedPlace(off),typed:offToken(off),kind:'a'});
    return b+' '.repeat(m0.length-b.length);
  });
  s=s.replace(/(\d)z\b/g,(m0,d,pos)=>{hits.push({pos,place:P_UTC,typed:'utc',kind:'a'});return d+' '});
  let pd=' '+s+' ';
  for(const k of KEYS){
    let i=pd.indexOf(k);
    while(i!==-1){
      const b=pd[i-1],a=pd[i+k.length];
      if((!/[a-z0-9]/.test(b)||(/\d/.test(b)&&k.length>2))&&!/[a-z0-9]/.test(a)){
        const e=INDEX.get(k);hits.push({pos:i-1,place:e.place,typed:k,kind:e.kind});
        pd=pd.slice(0,i)+' '.repeat(k.length)+pd.slice(i+k.length);
      }
      i=pd.indexOf(k,i+1);
    }
  }
  hits.sort((x,y)=>x.pos-y.pos);
  return{hits,rest:pd.slice(1,-1)};
}
function words(s){
  s=s.replace(/\b(?:half an hour|a half hour|half hour)\b/g,'30 min').replace(/\ban? hour\b/g,'1 hour').replace(/\ba quarter\b/g,'quarter');
  s=s.replace(/\b(twenty|thirty|forty|fourty|fifty)[\s-]+(one|two|three|four|five|six|seven|eight|nine)\b/g,(m,a,b)=>NUMW[a]+NUMW[b]);
  return s.replace(/\b(one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty|thirty|forty|fourty|fifty)\b/g,m=>NUMW[m]);
}
function extractDate(s,today){
  let date=null,mer=null;
  const set=(y,mo,d)=>{if(date)return;const x=new Date(Date.UTC(y,mo,d));date={y:x.getUTCFullYear(),mo:x.getUTCMonth(),d:x.getUTCDate()}};
  const rel=n=>set(today.y,today.mo,today.d+n);
  const md=(d,mon,y)=>{
    const mo=MONIDX[mon.slice(0,3)];let yr=y?+y:today.y;
    if(d<1||d>new Date(Date.UTC(yr,mo+1,0)).getUTCDate())return;
    if(!y&&Date.UTC(yr,mo,d)<Date.UTC(today.y,today.mo,today.d-31))yr++;
    set(yr,mo,d);
  };
  s=s.replace(/\b(\d{4})-(\d{1,2})-(\d{1,2})(?:t(?=\d))?/,(m0,y,mo,d)=>{if(mo>=1&&mo<=12&&d>=1&&d<=31)set(+y,mo-1,+d);return' '});
  s=s.replace(RE_DM,(m0,d,mon,y)=>{md(+d,mon,y);return' '});
  s=s.replace(RE_MD,(m0,mon,d,y)=>{md(+d,mon,y);return' '});
  s=s.replace(/\bday after (?:tomorrow|tmrw|tmr)\b/,()=>{rel(2);return' '});
  s=s.replace(/\b(?:tomorrow|tomorow|tommorow|tommorrow|tmrw|tmrow|tmr)\b/,()=>{rel(1);return' '});
  s=s.replace(/\byesterday\b/,()=>{rel(-1);return' '});
  s=s.replace(/\b(today|tonight|tonite)\b/,(m0,w)=>{rel(0);if(w!=='today')mer='pm';return' '});
  s=s.replace(/\bin\s+(\d+)\s*(?:d|days?)\b/,(m0,n)=>{rel(+n);return' '});
  s=s.replace(/\b(\d+)\s*(?:d|days?)\s+(?:from now|later)\b/,(m0,n)=>{rel(+n);return' '});
  s=s.replace(/\b(\d+)\s*(?:d|days?)\s+ago\b/,(m0,n)=>{rel(-n);return' '});
  s=s.replace(/\b(?:(next|this|coming)\s+)?(monday|mon|tuesday|tues|tue|wednesday|weds|wed|thursday|thurs|thur|thu|friday|fri|saturday|sat|sunday|sun)\b/,(m0,nx,w)=>{
    let delta=({mon:1,tue:2,wed:3,thu:4,fri:5,sat:6,sun:0}[w.slice(0,3)]-today.wd+7)%7;
    if(nx==='next'&&delta===0)delta=7;
    rel(delta);return' ';
  });
  return{found:!!date,date,mer,rest:s};
}
function extractMer(s){
  let mer=null,night=false;
  s=s.replace(/(\d)\s*(am|pm|a|p)(?![a-z])/g,(m0,d,x)=>{mer=x[0]==='a'?'am':'pm';return d+' '});
  s=s.replace(/\b(am|pm)\b/g,(m0,x)=>{mer=mer||x;return' '});
  s=s.replace(/\b(?:in the |this )?morning\b/g,()=>{mer=mer||'am';return' '});
  s=s.replace(/\b(?:in the |this )?(?:afternoon|evening)\b/g,()=>{mer=mer||'pm';return' '});
  s=s.replace(/\b(?:at |in the )?night\b/g,()=>{night=true;return' '});
  return{mer,night,rest:s};
}
function firstValid(re,s,fn){for(const m of s.matchAll(re)){const v=fn(m);if(v){v.rest=s.slice(0,m.index)+' '+s.slice(m.index+m[0].length);return v}}return null}
const is24=(txt,h)=>h>12||h===0||(txt.length===2&&txt[0]==='0');
function extractTime(s){
  let noon=false;
  s=s.replace(/\b(?:12\s*)?(?:noon|midday|mid-?\s?day)\b/,()=>{noon=true;return' 12:00 '}).replace(/\b(?:12\s*)?midnight\b/,' 00:00 ');
  const v=firstValid(RE_REL,s,m=>{
    const n=m[1]!=null?+m[1]:(m[3]==='quarter'?15:30);
    if(m[1]!=null&&!m[2]&&![5,10,15,20,25].includes(n))return null;
    const h=+m[5],mi=+(m[6]||0);
    if(n>59||h>23||mi>59)return null;
    return{h,mi,delta:/^(past|after)$/.test(m[4])?n:-n,h24:is24(m[5],h)};
  })
  ||firstValid(/\bhalf\s+(\d{1,2})\b/g,s,m=>+m[1]<=23&&{h:+m[1],mi:30,delta:0,h24:is24(m[1],+m[1])})
  ||firstValid(/\b(\d{1,2})[:.h](\d{2})(?::\d{2})?\b/g,s,m=>+m[1]<=23&&+m[2]<=59&&{h:+m[1],mi:+m[2],delta:0,h24:is24(m[1],+m[1])})
  ||firstValid(/\b(\d{3,4})\b/g,s,m=>{const x=m[1],h=+x.slice(0,-2),mi=+x.slice(-2);return h<=23&&mi<=59&&{h,mi,delta:0,h24:x.length===4&&is24(x.slice(0,2),h)}})
  ||firstValid(/\b(\d{1,2})h\b/g,s,m=>+m[1]<=23&&{h:+m[1],mi:0,delta:0,h24:true})
  ||firstValid(/\b(\d{1,2})\b/g,s,m=>+m[1]<=23&&{h:+m[1],mi:0,delta:0,h24:is24(m[1],+m[1])});
  if(!v)return{found:false,rest:s};
  if(noon)v.h24=true;
  v.found=true;
  return v;
}
function parse(raw,now){
  const r={raw,ok:false,live:false,mode:'clock',source:null,typed:'',kind:'',targets:[],amb:false,mer:null,ignored:[],rel:0,instant:now};
  let s=norm(raw);
  const live=mode=>{r.ok=true;r.live=true;r.mode=mode;return r};
  if(!s||s==='now'||s==='right now')return live('now');
  if(/^\d{10}(\d{3})?$/.test(s)){r.ok=true;r.mode='epoch';r.instant=s.length===10?s*1000:+s;r.source=P_UTC;r.typed='utc';r.kind='a';return r}
  let m=s.match(/^(\d{4})-(\d{2})-(\d{2})[t ](\d{2}):(\d{2})(?::(\d{2})(?:\.\d+)?)?\s*(z|[+-]\d{2}:?\d{2})$/);
  if(m){
    const off=m[7]==='z'?0:(m[7][0]==='-'?-1:1)*(m[7].slice(1,3)*60+ +m[7].slice(-2));
    r.ok=true;r.instant=Date.UTC(+m[1],m[2]-1,+m[3],+m[4],+m[5],+(m[6]||0))-off*60000;
    r.source=off?fixedPlace(off):P_UTC;r.typed=off?offToken(off):'utc';r.kind='a';return r;
  }
  const z=extractZones(s);s=z.rest;
  if(z.hits.length){r.source=z.hits[0].place;r.typed=z.hits[0].typed;r.kind=z.hits[0].kind;r.targets=z.hits.slice(1).map(h=>({place:h.place,typed:h.typed}))}
  const src=r.source||LOCAL;
  s=words(s);
  for(const [re,sign] of [[RE_NOWPM,0],[RE_IN,1],[RE_LATER,1],[RE_AGO,-1]]){
    const x=s.match(re);if(!x)continue;
    const ms=sign?sign*durMs(x[1]):(x[1]==='-'?-1:1)*durMs(x[2]);
    r.rel=ms;r.instant=now+ms;r.ignored=leftovers(s.replace(x[0],' '));
    return live('rel');
  }
  if(/\bnow\b/.test(s)){r.ignored=leftovers(s.replace(/\bnow\b/,' '));return live('now')}
  const today=wall(src,now);
  const dt=extractDate(s,today);s=dt.rest;
  s=s.replace(/\b(\d{1,2}) ([1-5]\d)\b(?! ?(?:minutes?|mins?|m|hours?|hrs?|h|to|past|after|before|till?|until|of|days?)\b)/g,(x,h,mi)=>+h<=23?h+':'+mi:x);
  const mw=extractMer(s);s=mw.rest;
  const tm=extractTime(s);s=tm.rest;
  r.ignored=leftovers(s);
  if(!tm.found&&!dt.found){
    if(!z.hits.length&&r.ignored.length)return r;
    return live('now');
  }
  let {y,mo,d}=dt.found?dt.date:today;
  r.ok=true;
  if(!tm.found){r.mode='date';r.instant=toInstant(src,y,mo,d,today.h,today.mi);return r}
  const mer=mw.mer||dt.mer;let h=tm.h;
  if(mw.night&&!mw.mer){if(h===12)h=0;else if(h>4&&h<12)h+=12}
  else if(mer){if(mer==='pm'&&h<12)h+=12;else if(mer==='am'&&h===12)h=0}
  else if(!tm.h24&&h>=1&&h<=12)r.amb=true;
  r.mer=h>=12?'pm':'am';
  let total=h*60+tm.mi+tm.delta,shift=0;
  while(total<0){total+=1440;shift--}
  while(total>=1440){total-=1440;shift++}
  r.instant=toInstant(src,y,mo,d+shift,Math.floor(total/60),total%60);
  return r;
}
function setMer(text,m){
  const s=text.replace(/(\d)\s*(?:[ap]\.?\s?m\.?|[ap])(?![a-z])/gi,'$1').replace(/\s+(?:am|pm)(?![a-z])/gi,'').trim();
  const re=/\d+(?::\d{2})?(?!.*\d)/;
  return re.test(s)?s.replace(re,x=>x+' '+m):s+' '+m;
}
function resolvePlace(text){
  const s=norm(text);if(!s)return null;
  const h=extractZones(s).hits[0];
  return h?h.place:null;
}

export {BYNAME,LOCAL,parse,setMer,resolvePlace};

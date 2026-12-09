/* The page, and the entry point. Holds the state (the parsed query, the city list, the clock format), writes the
   readout, has chart.js draw the graph, wires up the controls, and keeps the query, cities and format in localStorage. */
import {MON,DEFAULTS} from './data.js';
import {tzOK,wall,stdOff,isDST,abbrFor,fmtOff,offToken,fixedPlace,keyOf,timeStr,dateStr,durStr} from './timezone.js';
import {BYNAME,LOCAL,parse,setMer,resolvePlace} from './parser.js';
import {createChart,esc} from './chart.js';

const $=id=>document.getElementById(id);

/* ---------- the readout ---------- */
function whereStr(st,src,t){
  if(src.local)return'your time';
  if(st.kind)return abbrFor(src,t)||st.typed.toUpperCase();
  if(src.fixed!=null||src.tz==='UTC')return src.name;
  return'in '+src.name;
}
function readText(st){
  const src=st.source||LOCAL,w=wall(src,st.instant);
  const at=timeStr(w.h,w.mi,fmt)+' '+whereStr(st,src,st.instant)+', '+dateStr(w);
  if(st.mode==='now')return st.source?'Showing the time right now, '+src.name+' highlighted.':'Showing the time right now.';
  if(st.mode==='rel')return durStr(st.rel)+(st.rel<0?' ago: ':' from now: ')+at+'.';
  if(st.mode==='epoch')return'Read as Unix time: '+at+'.';
  return'Read as '+at+'.';
}
function dstNote(st){
  const p=st.source;
  if(!p||p.fixed!=null||!(st.kind==='s'||st.kind==='d'))return'';
  const dst=isDST(p,st.instant);
  if((st.kind==='s')!==dst)return'';
  const w=wall(p,st.instant),typed=st.typed.length<6?st.typed.toUpperCase():st.typed;
  const fixed=stdOff(p,w.y)+(st.kind==='d'?60:0);
  const nm=/time$/.test(p.name)?p.name:p.name+' time';
  return typed+' isn’t in use on '+w.d+' '+MON[w.mo]+', so it’s read as '+nm+' on that date ('+abbrFor(p,st.instant)+', '+fmtOff(w.off)+'). Type '+offToken(fixed)+' for a fixed offset.';
}

/* ---------- state ---------- */
const store={get(k,d){try{const v=localStorage.getItem(k);return v==null?d:JSON.parse(v)}catch(e){return d}},set(k,v){try{localStorage.setItem(k,JSON.stringify(v))}catch(e){}}};
const defaults=()=>DEFAULTS.map(n=>BYNAME.get(n)).filter(Boolean);
function loadCities(){
  const saved=store.get('wt.cities',null);
  if(!Array.isArray(saved))return defaults();
  return saved.map(c=>{
    if(c&&c.f!=null&&Math.abs(c.f)<=840)return fixedPlace(+c.f);
    if(!c||!c.tz||!tzOK(c.tz))return null;
    const b=BYNAME.get(c.n);
    return b&&b.tz===c.tz?b:{name:String(c.n||c.tz),tz:c.tz,lat:c.la??null,lon:c.lo??null};
  }).filter(Boolean);
}
let cities=loadCities();
const saveCities=()=>store.set('wt.cities',cities.map(c=>c.fixed!=null?{n:c.name,f:c.fixed}:{n:c.name,tz:c.tz,la:c.lat,lo:c.lon}));
let fmt=store.get('wt.fmt','12')==='24'?'24':'12';
/* chart layout, 'across' or 'down': the user's choice, else picked from the device's screen (not the window) so it never flips */
let layout=store.get('wt.layout',null);
if(layout!=='across'&&layout!=='down')layout=Math.min(screen.width,screen.height)<600?'down':'across';
let state=parse('',Date.now()),err=null;
const q=$('q'),fig=$('fig'),svg=$('plot');
const chart=createChart(fig,svg,{view:()=>({state,cities,fmt,layout}),setInstant});

/* ---------- page ---------- */
function render(){
  const st=state;
  fig.classList.toggle('stale',!!err);
  const merEl=$('mer'),noteEl=$('note');
  if(err){
    $('read').textContent='No time found in “'+err.trim()+'”. Try 4pm ist or 16:00 london.';
    merEl.hidden=true;noteEl.hidden=true;
  }else{
    $('read').textContent=readText(st);
    merEl.hidden=!st.amb;
    for(const b of merEl.children)b.setAttribute('aria-pressed',String(b.dataset.m===st.mer));
    const notes=[dstNote(st),st.ignored.length?'Ignored: '+st.ignored.join(', ')+'.':''].filter(Boolean);
    noteEl.textContent=notes.join(' ');noteEl.hidden=!notes.length;
  }
  $('clr').hidden=!q.value;$('ex').hidden=!!q.value;
  $('nl').textContent=fmt==='24'?'22:00–07:00':'10pm–7am';
  $('f12').setAttribute('aria-pressed',String(fmt==='12'));
  $('f24').setAttribute('aria-pressed',String(fmt==='24'));
  $('la').setAttribute('aria-pressed',String(layout==='across'));
  $('ld').setAttribute('aria-pressed',String(layout==='down'));
  if(!$('editp').hidden)renderEdit();
  chart.draw();
}
function update(text,save){
  const r=parse(text,Date.now());
  if(r.ok){state=r;err=null}else err=text;
  render();
  if(save)store.set('wt.q',{q:text,t:Date.now()});
}
function rebuild(){
  const st=state,src=st.source||LOCAL,w=wall(src,st.instant),n=wall(src,Date.now()),diff=w.day-n.day;
  const parts=[timeStr(w.h,w.mi,fmt)];
  if(st.source)parts.push(st.typed);
  if(diff===1)parts.push('tomorrow');else if(diff===-1)parts.push('yesterday');
  else if(diff)parts.push(w.d+' '+MON[w.mo].toLowerCase()+(w.y!==n.y?' '+w.y:''));
  st.targets.forEach((g,i)=>parts.push((i?'and ':'to ')+g.typed));
  return parts.join(' ');
}
function setInstant(t){
  state=Object.assign({},state,{instant:t,live:false,mode:'clock',amb:false,ignored:[],rel:0});
  err=null;q.value=rebuild();
  store.set('wt.q',{q:q.value,t:Date.now()});
  render();
}

/* ---------- controls ---------- */
const EX=['4am ist','16:00 pst','15 mins to 7 est','noon tokyo tomorrow','9pm london to pst','in 3 hours'];
let exI=0;
q.placeholder='Try '+EX[0];
$('ex').innerHTML='<span>Try</span>'+[0,3,4,5].map(i=>EX[i]).map(x=>'<button type="button">'+esc(x)+'</button>').join('');
$('ex').addEventListener('click',e=>{const b=e.target.closest('button');if(b){q.value=b.textContent;update(q.value,true)}});
if(!matchMedia('(prefers-reduced-motion: reduce)').matches)setInterval(()=>{if(!q.value){exI=(exI+1)%EX.length;q.placeholder='Try '+EX[exI]}},2600);
q.addEventListener('input',()=>update(q.value,true));
q.addEventListener('keydown',e=>{if(e.key==='Enter')q.blur();if(e.key==='Escape'){q.value='';update('',true)}});
let firstFocus=true;
q.addEventListener('focus',()=>{if(firstFocus&&q.value)requestAnimationFrame(()=>q.select());firstFocus=false});
$('clr').addEventListener('click',()=>{q.value='';update('',true);q.focus()});
$('mer').addEventListener('click',e=>{const b=e.target.closest('button');if(b){q.value=setMer(q.value,b.dataset.m);update(q.value,true)}});
const setFmt=f=>{fmt=f;store.set('wt.fmt',f);render()};
$('f12').addEventListener('click',()=>setFmt('12'));
$('f24').addEventListener('click',()=>setFmt('24'));
const setLayout=l=>{layout=l;store.set('wt.layout',l);render()};
$('la').addEventListener('click',()=>setLayout('across'));
$('ld').addEventListener('click',()=>setLayout('down'));
const dark=matchMedia('(prefers-color-scheme:dark)'),SUN='M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4',MOON='M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z';
let theme=store.get('wt.theme',null);if(theme!=='dark'&&theme!=='light')theme=null;
function applyTheme(){
  const cur=theme||(dark.matches?'dark':'light');
  if(theme)document.documentElement.dataset.theme=theme;else delete document.documentElement.dataset.theme;
  $('theme').setAttribute('aria-label','Switch to '+(cur==='dark'?'light':'dark')+' theme');
  $('ti').setAttribute('d',cur==='dark'?SUN:MOON);
}
$('theme').addEventListener('click',()=>{theme=(theme||(dark.matches?'dark':'light'))==='dark'?'light':'dark';store.set('wt.theme',theme);applyTheme()});
dark.addEventListener('change',applyTheme);
applyTheme();
function renderEdit(){
  $('chips').innerHTML=cities.map((c,i)=>'<button type="button" class="chip" data-i="'+i+'" aria-label="Remove '+esc(c.name)+'">'+esc(c.name)+'<span aria-hidden="true">×</span></button>').join('');
}
$('edit').addEventListener('click',()=>{
  const p=$('editp'),on=p.hidden;
  p.hidden=!on;
  $('edit').textContent=on?'Done':'Edit cities';
  $('edit').setAttribute('aria-expanded',String(on));
  $('addmsg').textContent='';
  if(on){renderEdit();$('addq').focus()}
});
$('chips').addEventListener('click',e=>{
  const b=e.target.closest('.chip');if(!b)return;
  const c=cities.splice(+b.dataset.i,1)[0];saveCities();
  $('addmsg').textContent=c?c.name+' removed.':'';
  render();
});
$('add').addEventListener('submit',e=>{
  e.preventDefault();
  const v=$('addq').value.trim(),msg=$('addmsg');
  if(!v)return;
  const p=resolvePlace(v);
  if(!p){msg.textContent='No place called “'+v+'”. Try a city, a country or a zone like cet.';return}
  if(cities.some(c=>c.name===p.name&&keyOf(c)===keyOf(p))){msg.textContent=p.name+' is already on the list.';return}
  if(cities.length>=12){msg.textContent='The list holds 12 cities. Remove one first.';return}
  cities.push(p);saveCities();$('addq').value='';msg.textContent=p.name+' added.';render();
});
$('reset').addEventListener('click',()=>{cities=defaults();saveCities();$('addmsg').textContent='Back to the default six.';render()});
setInterval(()=>{if(state.live&&!err&&!chart.dragging())update(q.value,false)},10000);
document.addEventListener('visibilitychange',()=>{if(!document.hidden&&state.live&&!err)update(q.value,false)});

const last=store.get('wt.q',null);
q.value=last&&typeof last.q==='string'&&Date.now()-last.t<6*36e5?last.q:'';
update(q.value,false);

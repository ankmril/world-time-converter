/* Time zone maths for a place: its offset, wall-clock time and daylight saving at an instant, the instant for a
   wall-clock time, its abbreviation, and the clock and date strings written from them.
   A place is {name,tz,lat,lon} for an IANA zone or {name,fixed,lat,lon} for a fixed offset in minutes. */
import {MON,WD,ABBR,CANON} from './data.js';

const pad=n=>String(n).padStart(2,'0');
const canon=tz=>CANON[tz]||tz;

/* ---------- time zone maths ---------- */
const FMT=new Map(),STD=new Map();
function tzOK(tz){try{new Intl.DateTimeFormat('en-US',{timeZone:tz});return true}catch(e){return false}}
function offsetMin(p,t){
  if(p.fixed!=null)return p.fixed;
  let f=FMT.get(p.tz);
  if(!f){f=new Intl.DateTimeFormat('en-US',{timeZone:p.tz,hourCycle:'h23',year:'numeric',month:'numeric',day:'numeric',hour:'numeric',minute:'numeric',second:'numeric'});FMT.set(p.tz,f)}
  const o={};
  for(const x of f.formatToParts(new Date(t)))o[x.type]=x.value;
  const u=Date.UTC(+o.year,+o.month-1,+o.day,+o.hour%24,+o.minute,+o.second);
  return Math.round((u-Math.floor(t/1000)*1000)/60000);
}
function wall(p,t){
  const off=offsetMin(p,t),d=new Date(t+off*60000);
  return{y:d.getUTCFullYear(),mo:d.getUTCMonth(),d:d.getUTCDate(),h:d.getUTCHours(),mi:d.getUTCMinutes(),wd:d.getUTCDay(),off,day:Math.floor((t+off*60000)/864e5)};
}
function toInstant(p,y,mo,d,h,mi){
  const g=Date.UTC(y,mo,d,h,mi);
  if(p.fixed!=null)return g-p.fixed*60000;
  const o1=offsetMin(p,g);let t=g-o1*60000;
  const o2=offsetMin(p,t);if(o2!==o1)t=g-o2*60000;
  return t;
}
function stdOff(p,y){const k=p.tz+'|'+y;if(!STD.has(k))STD.set(k,Math.min(offsetMin(p,Date.UTC(y,0,1)),offsetMin(p,Date.UTC(y,6,1))));return STD.get(k)}
function isDST(p,t){return p.fixed==null&&p.tz!=='UTC'&&offsetMin(p,t)>stdOff(p,new Date(t).getUTCFullYear())}
function abbrFor(p,t){if(p.fixed!=null||!p.tz)return'';const a=ABBR[canon(p.tz)];if(!a)return'';const s=a.split(' ');return isDST(p,t)&&s[1]?s[1]:s[0]}
function fmtOff(off){const a=Math.abs(off);return'UTC'+(off<0?'−':'+')+Math.floor(a/60)+(a%60?':'+pad(a%60):'')}
function offToken(off){const a=Math.abs(off);return'utc'+(off<0?'-':'+')+Math.floor(a/60)+(a%60?':'+pad(a%60):'')}
function fixedPlace(off){return{name:fmtOff(off),fixed:off,lat:0,lon:off/4}}
const keyOf=p=>p.fixed!=null?'f'+p.fixed:canon(p.tz);

/* ---------- clock and date strings ---------- */
/* fmt is the clock format, '12' or '24' */
const timeParts=(h,mi,fmt)=>fmt==='24'?[pad(h)+':'+pad(mi),'']:[(h%12||12)+':'+pad(mi),h<12?'am':'pm'];
const timeStr=(h,mi,fmt)=>timeParts(h,mi,fmt).join(' ').trim();
const thisYear=()=>new Date().getFullYear();
const dateStr=w=>WD[w.wd]+' '+w.d+' '+MON[w.mo]+(w.y!==thisYear()?' '+w.y:'');
function durStr(ms){
  const t=Math.round(Math.abs(ms)/6e4),h=Math.floor(t/60),m=t%60,o=[];
  if(h)o.push(h+(h===1?' hour':' hours'));
  if(m||!h)o.push(m+(m===1?' minute':' minutes'));
  return o.join(' ');
}

export {pad,canon,tzOK,wall,toInstant,stdOff,isDST,abbrFor,fmtOff,offToken,fixedPlace,keyOf,timeParts,timeStr,dateStr,durStr};

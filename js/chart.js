/* The graph: a line chart with the cities along one axis and the clock along the other, one smooth line through
   every city's local time, on a graticule with night hours (10pm–7am) hatched and midnight drawn as a firmer rule.
   Cities run across the bottom and the clock up the side; when the cities don't fit, the chart scrolls sideways.
   Also exports esc, the HTML escaper the markup is built with. */
import {MON,WD,WDL} from './data.js';
import {pad,wall,abbrFor,fmtOff,keyOf,timeParts,timeStr} from './timezone.js';
import {LOCAL} from './parser.js';

const clamp=(v,a,b)=>Math.min(b,Math.max(a,v));
const esc=s=>String(s).replace(/[&<>"']/g,c=>'&#'+c.charCodeAt(0)+';');
const r1=n=>Math.round(n*10)/10;
const COL=84;  // narrowest city column; below it the chart scrolls sideways instead

/* ---------- the graph ---------- */
/* the two faces: MONO (IBM Plex Mono) for names, zones and ticks, PIX (VT323) for the times; tw measures text in one */
const MONO='"IBM Plex Mono", ui-monospace, Menlo, monospace',PIX='VT323, ui-monospace, Menlo, monospace';
const cv=document.createElement('canvas').getContext('2d');
function tw(text,size,weight,fam){cv.font=weight+' '+size+'px '+(fam||MONO);return cv.measureText(text).width}
function fit(text,size,weight,max){
  if(tw(text,size,weight)<=max)return text;
  let s=text;
  while(s.length>1&&tw(s+'…',size,weight)>max)s=s.slice(0,-1);
  return s.trim()+'…';
}
function points(st,day,cities){
  const t=st.instant,src=st.source||LOCAL,youK=keyOf(LOCAL),seen=new Set(),out=[];
  const add=(place,role)=>{
    const w=wall(place,t),ab=abbrFor(place,t),you=!place.local&&keyOf(place)===youK;
    out.push({place,role,w,i:out.length,v:(w.day-day)*1440+w.h*60+w.mi,name:place.local?'You':place.name,zone:(ab||(place.fixed!=null?'fixed':fmtOff(w.off)))+(you?', you':'')});
  };
  add(src,'src');seen.add(keyOf(src));
  st.targets.forEach(g=>{const k=keyOf(g.place);if(!seen.has(k)){seen.add(k);add(g.place,'tgt')}});
  const rest=cities.filter(p=>!seen.has(keyOf(p)));
  if(!seen.has(youK)&&!rest.some(p=>keyOf(p)===youK))add(LOCAL,'you');
  rest.forEach(p=>add(p,'city'));
  return out.sort((a,b)=>a.v-b.v||a.i-b.i);
}
/* monotone cubic through points given as [x,y] with x increasing */
function curve(P){
  const n=P.length,o=(t,v)=>r1(t)+' '+r1(v);
  if(n<2)return'';
  const d=[],m=[];
  for(let i=0;i<n-1;i++)d.push((P[i+1][1]-P[i][1])/(P[i+1][0]-P[i][0]));
  m[0]=d[0];m[n-1]=d[n-2];
  for(let i=1;i<n-1;i++)m[i]=d[i-1]*d[i]<=0?0:(d[i-1]+d[i])/2;
  for(let i=0;i<n-1;i++){
    if(d[i]===0){m[i]=0;m[i+1]=0;continue}
    const a=m[i]/d[i],b=m[i+1]/d[i],s=a*a+b*b;
    if(s>9){const k=3/Math.sqrt(s);m[i]=k*a*d[i];m[i+1]=k*b*d[i]}
  }
  let p='M'+o(P[0][0],P[0][1]);
  for(let i=0;i<n-1;i++){const h=(P[i+1][0]-P[i][0])/3;p+=' C'+o(P[i][0]+h,P[i][1]+m[i]*h)+' '+o(P[i+1][0]-h,P[i+1][1]-m[i+1]*h)+' '+o(P[i+1][0],P[i+1][1])}
  return p;
}
function tickText(v,day,fmt){
  const mm=((v%1440)+1440)%1440;
  if(mm===0){const x=new Date((day+Math.floor(v/1440))*864e5);return WD[x.getUTCDay()]+' '+x.getUTCDate()}
  const h=Math.floor(mm/60),mi=mm%60;
  if(fmt==='24')return pad(h)+':'+pad(mi);
  if(mm===720)return'noon';
  return(h%12||12)+(mi?':'+pad(mi):'')+(h<12?' am':' pm');
}
/* Draws into svg at the width of fig, its container, and redraws when fig resizes and once the fonts load.
   view() returns the app's current {state,cities,fmt}; dragging up or down, or pressing the arrow or Page Up/Down
   keys on fig, calls setInstant(t) with the new instant. Returns draw, to redraw after the state changes, and
   dragging(), true while a drag is under way. */
function createChart(fig,svg,{view,setInstant}){
  let lay=null,frozen=null,drag=null;
  function draw(){
    const W=Math.round(fig.clientWidth);if(!W)return;
    const {state:st,cities,fmt}=view(),sw=wall(st.source||LOCAL,st.instant);
    const day=frozen?frozen.day:sw.day,pts=points(st,day,cities),n=pts.length;
    let lo,hi,step;
    if(frozen)({lo,hi,step}=frozen);
    else{
      const mn=Math.min(...pts.map(p=>p.v)),mx=Math.max(...pts.map(p=>p.v)),span=mx-mn;
      step=span>900?360:span>420?180:span>180?120:60;
      lo=Math.floor(mn/step)*step;hi=Math.ceil(mx/step)*step;
      if(hi-lo<2*step){lo-=step;hi+=step}
    }
    const ticks=[];for(let v=lo;v<=hi;v+=step)ticks.push(v);
    /* night is 10pm to 7am local; since the time axis is each city's own clock, it's one band per night for all of them */
    const nights=[];for(let d=Math.floor(lo/1440);d<=Math.ceil(hi/1440);d++){const a=Math.max(lo,d*1440-120),b=Math.min(hi,d*1440+420);if(b>a)nights.push([a,b])}
    const minor=step>=180?60:step/4,isMid=v=>((v%1440)+1440)%1440===0;
    /* square markers; the place you typed gets a ring and goes on top */
    const mark=(x,y,s)=>s?'<rect class="ring" x="'+r1(x-10)+'" y="'+r1(y-10)+'" width="20" height="20"/><rect class="dot s" x="'+r1(x-6)+'" y="'+r1(y-6)+'" width="12" height="12"/>'
      :'<rect class="dot" x="'+r1(x-4.5)+'" y="'+r1(y-4.5)+'" width="9" height="9"/>';
    /* cities across the bottom, time up the side; a column never gets narrower than COL, the chart scrolls instead */
    const T=14,B=92,L=64,R=12,slot=Math.max((W-L-R)/n,COL),pw=slot*n,CW=Math.ceil(L+pw+R),H=Math.round(clamp(W*.44,320,440)),ph=H-T-B;
    const X=i=>L+slot*(i+.5),Y=v=>T+ph*(1-(v-lo)/(hi-lo)),every=ph/(ticks.length-1)<30?2:1;
    let o='';
    nights.forEach(([a,b])=>o+='<rect class="nt" x="'+L+'" y="'+r1(Y(b))+'" width="'+pw+'" height="'+r1(Y(a)-Y(b))+'"/>');
    for(let v=lo+minor;v<hi;v+=minor)if(v%step)o+='<line class="g n" x1="'+L+'" x2="'+(L+pw)+'" y1="'+r1(Y(v))+'" y2="'+r1(Y(v))+'"/>';
    pts.forEach((p,i)=>o+='<line class="g n" x1="'+r1(X(i))+'" x2="'+r1(X(i))+'" y1="'+T+'" y2="'+(T+ph)+'"/>');
    ticks.forEach(v=>{
      const y=r1(Y(v)),mid=isMid(v);
      o+='<line class="g'+(mid?' m':'')+'" x1="'+(L-6)+'" x2="'+(L+pw)+'" y1="'+y+'" y2="'+y+'"/>';
      if(mid||((v/step)%every+every)%every===0)o+='<text class="tk'+(mid?' m':'')+'" x="'+(L-12)+'" y="'+r1(y+4)+'" text-anchor="end">'+esc(tickText(v,day,fmt))+'</text>';
    });
    o+='<rect class="fr" x="'+L+'" y="'+T+'" width="'+pw+'" height="'+ph+'"/>';
    pts.forEach((p,i)=>{
      const x=X(i),[hm,ap]=timeParts(p.w.h,p.w.mi,fmt),max=slot-8,src=p.role==='src',nm=fit(p.name,13,src?600:500,src?max-10:max);
      o+='<g class="'+p.role+'" text-anchor="middle"><text class="tm" x="'+r1(x)+'" y="'+(T+ph+34)+'">'+esc(hm)+(ap?'<tspan class="ap" dx="3">'+ap+'</tspan>':'')+'</text>';
      if(src){const w=tw(nm,13,600)+10;o+='<rect class="tag" x="'+r1(x-w/2)+'" y="'+(T+ph+43)+'" width="'+r1(w)+'" height="18"/>'}
      o+='<text class="cn" x="'+r1(x)+'" y="'+(T+ph+56)+'">'+esc(nm)+'</text>';
      o+='<text class="zn" x="'+r1(x)+'" y="'+(T+ph+76)+'">'+esc(fit(p.zone,12,400,max))+'</text></g>';
    });
    o+='<g clip-path="url(#cp)"><path class="ln" d="'+curve(pts.map((p,i)=>[X(i),Y(p.v)]))+'"/>'
      +pts.map((p,i)=>[p,i]).sort((a,b)=>(a[0].role==='src')-(b[0].role==='src')).map(([p,i])=>mark(X(i),Y(p.v),p.role==='src')).join('')+'</g>';
    o='<title>Drag up or down to change the time</title><defs><pattern id="nh" width="5" height="5" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><line class="hl" x1="1" y1="0" x2="1" y2="5"/></pattern>'
      +'<clipPath id="cp"><rect x="'+(L-11)+'" y="'+(T-11)+'" width="'+r1(pw+22)+'" height="'+(ph+22)+'"/></clipPath></defs>'+o;
    svg.setAttribute('viewBox','0 0 '+CW+' '+H);
    svg.setAttribute('height',H);
    svg.style.width=CW>W?CW+'px':'';
    svg.innerHTML=o;
    edges();
    svg.setAttribute('aria-label','Times by city: '+pts.map(p=>p.name+' '+timeStr(p.w.h,p.w.mi,fmt)+' '+WDL[p.w.wd]+' '+p.w.d+' '+MON[p.w.mo]).join('; '));
    lay={lo,hi,step,day,perPx:(hi-lo)/ph};
  }
  /* fade whichever side of a sideways-scrolling chart has more to see */
  function edges(){const r=fig.scrollWidth-fig.clientWidth,x=fig.scrollLeft;fig.classList.toggle('sl',x>2);fig.classList.toggle('sr',r-x>2)}
  fig.addEventListener('scroll',edges,{passive:true});
  const ro=new ResizeObserver(()=>draw());
  ro.observe(fig);
  /* names are cut to fit using the web fonts' widths, so redraw once they arrive */
  if(document.fonts){document.fonts.ready.then(()=>draw());document.fonts.addEventListener('loadingdone',()=>draw())}

  /* drag up or down along the time axis (sideways swipes scroll a wide chart); the scale holds still until the pointer lets go */
  svg.addEventListener('pointerdown',e=>{
    if(e.button>0||!lay)return;
    drag={id:e.pointerId,x:e.clientX,y:e.clientY,t0:view().state.instant,on:e.pointerType==='mouse',perPx:lay.perPx};
    frozen={lo:lay.lo,hi:lay.hi,step:lay.step,day:lay.day};
    try{svg.setPointerCapture(e.pointerId)}catch(_){}
    if(drag.on)e.preventDefault();
  });
  svg.addEventListener('pointermove',e=>{
    if(!drag||e.pointerId!==drag.id)return;
    const dx=e.clientX-drag.x,along=drag.y-e.clientY;
    if(!drag.on){
      if(Math.abs(along)>6&&Math.abs(along)>Math.abs(dx))drag.on=true;else return;
    }
    const mins=Math.round(along*drag.perPx/15)*15;
    if(drag.last!==mins){drag.last=mins;setInstant(drag.t0+mins*6e4)}
  });
  function endDrag(e){if(!drag||e.pointerId!==drag.id)return;drag=null;frozen=null;draw()}
  svg.addEventListener('pointerup',endDrag);
  svg.addEventListener('pointercancel',endDrag);
  fig.addEventListener('keydown',e=>{
    const big=e.shiftKey?60:15;
    const d={ArrowUp:big,ArrowRight:big,ArrowDown:-big,ArrowLeft:-big,PageUp:60,PageDown:-60}[e.key];
    if(d==null)return;
    e.preventDefault();
    setInstant(view().state.instant+d*6e4);
  });
  return{draw,dragging:()=>!!drag};
}

export {createChart,esc};

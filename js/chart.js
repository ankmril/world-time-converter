/* The graph: a line chart with the cities along one axis and the clock along the other, one smooth line through
   every city's local time, on a graticule with night hours (10pm–7am) hatched and midnight drawn as a firmer rule.
   Phones get cities down the side and the clock across the top; every bigger screen gets cities across the bottom
   and the clock up the side, scrolling sideways if they don't fit. Also exports esc, the HTML escaper. */
import {MON,WD,WDL} from './data.js';
import {pad,wall,abbrFor,fmtOff,keyOf,timeParts,timeStr} from './timezone.js';
import {LOCAL} from './parser.js';

const clamp=(v,a,b)=>Math.min(b,Math.max(a,v));
const esc=s=>String(s).replace(/[&<>"']/g,c=>'&#'+c.charCodeAt(0)+';');
const r1=n=>Math.round(n*10)/10;
const COL=84;  // narrowest city column across; below it the chart scrolls sideways instead
/* the layout goes by the device, not the window: a screen whose short side is under 600px is a phone (phones are
   ~360–480, tablets 744 and up), so resizing a window or turning a phone never flips it */
const DOWN=Math.min(screen.width,screen.height)<600;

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
/* monotone cubic through points given as [t,v] with t increasing; swap writes them back as [v,t] */
function curve(P,swap){
  const n=P.length,o=(t,v)=>swap?r1(v)+' '+r1(t):r1(t)+' '+r1(v);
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
   view() returns the app's current {state,cities,fmt}; dragging along the time axis (sideways on a phone, up or
   down elsewhere), or pressing the arrow or Page Up/Down keys on fig, calls setInstant(t) with the new instant.
   Returns draw, to redraw after the state changes, and dragging(), true while a drag is under way. */
function createChart(fig,svg,{view,setInstant}){
  let lay=null,frozen=null,drag=null;
  fig.classList.toggle('down',DOWN);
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
    const marks=xy=>pts.map((p,i)=>[p,i]).sort((a,b)=>(a[0].role==='src')-(b[0].role==='src')).map(([p,i])=>mark(...xy(p,i),p.role==='src')).join('');
    let H,o='',clip,plotLen,CW=W;
    if(DOWN){
      /* phone: cities down the side, earliest at the bottom, and time across the top, so the line climbs to the top right */
      const rowH=60,top=38,labW=Math.round(clamp(W*.38,120,180)),L=labW+16,R=14,pw=W-L-R;
      H=top+n*rowH+4;plotLen=pw;
      const X=v=>L+pw*(v-lo)/(hi-lo),Y=i=>top+rowH*(n-i-.5),every=pw/(ticks.length-1)<58?2:1,y0=top-8,y1=H-2;
      nights.forEach(([a,b])=>o+='<rect class="nt" x="'+r1(X(a))+'" y="'+y0+'" width="'+r1(X(b)-X(a))+'" height="'+(y1-y0)+'"/>');
      for(let v=lo+minor;v<hi;v+=minor)if(v%step)o+='<line class="g n" x1="'+r1(X(v))+'" x2="'+r1(X(v))+'" y1="'+y0+'" y2="'+y1+'"/>';
      pts.forEach((p,i)=>o+='<line class="g n" x1="'+L+'" x2="'+(L+pw)+'" y1="'+r1(Y(i))+'" y2="'+r1(Y(i))+'"/>');
      ticks.forEach((v,k)=>{
        const x=r1(X(v)),mid=isMid(v);
        o+='<line class="g'+(mid?' m':'')+'" x1="'+x+'" x2="'+x+'" y1="'+(y0-5)+'" y2="'+y1+'"/>';
        if(mid||((v/step)%every+every)%every===0)o+='<text class="tk'+(mid?' m':'')+'" x="'+x+'" y="18" text-anchor="'+(k===0?'start':k===ticks.length-1?'end':'middle')+'">'+esc(tickText(v,day,fmt))+'</text>';
      });
      o+='<rect class="fr" x="'+L+'" y="'+y0+'" width="'+pw+'" height="'+(y1-y0)+'"/>';
      pts.forEach((p,i)=>{
        const y=Y(i),[hm,ap]=timeParts(p.w.h,p.w.mi,fmt),src=p.role==='src',nm=fit(p.name,13,src?600:500,src?labW-10:labW);
        const room=labW-tw(hm,26,400,PIX)-(ap?3+tw(ap,18,400,PIX):0)-8;
        o+='<g class="'+p.role+'">';
        if(src)o+='<rect class="tag" x="0" y="'+r1(y-22)+'" width="'+r1(tw(nm,13,600)+10)+'" height="18"/>';
        o+='<text class="cn" x="'+(src?5:0)+'" y="'+r1(y-8)+'">'+esc(nm)+'</text>';
        o+='<text class="tm" x="0" y="'+r1(y+17)+'">'+esc(hm)+(ap?'<tspan class="ap" dx="3">'+ap+'</tspan>':'')+(room>24?'<tspan class="zn" dx="8">'+esc(fit(p.zone,12,400,room))+'</tspan>':'')+'</text></g>';
      });
      clip=[L-11,y0,pw+22,y1-y0];
      o+='<g clip-path="url(#cp)"><path class="ln" d="'+curve(pts.map((p,i)=>[Y(i),X(p.v)]).reverse(),true)+'"/>'+marks((p,i)=>[X(p.v),Y(i)])+'</g>';
    }else{
      /* laptop, tablet, TV: cities across the bottom, time up the side; a column never gets narrower than COL */
      const T=14,B=92,L=64,R=12,slot=Math.max((W-L-R)/n,COL),pw=slot*n;
      H=Math.round(clamp(W*.44,320,440));CW=Math.ceil(L+pw+R);
      const ph=H-T-B;plotLen=ph;
      const X=i=>L+slot*(i+.5),Y=v=>T+ph*(1-(v-lo)/(hi-lo)),every=ph/(ticks.length-1)<30?2:1;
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
      clip=[L-11,T-11,pw+22,ph+22];
      o+='<g clip-path="url(#cp)"><path class="ln" d="'+curve(pts.map((p,i)=>[X(i),Y(p.v)]),false)+'"/>'+marks((p,i)=>[X(i),Y(p.v)])+'</g>';
    }
    o='<title>Drag '+(DOWN?'sideways':'up or down')+' to change the time</title><defs><pattern id="nh" width="5" height="5" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><line class="hl" x1="1" y1="0" x2="1" y2="5"/></pattern>'
      +'<clipPath id="cp"><rect x="'+r1(clip[0])+'" y="'+r1(clip[1])+'" width="'+r1(clip[2])+'" height="'+r1(clip[3])+'"/></clipPath></defs>'+o;
    svg.setAttribute('viewBox','0 0 '+CW+' '+H);
    svg.setAttribute('height',H);
    svg.style.width=CW>W?CW+'px':'';
    svg.innerHTML=o;
    edges();
    svg.setAttribute('aria-label','Times by city: '+pts.map(p=>p.name+' '+timeStr(p.w.h,p.w.mi,fmt)+' '+WDL[p.w.wd]+' '+p.w.d+' '+MON[p.w.mo]).join('; '));
    lay={lo,hi,step,day,perPx:(hi-lo)/plotLen};
  }
  /* fade whichever side of a sideways-scrolling chart has more to see */
  function edges(){const r=fig.scrollWidth-fig.clientWidth,x=fig.scrollLeft;fig.classList.toggle('sl',x>2);fig.classList.toggle('sr',r-x>2)}
  fig.addEventListener('scroll',edges,{passive:true});
  const ro=new ResizeObserver(()=>draw());
  ro.observe(fig);
  /* names are cut to fit using the web fonts' widths, so redraw once they arrive */
  if(document.fonts){document.fonts.ready.then(()=>draw());document.fonts.addEventListener('loadingdone',()=>draw())}

  /* drag along the time axis (a swipe across it scrolls the page, or a wide chart); the scale holds still until the pointer lets go */
  svg.addEventListener('pointerdown',e=>{
    if(e.button>0||!lay)return;
    drag={id:e.pointerId,x:e.clientX,y:e.clientY,t0:view().state.instant,on:e.pointerType==='mouse',perPx:lay.perPx};
    frozen={lo:lay.lo,hi:lay.hi,step:lay.step,day:lay.day};
    try{svg.setPointerCapture(e.pointerId)}catch(_){}
    if(drag.on)e.preventDefault();
  });
  svg.addEventListener('pointermove',e=>{
    if(!drag||e.pointerId!==drag.id)return;
    const dx=e.clientX-drag.x,dy=drag.y-e.clientY,along=DOWN?dx:dy,across=DOWN?dy:dx;
    if(!drag.on){
      if(Math.abs(along)>6&&Math.abs(along)>Math.abs(across))drag.on=true;else return;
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

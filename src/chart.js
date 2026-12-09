/* The graph: a plain line chart with the cities along one axis and the clock along the other, one smooth line through
   every city's local time, and midnight drawn as a firmer rule. Laptop widths put the cities across the bottom; narrow
   ones put them down the side. Also exports esc, the HTML escaper the markup is built with. */
import {MON,WD,WDL} from './data.js';
import {pad,wall,abbrFor,fmtOff,keyOf,timeParts,timeStr} from './timezone.js';
import {LOCAL} from './parser.js';

const clamp=(v,a,b)=>Math.min(b,Math.max(a,v));
const esc=s=>String(s).replace(/[&<>"']/g,c=>'&#'+c.charCodeAt(0)+';');
const r1=n=>Math.round(n*10)/10;

/* ---------- the graph ---------- */
const cv=document.createElement('canvas').getContext('2d');
function fit(text,size,weight,max){
  cv.font=weight+' '+size+'px Barlow, system-ui, -apple-system, sans-serif';
  if(cv.measureText(text).width<=max)return text;
  let s=text;
  while(s.length>1&&cv.measureText(s+'…').width>max)s=s.slice(0,-1);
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
   view() returns the app's current {state,cities,fmt}; dragging along the time axis, or pressing the arrow or
   Page Up/Down keys on fig, calls setInstant(t) with the new instant. Returns draw, to redraw after the state
   changes, and dragging(), true while a drag is under way. */
function createChart(fig,svg,{view,setInstant}){
  let lay=null,frozen=null,drag=null;
  function draw(){
    const W=Math.round(fig.clientWidth);if(!W)return;
    const {state:st,cities,fmt}=view(),sw=wall(st.source||LOCAL,st.instant);
    const day=frozen?frozen.day:sw.day,pts=points(st,day,cities),n=pts.length;
    const vert=frozen?frozen.vert:(W-70)/n<100;
    let lo,hi,step;
    if(frozen)({lo,hi,step}=frozen);
    else{
      const mn=Math.min(...pts.map(p=>p.v)),mx=Math.max(...pts.map(p=>p.v)),span=mx-mn;
      step=span>900?360:span>420?180:span>180?120:60;
      lo=Math.floor(mn/step)*step;hi=Math.ceil(mx/step)*step;
      if(hi-lo<2*step){lo-=step;hi+=step}
    }
    const ticks=[];for(let v=lo;v<=hi;v+=step)ticks.push(v);
    let H,o='',clip,plotLen;
    if(vert){
      const rowH=56,top=36,labW=Math.round(clamp(W*.36,112,170)),L=labW+18,R=18,pw=W-L-R;
      H=top+n*rowH+4;plotLen=pw;
      const X=v=>L+pw*(v-lo)/(hi-lo),Y=i=>top+rowH*(i+.5),every=pw/(ticks.length-1)<52?2:1;
      ticks.forEach((v,k)=>{
        const x=r1(X(v)),mid=((v%1440)+1440)%1440===0;
        o+='<line class="g'+(mid?' m':'')+'" x1="'+x+'" x2="'+x+'" y1="'+(top-8)+'" y2="'+(H-2)+'"/>';
        if(mid||((v/step)%every+every)%every===0)o+='<text class="tk'+(mid?' m':'')+'" x="'+x+'" y="16" text-anchor="'+(k===0?'start':k===ticks.length-1?'end':'middle')+'">'+esc(tickText(v,day,fmt))+'</text>';
      });
      pts.forEach((p,i)=>{
        const y=Y(i),[hm,ap]=timeParts(p.w.h,p.w.mi,fmt),nm=fit(p.name,14,p.role==='src'?600:500,labW);
        o+='<g class="'+p.role+'"><text class="cn" x="0" y="'+r1(y-5)+'">'+esc(nm)+'</text>';
        o+='<text class="tm" x="0" y="'+r1(y+15)+'">'+esc(hm)+(ap?'<tspan class="zn" dx="3">'+ap+'</tspan>':'')+'<tspan class="zn" dx="7">'+esc(fit(p.zone,13,400,labW-60))+'</tspan></text></g>';
      });
      clip=[L-10,top-8,pw+20,n*rowH+8];
      o+='<clipPath id="cp"><rect x="'+clip[0]+'" y="'+clip[1]+'" width="'+clip[2]+'" height="'+clip[3]+'"/></clipPath><g clip-path="url(#cp)">';
      o+='<path class="ln" d="'+curve(pts.map((p,i)=>[Y(i),X(p.v)]),true)+'"/>';
      pts.forEach((p,i)=>o+='<circle class="dot'+(p.role==='src'?' s':'')+'" cx="'+r1(X(p.v))+'" cy="'+r1(Y(i))+'" r="'+(p.role==='src'?6.5:5)+'"/>');
      o+='</g>';
    }else{
      const T=18,B=86,L=62,R=10;
      H=Math.round(clamp(W*.42,300,420));
      const ph=H-T-B,pw=W-L-R,slot=pw/n;plotLen=ph;
      const X=i=>L+slot*(i+.5),Y=v=>T+ph*(1-(v-lo)/(hi-lo)),every=ph/(ticks.length-1)<30?2:1;
      ticks.forEach((v,k)=>{
        const y=r1(Y(v)),mid=((v%1440)+1440)%1440===0;
        o+='<line class="g'+(mid?' m':'')+'" x1="'+(L-4)+'" x2="'+(W-R)+'" y1="'+y+'" y2="'+y+'"/>';
        if(mid||((v/step)%every+every)%every===0)o+='<text class="tk'+(mid?' m':'')+'" x="'+(L-12)+'" y="'+r1(y+4)+'" text-anchor="end">'+esc(tickText(v,day,fmt))+'</text>';
      });
      pts.forEach((p,i)=>{
        const x=r1(X(i)),[hm,ap]=timeParts(p.w.h,p.w.mi,fmt),max=slot-8;
        o+='<g class="'+p.role+'" text-anchor="middle"><text class="tm" x="'+x+'" y="'+(T+ph+30)+'">'+esc(hm)+(ap?'<tspan class="zn" dx="3">'+ap+'</tspan>':'')+'</text>';
        o+='<text class="cn" x="'+x+'" y="'+(T+ph+51)+'">'+esc(fit(p.name,14,p.role==='src'?600:500,max))+'</text>';
        o+='<text class="zn" x="'+x+'" y="'+(T+ph+70)+'">'+esc(fit(p.zone,13,400,max))+'</text></g>';
      });
      clip=[L-4,T-10,pw+14,ph+20];
      o+='<clipPath id="cp"><rect x="'+clip[0]+'" y="'+clip[1]+'" width="'+clip[2]+'" height="'+clip[3]+'"/></clipPath><g clip-path="url(#cp)">';
      o+='<path class="ln" d="'+curve(pts.map((p,i)=>[X(i),Y(p.v)]),false)+'"/>';
      pts.forEach((p,i)=>o+='<circle class="dot'+(p.role==='src'?' s':'')+'" cx="'+r1(X(i))+'" cy="'+r1(Y(p.v))+'" r="'+(p.role==='src'?6.5:5)+'"/>');
      o+='</g>';
    }
    o='<title>'+(vert?'Drag sideways':'Drag up or down')+' to change the time</title>'+o;
    svg.setAttribute('viewBox','0 0 '+W+' '+H);
    svg.setAttribute('height',H);
    svg.innerHTML=o;
    svg.style.cursor=vert?'ew-resize':'ns-resize';
    fig.style.touchAction=vert?'pan-y':'pan-x';
    svg.setAttribute('aria-label','Times by city: '+pts.map(p=>p.name+' '+timeStr(p.w.h,p.w.mi,fmt)+' '+WDL[p.w.wd]+' '+p.w.d+' '+MON[p.w.mo]).join('; '));
    lay={vert,lo,hi,step,day,perPx:(hi-lo)/plotLen};
  }
  const ro=new ResizeObserver(()=>draw());
  ro.observe(fig);
  if(document.fonts&&document.fonts.ready)document.fonts.ready.then(()=>draw());

  /* drag along the time axis; the scale holds still until the pointer lets go */
  svg.addEventListener('pointerdown',e=>{
    if(e.button>0||!lay)return;
    drag={id:e.pointerId,x:e.clientX,y:e.clientY,t0:view().state.instant,on:e.pointerType==='mouse',vert:lay.vert,perPx:lay.perPx};
    frozen={vert:lay.vert,lo:lay.lo,hi:lay.hi,step:lay.step,day:lay.day};
    try{svg.setPointerCapture(e.pointerId)}catch(_){}
    if(drag.on)e.preventDefault();
  });
  svg.addEventListener('pointermove',e=>{
    if(!drag||e.pointerId!==drag.id)return;
    const dx=e.clientX-drag.x,dy=e.clientY-drag.y,along=drag.vert?dx:-dy;
    if(!drag.on){
      if(Math.abs(along)>6&&Math.abs(along)>(drag.vert?Math.abs(dy):Math.abs(dx)))drag.on=true;else return;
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

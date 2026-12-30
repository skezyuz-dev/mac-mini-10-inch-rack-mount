// Where the Mac and Dell should go, 6U against 9U. Numbers come from data.json, never typed here.
const CASES=['g6_delltop','g6_mactop','g9_delltop','g9_mactop','g6_mactop_idle','g9_mactop_idle'];
const RUNS=n=>[n,n+'_steep',n+'_idle'].map(k=>D.air[k].Tin);// every test of one layout
const SLOW=8,FULL=[0,0,1280,720],L=[0,0,638,720],R=[642,0,638,720];
const ROOM=66,CLOSET=2; // °F: the room, and a hand estimate for the closet with its door open
const F_=n=>Math.round(ROOM+CLOSET+1.8*Air[n].Tin)+' °F';
const orbit=(an,r,h,at,fov)=>({eye:[at[0]+r*Math.sin(an),at[1]-r*Math.cos(an),h],at,fov});
const mix=(a,b,t)=>({eye:a.eye.map((v,i)=>lerp(v,b.eye[i],t)),at:a.at.map((v,i)=>lerp(v,b.at[i],t)),fov:lerp(a.fov,b.fov,t)});
const DELLC='#bd85ff',GOOD='#8fd3ff',BAD='#ffb840';
const side=rh=>rh===400?{eye:[1700,110,240],at:[0,110,210],fov:21.5}:{eye:[1700,110,170],at:[0,110,137],fov:16.5};
const flow={room:.10,in:.95,out:.95,dell:.75,wid:1.5};
function keys(a=1){legend(28,24,'cool',"Mac's exhaust",HOT,a);cx.globalAlpha=a;cx.fillStyle=DELLC;cx.beginPath();cx.roundRect(28,76,34,8,4);cx.fill();cx.globalAlpha=1;text("Dell's exhaust",70,86,{s:19,w:500,a})}
function names(n,p,t,b){const A=Air[n],y=14;const put=(s,z,c)=>text(s,...p([-14,92,z]),{al:'center',s:17,w:600,a:fade(t,.4,b),c});put('Mac mini',A.base+20);put('Dell',A.zd+20);if(A.gear){put('switch',A.gear[1][0]+19,'#d5dde2');put('patch panel',A.gear[0][0]+19,'#d5dde2')}}
function versus(a,b,ta,tb,ca,cb,cap,sub,off){return{len:11,draw(t){[[a,L],[b,R]].forEach(([n,vp])=>{const p=rack(Air[n],side(Air[n].rh),vp,(t+off)/SLOW,flow,-14);Air[n].P=p});flush();
  [[a,L,ta,ca],[b,R,tb,cb]].forEach(([n,vp,s,c])=>{names(n,Air[n].P,t,11);const x=vp[0]+vp[2]/2+(vp===L?60:20);text(s,x,40,{al:'center',s:27,a:fade(t,.2,11)});text(F_(n),x,92,{al:'center',s:48,w:700,c,a:fade(t,.8,11)});text('air going into the Mac',x,117,{al:'center',s:18,w:400,c:'#b9c4cc',a:fade(t,.8,11)})});
  keys(fade(t,.2,11));caption(cap,fade(t,1.2,11),sub)}}}
let clock=0;
const SCENES=[
{len:6,draw(t){const A=Air.g6_mactop,p=rack(A,orbit(.62-.04*t,1000,470,[0,100,130],28),FULL,t/SLOW,{room:.25*ease(t-1),in:.9*ease(t-1.4),out:.9*ease(t-2),dell:.8*ease(t-2)});flush();
  text('Where should the Mac go?',W/2,66,{al:'center',s:42,w:700,a:fade(t,.2,6)});
  tag('Mac mini',p([60,0,A.zm+70]),[1010,190],fade(t,.6,6));tag('Dell',p([100,0,A.zd+22]),[1010,430],fade(t,.6,6));tag('Switch and patch panel',p([100,0,A.gear[1][0]+4]),[960,520],fade(t,.6,6));tag('Closet wall',[945,115],[1010,95],fade(t,.6,6));
  caption('Your gear in a closet, with 4 inches behind the rack',fade(t,1.2,6))}},
versus('g6_delltop','g6_mactop','6U, Dell on top','6U, Mac on top',BAD,GOOD,'6U rack, both computers working hard: put the Mac on top','66 °F room, plus 2 °F for the closet with its door open (a hand estimate)',6),
versus('g9_delltop','g9_mactop','9U, Dell on top','9U, Mac on top',BAD,GOOD,'9U rack, both working hard: the Mac on top wins again','Four empty units under the Mac instead of one',17),
versus('g6_mactop_idle','g9_mactop_idle','6U, Mac on top','9U, Mac on top',GOOD,GOOD,'With the Dell idling, 6U and 9U come out the same','The Mac is still working hard here',28),
{len:13,draw(t){const A=Air.g6_mactop,c=mix(side(267),{eye:[1500,130,170],at:[0,120,122],fov:15.5},ease(t/3)),p=rack(A,c,FULL,(t+39)/SLOW,{...flow,room:.12,wid:1.8,in:t<4.5?.95:.55,dell:t>8?.95:.35},-14);flush();
  names('g6_mactop',p,t,13);keys();text('6U, Mac on top',W-40,50,{al:'right',s:28});
  caption('1. Cool air comes in from the front, below the Mac',fade(t,.6,4.4));caption('2. The Mac blows its warm air out the back',fade(t,4.6,8));caption("3. The Dell's warm air leaves behind the rack",fade(t,8.2,13),'In the 9U test, its heat added under 1 °F to the air the Mac breathes')}},
{len:9,draw(t){cx.fillStyle='#0c1014';cx.fillRect(0,0,W,H);text('Air going into the Mac',W/2,100,{al:'center',s:40,w:700});text('Lowest to highest across every test of each layout',W/2,136,{al:'center',s:20,w:400,c:'#b9c4cc'});
  const X=f=>430+(f-68)*26,T=n=>ROOM+CLOSET+1.8*n;cx.globalAlpha=.35;cx.strokeStyle='#8a979f';cx.lineWidth=1;for(let f=70;f<=90;f+=5){cx.beginPath();cx.moveTo(X(f),175);cx.lineTo(X(f),455);cx.stroke()}cx.globalAlpha=1;for(let f=70;f<=90;f+=5)text(f+' °F',X(f),480,{al:'center',s:18,w:400,c:'#b9c4cc'});
  [['Dell on top, 6U','g6_delltop'],['Dell on top, 9U','g9_delltop'],['Mac on top, 6U','g6_mactop'],['Mac on top, 9U','g9_mactop']].forEach(([s,n],i)=>{const y=210+i*66,v=RUNS(n).map(T),a=Math.min(...v),b=Math.max(...v),k=ease((t-.3*i)/.9),good=n.includes('mactop'),c=good?GOOD:BAD;
   text(s,400,y+8,{al:'right',s:26,w:good?700:400});cx.fillStyle=c;cx.beginPath();cx.roundRect(X(a)-7,y-14,(X(b)-X(a))*k+14,28,8);cx.fill();text(`${a.toFixed(0)} to ${b.toFixed(0)} °F`,X(b)+18,y+8,{s:23,w:700,c,a:clamp((t-.7-.3*i)/.5)})});
  text('Three tests each: both working hard, a steeper exhaust, and an idle Dell',W/2,545,{al:'center',s:21,w:400,c:'#b9c4cc'});const ex=1.8*(D.air.g9_mactop_idle.Tin-D.air.g9_delltop_idle.Tin);if(ex>.5)text(`One exception: in the 9U with an idle Dell, the Dell on top was about ${ex.toFixed(0)} °F cooler`,W/2,578,{al:'center',s:21,w:600,a:clamp((t-2.5)/.5)});text('Computer estimates. Fan speed and exhaust angle are guesses, and nothing is measured yet.',W/2,640,{al:'center',s:20,w:400,c:'#b9c4cc'})}},
].map(s=>({...s,a:clock,b:clock+=s.len}));

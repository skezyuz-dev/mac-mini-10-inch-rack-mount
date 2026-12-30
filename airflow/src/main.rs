// Half-model (mirror plane x=0) lattice Boltzmann air + finite-volume heat, for a Mac mini in a 6U rack.
// mm, W, L/s, K above room at the interface. Lattice units inside.
use std::collections::HashMap;use std::io::Write;use std::sync::atomic::{AtomicU64,AtomicUsize,Ordering::*};
const C:[[i32;3];19]=[[0,0,0],[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1],[1,1,0],[-1,-1,0],[1,-1,0],[-1,1,0],[1,0,1],[-1,0,-1],[1,0,-1],[-1,0,1],[0,1,1],[0,-1,-1],[0,1,-1],[0,-1,1]];
const fn cf(a:usize)->[f32;19]{let mut r=[0f32;19];let mut k=0;while k<19{r[k]=C[k][a]as f32;k+=1}r}
const CX:[f32;19]=cf(0);const CY:[f32;19]=cf(1);const CZ:[f32;19]=cf(2);
const OPP:[usize;19]=[0,2,1,4,3,6,5,8,7,10,9,12,11,14,13,16,15,18,17];
const MX:[usize;19]=[0,2,1,3,4,5,6,10,9,8,7,14,13,12,11,15,16,17,18];
const fn wf()->[f32;19]{let mut r=[1./36.;19];r[0]=1./3.;let mut k=1;while k<7{r[k]=1./18.;k+=1}r}
const W:[f32;19]=wf();
struct Bar{n:usize,c:AtomicUsize,g:AtomicUsize}
impl Bar{fn wait(&self){let g=self.g.load(Acquire);if self.c.fetch_add(1,AcqRel)+1==self.n{self.c.store(0,Release);self.g.store(g+1,Release)}else{let mut k=0u32;while self.g.load(Acquire)==g{k+=1;if k<20000{std::hint::spin_loop()}else{std::thread::yield_now()}}}}}
struct P<T>(*mut T);unsafe impl<T> Send for P<T>{}unsafe impl<T> Sync for P<T>{}
impl<T> Clone for P<T>{fn clone(&self)->Self{*self}}impl<T> Copy for P<T>{}
impl<T> P<T>{fn p(self)->*mut T{self.0}}
impl<T:Copy> P<T>{#[inline(always)]unsafe fn g(self,i:usize)->T{*self.0.add(i)}#[inline(always)]unsafe fn s(self,i:usize,v:T){*self.0.add(i)=v}}
fn stl(p:&str)->Vec<[[f64;3];3]>{let b=std::fs::read(p).expect("stl");let n=u32::from_le_bytes(b[80..84].try_into().unwrap())as usize;(0..n).map(|k|{let o=84+50*k+12;let f=|j:usize|f32::from_le_bytes(b[o+4*j..o+4*j+4].try_into().unwrap())as f64;[[f(0),f(1),f(2)],[f(3),f(4),f(5)],[f(6),f(7),f(8)]]}).collect()}
fn main(){
 let mut a:HashMap<String,String>=HashMap::new();for s in std::env::args().skip(1){let (k,v)=s.split_once('=').expect("k=v");a.insert(k.into(),v.into());}
 let f=|k:&str,d:f64|a.get(k).map(|v|v.parse::<f64>().unwrap()).unwrap_or(d);let s=|k:&str|a.get(k).cloned().unwrap_or_default();
 let dx=f("dx",5.);let out=s("out");let desk=f("desk",0.)>0.;let mount=s("mount");
 let zm=f("zm",44.45);let zd=f("zd",-1.);// mount bottom, Dell bottom. negative = none
 let back=f("back",0.)>0.;// exhaust through the back of the case
 let q=f("q",3.);let pow=f("p",65.);let share=f("case",0.1);let qd=f("qd",4.);let pd=f("pd",35.);let fan=f("fan",0.);let fanz=f("fanz",zm+44.);let wall=f("wall",1e9);let down=f("down",0.)>0.;let tilt=f("tilt",32.).to_radians();let grav=f("g",9.81);let fix=f("fix",1.)as f32;
 let rh=f("rh",267.);/* rack inner height */ let gear:Vec<Vec<f64>>=s("gear").split(',').filter(|t|!t.is_empty()).map(|t|t.split(':').map(|x|x.parse().expect("gear=z:halfwidth:depth")).collect()).collect();
 let secs=f("secs",8.);let nth=f("threads",16.)as usize;let set=if mount.contains("before"){14.}else{15.};
 let base=if desk{5.}else{zm+35.};let cy=set+63.5;
 // grid: the Mac's underside lies on a cell face
 let nz_below=(base/dx-1e-9).ceil()as i64+1;let z0=base-nz_below as f64*dx;
 let (x1,y0,y1,z1)=(f("x1",200.),-f("front",150.),f("rear",400.),f("top",400.));
 let nx=(x1/dx)as usize;let ny=((y1-y0)/dx)as usize;let nz=((z1-z0)/dx)as usize;let n=nx*ny*nz;let id=|x:usize,y:usize,z:usize|x+nx*(y+ny*z);
 let px=|x:usize|(x as f64+0.5)*dx;let py=|y:usize|y0+(y as f64+0.5)*dx;let pz=|z:usize|z0+(z as f64+0.5)*dx;
 let mut ty=vec![0u8;n];// 0 air, 1 solid, 2 open edge, solids: 3 mount, 4 Mac, 5 Dell
 let sub=5usize;let s3=(sub*sub*sub)as f64;
 let inbox=|p:[f64;3],b:[f64;6]|p[0]>=b[0]&&p[0]<b[1]&&p[1]>=b[2]&&p[1]<b[3]&&p[2]>=b[4]&&p[2]<b[5];
 let frac=|x:usize,y:usize,z:usize,g:&dyn Fn([f64;3])->bool|{let mut k=0;for i in 0..sub{for j in 0..sub{for l in 0..sub{let o=|m:usize|(m as f64+0.5)/sub as f64*dx;if g([x as f64*dx+o(i),y0+y as f64*dx+o(j),z0+z as f64*dx+o(l)]){k+=1}}}}k as f64/s3};
 let mac=|p:[f64;3]|{let (x,y,z)=(p[0].abs(),(p[1]-cy).abs(),p[2]);if z>=base&&z<base+45.{if x>63.5||y>63.5{return false}let(a,b)=(x-39.5,y-39.5);!(a>0.&&b>0.&&a*a+b*b>576.)}else if z>=base-5.&&z<base{x*x+y*y<48.5*48.5}else{false}};
 // mount by ray parity along z on sub-columns
 let mut mf=vec![0u16;if mount.is_empty(){0}else{n}];
 if !mount.is_empty(){let t=stl(&mount);for y in 0..ny{if py(y)< -dx||py(y)>150.+dx{continue}for x in 0..nx{if px(x)>126.+dx{continue}for i in 0..sub{for j in 0..sub{
  let (qx,qy)=((x as f64+(i as f64+0.4937)/sub as f64)*dx,y0+(y as f64+(j as f64+0.5071)/sub as f64)*dx);let mut h=vec![];
  for v in &t{let d=|a:[f64;3],b:[f64;3]|(b[0]-a[0])*(qy-a[1])-(b[1]-a[1])*(qx-a[0]);let(e0,e1,e2)=(d(v[1],v[2]),d(v[2],v[0]),d(v[0],v[1]));if(e0>0.&&e1>0.&&e2>0.)||(e0<0.&&e1<0.&&e2<0.){let k=e0+e1+e2;h.push((e0*v[0][2]+e1*v[1][2]+e2*v[2][2])/k+zm)}}
  h.sort_by(|a,b|a.partial_cmp(b).unwrap());
  for c in h.chunks(2){if c.len()<2{continue}for z in 0..nz{for l in 0..sub{let qz=z0+(z as f64+(l as f64+0.5)/sub as f64)*dx;if qz>=c[0]&&qz<c[1]{mf[id(x,y,z)]+=1}}}}}}}}}
 let mut drag=vec![0f32;n];let kdrag=0.8*0.5*dx/7.;
 for z in 0..nz{for y in 0..ny{for x in 0..nx{let i=id(x,y,z);let p=[px(x),py(y),pz(z)];
  if x==nx-1||y==0||y==ny-1||z==nz-1{ty[i]=2}
  if p[2]<0.||p[1]>200.+wall{ty[i]=1;continue}
  if !desk{let b=|b:[f64;6]|{if p[0]+dx<b[0]||p[0]-dx>b[1]||p[1]+dx<b[2]||p[1]-dx>b[3]||p[2]+dx<b[4]||p[2]-dx>b[5]{return false}frac(x,y,z,&|p|inbox(p,b))>=0.5};
   if b([130.,135.,0.,200.,0.,rh])||b([0.,135.,0.,200.,rh,rh+5.])||b([111.,130.,7.,22.,0.,rh])||b([111.,130.,185.,200.,0.,rh]){ty[i]=1}
   for g in &gear{if b([0.,125.,0.,3.,g[0],g[0]+44.])||b([0.,g[1],3.,g[2],g[0]+4.,g[0]+40.]){ty[i]=1}}// switch, patch panel: no heat
   if zd>=0.&&b([0.,125.,0.,6.,zd,zd+44.]){ty[i]=1}
   if zd>=0.&&b([0.,91.,0.,178.,zd+4.,zd+40.]){ty[i]=5}
   if !mount.is_empty(){let zz=p[2]-zm;let slot=p[1]>0.&&p[1]<7.&&zz>4.5&&zz<28.5&&p[0]<99.;if slot{drag[i]=kdrag as f32}else if mf[i]as f64>=0.45*s3{ty[i]=3}}}
  if (p[0]<70.)&&(p[1]-cy).abs()<70.&&frac(x,y,z,&mac)>=0.5{ty[i]=4}}}}
 // air sealed inside pockets of the voxel model counts as solid
 {let mut seen=vec![false;n];let mut q=vec![id(nx-1,0,nz-1)];seen[q[0]]=true;while let Some(i)=q.pop(){let(x,y,z)=(i%nx,i/nx%ny,i/nx/ny);let mut go=|j:usize|if !seen[j]&&matches!(ty[j],0|2){seen[j]=true;q.push(j)};
  if x>0{go(i-1)}if x+1<nx{go(i+1)}if y>0{go(i-nx)}if y+1<ny{go(i+nx)}if z>0{go(i-nx*ny)}if z+1<nz{go(i+nx*ny)}}
  let mut k=0;for i in 0..n{if ty[i]==0&&!seen[i]{ty[i]=3;k+=1}}eprintln!("sealed cells {k}");}
 // openings: velocity on wall cells, scaled so that the links carry the asked flow
 let mut uw:HashMap<usize,([f32;3],u8)>=HashMap::new();// group 1 intake, 2 exhaust, 3 Dell in, 4 Dell out
 let iz=nz_below as usize;
 for y in 0..ny{for x in 0..nx{let (dxx,dy)=(px(x),py(y)-cy);let r=(dxx*dxx+dy*dy).sqrt();if r>70.{continue}
  let ex=!back&&dy>0.&&dxx.atan2(dy)<60f64.to_radians();let sg=if ex{1.}else{-1.};let (rx,ry)=(dxx/r,dy/r);let g=if ex{2}else{1};
  let v=if ex&&down{[0.,0.,-1.]}else if ex{[tilt.sin()*rx,tilt.sin()*ry,-tilt.cos()]}else{[0.53*rx,0.53*ry,-0.85]};
  let i=id(x,y,iz);let fr=frac(x,y,iz,&|p|{let r=(p[0]*p[0]+(p[1]-cy).powi(2)).sqrt();r>48.5&&r<56.5});if ty[i]==4&&fr>0.{uw.insert(i,([(sg*fr*v[0])as f32,(sg*fr*v[1])as f32,(sg*fr*v[2])as f32],g));}
  if !(ex&&down){for z in 0..iz{let i=id(x,y,z);if ty[i]==4&&r>48.5-dx{uw.insert(i,([(sg*v[0])as f32,(sg*v[1])as f32,(sg*v[2])as f32],g));}}}}}
 for z in 0..nz{for y in 1..ny-1{for x in 0..nx{let i=id(x,y,z);let p=[px(x),py(y),pz(z)];
  if back&&ty[i]==4&&p[2]>base+5.&&p[2]<base+15.&&p[0]<50.&&ty[id(x,y+1,z)]!=4{uw.insert(i,([0.,1.,0.],2));}
  if ty[i]==5{if ty[id(x,y-1,z)]!=5&&p[0]<80.{uw.insert(i,([0.,1.,0.],3));}if ty[id(x,y+1,z)]!=5&&p[0]<50.{uw.insert(i,([0.,1.,0.],4));}}}}}
 let solid=|i:usize|matches!(ty[i],1|3|4|5);
 let rho=1.18;let cp=1006.;let area_ex=if back{1000.}else if down{880.}else{3110./3.};let umax=q*1000./area_ex;let ulat=f("ulat",0.22);let dt=ulat*dx*1e-3/umax;// s
 let l=dx*1e-3;let ql=|q:f64|q*1e-3*dt/(l*l*l)/2.;
 let src=|x:usize,y:usize,z:usize,k:usize|->(Option<usize>,bool){let(sx,sy,sz)=(x as i32-C[k][0],y as i32-C[k][1],z as i32-C[k][2]);let m=sx<0;let sx=if m{0}else{sx};if sx>=nx as i32||sy<0||sy>=ny as i32||sz<0||sz>=nz as i32{(None,m)}else{(Some(id(sx as usize,sy as usize,sz as usize)),m)}};
 // mass that each air cell gets from wall links, by group
 let mut links:Vec<(usize,usize,bool,usize)>=vec![];
 for z in 0..nz{for y in 0..ny{for x in 0..nx{let i=id(x,y,z);if ty[i]!=0{continue}for k in 1..19{if let (Some(j),m)=src(x,y,z,k){if solid(j)&&uw.contains_key(&j){links.push((i,k,m,j))}}}}}}
 let lk=|k:usize,m:bool,u:[f32;3]|6.*W[k]*(CX[k]*if m{-u[0]}else{u[0]}+CY[k]*u[1]+CZ[k]*u[2]);
 let mut tot=[0f64;5];for &(_,k,m,j) in &links{let u=uw[&j];tot[u.1 as usize]+=lk(k,m,u.0)as f64}
 let want=[0.,-ql(q),ql(q),-ql(qd),ql(qd)];for v in uw.values_mut(){let s=(want[v.1 as usize]/tot[v.1 as usize]).abs()as f32;for c in v.0.iter_mut(){*c*=s}}
 let vm=uw.values().map(|v|(v.0[0].powi(2)+v.0[1].powi(2)+v.0[2].powi(2)).sqrt()).fold(0f32,f32::max);
 let mut ms:HashMap<(usize,u8),f32>=HashMap::new();for &(i,k,m,j) in &links{let u=uw[&j];*ms.entry((i,u.1)).or_insert(0.)+=lk(k,m,u.0)}
 let mut msrc:Vec<(usize,u8,f32)>=ms.into_iter().map(|(k,v)|(k.0,k.1,v)).collect();msrc.sort_by_key(|m|m.0);
 let mut sm=vec![0f32;n];for m in &msrc{sm[m.0]+=m.2}
 let mut wallv=vec![[0f32;3];n];for(j,v) in &uw{wallv[*j]=v.0}
 // case heat enters the air cells that touch the case above its underside
 let mut casef=vec![0f32;n];let mut nf=0;for z in iz..nz-1{for y in 1..ny-1{for x in 0..nx-1{let i=id(x,y,z);if ty[i]!=0{continue}let mut k=0;for j in [if x>0{i-1}else{i},i+1,i-nx,i+nx,i-nx*ny]{if ty[j]==4{k+=1}}if k>0{casef[i]=k as f32;nf+=k}}}}
 let phi=1e-3*rho*cp;// J per litre and K
 let dcase=(pow*share/2./nf as f64*dt/(rho*cp*l*l*l))as f32;for c in casef.iter_mut(){*c*=dcase}
 let dt_mac=(pow*(1.-share)/(phi*q))as f32;let dt_dell=(pd/(phi*qd))as f32;
 let nu=1.6e-5*dt/(l*l);let tau0=(0.5+3.*nu)as f32;let alpha=(2.2e-5*dt/(l*l))as f32;let gb=(grav*dt*dt/l/298.)as f32;let cs2=(f("cs",0.16).powi(2)*18.*2f64.sqrt())as f32;
 let fanu=(fan*dt/l)as f32;let isfan:Vec<bool>=(0..n).map(|i|{let(x,y,z)=(i%nx,i/nx%ny,i/nx/ny);fan>0.&&px(x)<40.&&py(y)>165.&&py(y)<180.&&(pz(z)-fanz).abs()<40.}).collect();
 let steps=(secs/dt)as usize;let nair=ty.iter().filter(|t|**t==0).count();
 eprintln!("{out}: {nx}x{ny}x{nz}={n} dt={dt:.2e} steps={steps} tau0={tau0:.5} wall speed {vm:.3} ({:.2} m/s) mac dT {dt_mac:.2} openings {:?}",vm as f64*l/dt,(1..5).map(|g|msrc.iter().filter(|m|m.1==g).count()).collect::<Vec<_>>());
 let mut slow=vec![0u8;n];for z in 0..nz{for y in 0..ny{for x in 0..nx{let i=id(x,y,z);if ty[i]!=0{continue}for k in 1..19{match src(x,y,z,k){(Some(j),m)=>if m||solid(j){slow[i]=1},_=>panic!("air cell at the grid's edge")}}}}}
 // thicker air in the last 8 cells before an open edge, so that eddies leave quietly
 let spo:Vec<f32>=(0..n).map(|i|{let(x,y,z)=(i%nx,i/nx%ny,i/nx/ny);let d=(nx-1-x).min(y).min(ny-1-y).min(nz-1-z)as f32;if d<8.{0.15*(1.-d/8.).powi(2)}else{0.}}).collect();
 let mut fa=vec![0f32;19*n];for k in 0..19{fa[k*n..(k+1)*n].fill(W[k])}let mut fb=fa.clone();
 let mut u=vec![0f32;4*n];let mut nt=vec![0f32;n];let(mut ta,mut ca)=(vec![0f32;n],vec![0f32;n]);let(mut tb,mut cb)=(ta.clone(),ca.clone());
 let mut av=vec![0f64;7*n];let off:[isize;19]=std::array::from_fn(|k|C[k][0]as isize+nx as isize*(C[k][1]as isize+ny as isize*C[k][2]as isize));
 let(pfa,pfb,pu,pnt,pta,ptb,pca,pcb,pav)=(P(fa.as_mut_ptr()),P(fb.as_mut_ptr()),P(u.as_mut_ptr()),P(nt.as_mut_ptr()),P(ta.as_mut_ptr()),P(tb.as_mut_ptr()),P(ca.as_mut_ptr()),P(cb.as_mut_ptr()),P(av.as_mut_ptr()));
 let bar=Bar{n:nth,c:AtomicUsize::new(0),g:AtomicUsize::new(0)};let outq=AtomicU64::new(0f64.to_bits());
 let mut sh=[0f32;2];let psh=P(sh.as_mut_ptr());let mut hist:Vec<[f32;4]>=vec![];let ph=P(&mut hist as *mut Vec<[f32;4]>);
 let t0=std::time::Instant::now();let avfrom=steps/2;let inv=1./(avfrom..steps).filter(|s|s%5==0).count()as f64;
 {let(spo,ty,slow,drag,isfan,wallv,casef,msrc,sm,bar,outq)=(&spo,&ty,&slow,&drag,&isfan,&wallv,&casef,&msrc,&sm,&bar,&outq);
 std::thread::scope(|sc|{for th in 0..nth{sc.spawn(move||unsafe{
  let(za,zb)=(nz*th/nth,nz*(th+1)/nth);let nxy=nx*ny;
  let(mut fo,mut fnw,mut to,mut tn,mut co,mut cn)=(pfa,pfb,pta,ptb,pca,pcb);
  for st in 0..steps{
   for z in za..zb{for y in 0..ny{for x in 0..nx{let i=x+nx*(y+ny*z);if ty[i]!=0{continue}
    let mut g=[0f32;19];
    if slow[i]==0{for k in 0..19{g[k]=fo.g(k*n+(i as isize-off[k])as usize)}}
    else{g[0]=fo.g(i);for k in 1..19{let(sx,sy,sz)=(x as i32-C[k][0],y as i32-C[k][1],z as i32-C[k][2]);let m=sx<0;let j=(if m{0}else{sx})as usize+nx*(sy as usize+ny*sz as usize);
     if matches!(ty[j],1|3|4|5){let v=wallv[j];let ux=if m{-v[0]}else{v[0]};g[k]=fo.g(OPP[k]*n+i)+6.*W[k]*(CX[k]*ux+CY[k]*v[1]+CZ[k]*v[2])}
     else if m{g[k]=fo.g(MX[k]*n+j)}else{g[k]=fo.g(k*n+j)}}}
    let(mut r,mut jx,mut jy,mut jz)=(0f32,0f32,0f32,0f32);for k in 0..19{r+=g[k];jx+=g[k]*CX[k];jy+=g[k]*CY[k];jz+=g[k]*CZ[k]}let ri=1./r;
    let mut fo3=[0f32,0.,gb*to.g(i)];
    if drag[i]>0.{let(a,b,c)=(jx*ri,jy*ri,jz*ri);let k=drag[i]*(a*a+b*b+c*c).sqrt();let k=k/(1.+0.5*k);fo3[0]-=k*a;fo3[1]-=k*b;fo3[2]-=k*c}
    if isfan[i]{fo3[1]+=0.05*(fanu-jy*ri)}
    let(ux,uy,uz)=((jx+0.5*fo3[0])*ri,(jy+0.5*fo3[1])*ri,(jz+0.5*fo3[2])*ri);let uu=1.-1.5*(ux*ux+uy*uy+uz*uz);
    let mut e=[0f32;19];let mut cu=[0f32;19];let mut d=[0f32;19];
    for k in 0..19{cu[k]=CX[k]*ux+CY[k]*uy+CZ[k]*uz;e[k]=W[k]*r*(uu+3.*cu[k]+4.5*cu[k]*cu[k]);d[k]=g[k]-e[k]}
    let mut p=[0f32;6];for k in 0..19{p[0]+=d[k]*CX[k]*CX[k];p[1]+=d[k]*CY[k]*CY[k];p[2]+=d[k]*CZ[k]*CZ[k];p[3]+=d[k]*CX[k]*CY[k];p[4]+=d[k]*CX[k]*CZ[k];p[5]+=d[k]*CY[k]*CZ[k]}
    let pn=(p[0]*p[0]+p[1]*p[1]+p[2]*p[2]+2.*(p[3]*p[3]+p[4]*p[4]+p[5]*p[5])).sqrt();let t00=tau0+spo[i];let tau=0.5*(t00+(t00*t00+cs2*pn*ri).sqrt());let om=1./tau;
    let tr=(p[0]+p[1]+p[2])/3.;let a1=(1.-om)*4.5;let a2=1.-0.5*om;let uf=ux*fo3[0]+uy*fo3[1]+uz*fo3[2];let mut o=[0f32;19];
    for k in 0..19{let qp=CX[k]*CX[k]*p[0]+CY[k]*CY[k]*p[1]+CZ[k]*CZ[k]*p[2]+2.*(CX[k]*CY[k]*p[3]+CX[k]*CZ[k]*p[4]+CY[k]*CZ[k]*p[5])-tr;
     let c_f=CX[k]*fo3[0]+CY[k]*fo3[1]+CZ[k]*fo3[2];o[k]=e[k]+W[k]*(a1*qp+a2*(3.*(c_f-uf)+9.*cu[k]*c_f))}
    for k in 0..19{fnw.s(k*n+i,o[k])}
    pu.s(i,ux*r);pu.s(n+i,uy*r);pu.s(2*n+i,uz*r);pu.s(3*n+i,r);pnt.s(i,alpha+(tau-tau0)/3./0.85)}}}
   bar.wait();
   // open edges: room pressure, neighbour's velocity, room temperature
   for z in za..zb{for y in 0..ny{let edge=y==0||y==ny-1||z==nz-1;for x in (if edge{0}else{nx-1})..nx{let i=x+nx*(y+ny*z);if ty[i]!=2{continue}
    let j=x.min(nx-2)+nx*(y.clamp(1,ny-2)+ny*z.min(nz-2));let ok=ty[j]==0;
    let lim=|v:f32|if ok{v.clamp(-0.1,0.1)}else{0.};let(a,b,c)=(lim(pu.g(j)),lim(pu.g(n+j)),lim(pu.g(2*n+j)));let uu=1.-1.5*(a*a+b*b+c*c);
    for k in 0..19{let cu=CX[k]*a+CY[k]*b+CZ[k]*c;fnw.s(k*n+i,W[k]*(uu+3.*cu+4.5*cu*cu))}
    pu.s(i,a);pu.s(n+i,b);pu.s(2*n+i,c);pu.s(3*n+i,1.)}}}
   bar.wait();
   let rec=st>=avfrom&&st%5==0;let mut oq=0f64;
   for z in za..zb{for y in 0..ny{for x in 0..nx{let i=x+nx*(y+ny*z);if ty[i]!=0{continue}
    let(t,c)=(to.g(i),co.g(i));let(mut dq,mut dc,mut dv)=(casef[i],0f32,-sm[i]);let d0=pnt.g(i);
    for ax in 0..3{let so=[1,nx,nxy][ax]as isize;for sg in [1isize,-1]{
     if ax==0&&sg<0&&x==0{continue}
     let j=(i as isize+sg*so)as usize;let tj=ty[j];if tj!=0&&tj!=2{continue}
     let v=0.5*(pu.g(ax*n+i)+pu.g(ax*n+j))*sg as f32;dv+=v;// outward
     if tj==2{if v>0.{dq-=v*t;dc-=v*c;if rec{oq+=(v*t)as f64}}continue}
     let d=0.5*(d0+pnt.g(j));
     // van Leer value at the face, going from a to b with up behind a
     let lim=|a:f32,b:f32,up:f32,ok:bool|->f32{let df=b-a;let du=a-up;if !ok||df*du<=0.{a}else{a+(1.-v.abs())*df*du/(df+du)}};
     let(from,up,other)=if v>0.{(i,if ax==0&&sg>0&&x==0{i as isize}else{i as isize-sg*so},j)}else{(j,if ax==0&&sg<0&&x==1{j as isize}else{j as isize+sg*so},i)};
     let ok=up>=0&&(up as usize)<n&&ty[up as usize]==0;let up=if ok{up as usize}else{from};
     dq-=v*lim(to.g(from),to.g(other),to.g(up),ok)-d*(to.g(j)-t);dc-=v*lim(co.g(from),co.g(other),co.g(up),ok)-d*(co.g(j)-c)}}
    tn.s(i,t+dq+fix*dv*t);cn.s(i,c+dc+fix*dv*c);
    if rec{let m=[pu.g(i),pu.g(n+i),pu.g(2*n+i),pu.g(3*n+i)-1.,t,c,t*t];for k in 0..7{let q=k*n+i;pav.s(q,pav.g(q)+m[k]as f64*inv)}}}}}
   if rec{let mut o=outq.load(Relaxed);loop{let v=f64::from_bits(o)+oq*inv;match outq.compare_exchange_weak(o,v.to_bits(),Relaxed,Relaxed){Ok(_)=>break,Err(e)=>o=e}}}
   bar.wait();
   if th==0{// openings
    let(mut m,mut mt,mut mc)=([0f32;5],[0f32;5],[0f32;5]);
    for &(i,g,v) in msrc{let g=g as usize;if g==1||g==3{m[g]-=v;mt[g]-=v*to.g(i);mc[g]-=v*co.g(i)}}
    let ti=mt[1]/m[1];let ci=mc[1]/m[1];let td=if m[3]>0.{mt[3]/m[3]}else{0.};let k=0.01;
    psh.s(0,psh.g(0)+k*(ti-psh.g(0)));psh.s(1,psh.g(1)+k*(td-psh.g(1)));
    let(te,tde)=(psh.g(0)+dt_mac,psh.g(1)+dt_dell);
    for &(i,g,v) in msrc{match g{2 if v>0.=>{tn.s(i,tn.g(i)+v*te);cn.s(i,cn.g(i)+v)},4 if v>0.=>tn.s(i,tn.g(i)+v*tde),_=>{tn.s(i,tn.g(i)+v*to.g(i));cn.s(i,cn.g(i)+v*co.g(i))}}}
    if st%50==0{(*ph.p()).push([st as f32*dt as f32,ti,ci,td])}
    if st%(steps/4)==steps/4-1{eprintln!("  t={:.1}s in {:.2}K share {:.3} dell {:.2}K  {:.0}s",st as f64*dt,ti,ci,td,t0.elapsed().as_secs_f64())}}
   bar.wait();
   std::mem::swap(&mut fo,&mut fnw);std::mem::swap(&mut to,&mut tn);std::mem::swap(&mut co,&mut cn);
  }});}});}
 let el=t0.elapsed().as_secs_f64();
 let pa=1.18*(l/dt).powi(2)/3.;// lattice density to Pa
 let mean=|g:u8,m:usize|{let(mut a,mut b)=(0.,0.);for &(i,gg,v) in &msrc{if gg==g{a+=v.abs()as f64;b+=v.abs()as f64*av[m*n+i]}}if a>0.{b/a}else{0.}};
 let hl=hist.len();let mm=|a:usize,b:usize,j:usize|hist[a..b].iter().map(|h|h[j]as f64).sum::<f64>()/(b-a)as f64;
 let cmax=(0..n).map(|i|av[5*n+i]).fold(0.,f64::max);let tmax=(0..n).map(|i|av[4*n+i]).fold(0.,f64::max);
 let qout=f64::from_bits(outq.load(Relaxed))*2.*rho*cp*l*l*l/dt;let qin=pow+if zd>=0.&&!desk{pd}else{0.};
 let vp=2.*msrc.iter().filter(|m|m.1==2).map(|m|m.2 as f64).sum::<f64>()*l*l*l/dt*1e3;
 let js=format!("{{\"case\":\"{out}\",\"dx\":{dx},\"cells\":{nair},\"steps\":{steps},\"dt\":{dt:.3e},\"secs\":{secs},\"wall_s\":{el:.0},\"mlups\":{:.0},\"flow_Ls\":{vp:.3},\"dT_exhaust\":{dt_mac:.2},\"Tin\":{:.3},\"Tin_q3\":{:.3},\"Tin_q4\":{:.3},\"share\":{:.4},\"share_q3\":{:.4},\"share_q4\":{:.4},\"Tdell_in\":{:.3},\"p_in_Pa\":{:.3},\"p_ex_Pa\":{:.3},\"pdell_in_Pa\":{:.3},\"cmax\":{cmax:.3},\"tmax\":{tmax:.2},\"heat_out_W\":{qout:.1},\"heat_in_W\":{qin:.1}}}",
  nair as f64*steps as f64/el/1e6,mm(hl/2,hl,1),mm(hl/2,hl*3/4,1),mm(hl*3/4,hl,1),mm(hl/2,hl,2),mm(hl/2,hl*3/4,2),mm(hl*3/4,hl,2),mm(hl/2,hl,3),mean(1,3)*pa,mean(2,3)*pa,mean(3,3)*pa);
 println!("{js}");if !out.is_empty(){std::fs::write(format!("{out}.json"),&js).unwrap();
  let mut o=std::io::BufWriter::new(std::fs::File::create(format!("{out}.bin")).unwrap());for v in [nx as f32,ny as f32,nz as f32,dx as f32,y0 as f32,z0 as f32,base as f32,zm as f32]{o.write_all(&v.to_le_bytes()).unwrap()}
  let vs=l/dt;for m in 0..6{let k=if m<3{vs}else if m==3{pa}else{1.};for i in 0..n{o.write_all(&((av[m*n+i]*k)as f32).to_le_bytes()).unwrap()}}o.write_all(&ty).unwrap();
  let mut h=String::from("t,Tin,share,Tdell\n");for r in &hist{h+=&format!("{:.3},{:.3},{:.4},{:.3}\n",r[0],r[1],r[2],r[3])}std::fs::write(format!("{out}.csv"),h).unwrap();}
}

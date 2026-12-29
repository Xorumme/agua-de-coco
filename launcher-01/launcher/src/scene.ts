import type { Hour, PresetId } from './types'

// The picture behind the home page, drawn as approved: 1280 x 672, the sea line at `horizon`.
// Nothing here moves by itself; the groups with a class are the ones the opening animates.
export const SCENE_WIDTH = 1280
export const SCENE_HEIGHT = 672
export const horizon: Record<PresetId, number> = { rio: 498, nordeste: 452 }

function random(): () => number {
  let seed = 7
  return () => (seed = (seed * 16807) % 2147483647) / 2147483647
}

// A palm leaf: a curved rib and leaflets on both sides.
function palma(x: number, y: number, ang: number, len: number, cor: string, luz: string, cai = .5, larg = .34): string {let o='';const n=16,p=(t: number): [number, number, number]=>{const a=ang+cai*t*t;return[x+Math.cos(ang+cai*t*.45)*len*t,y+Math.sin(ang+cai*t*.45)*len*t,a]};
 for(const l of[-1,1])for(let i=2;i<=n;i++){const t=i/n,[px,py,a]=p(t),c=len*larg*Math.sin(Math.PI*Math.min(1,t*.86+.12))+len*.03,b=a+l*(1.02-.5*t),ex=px+Math.cos(b)*c,ey=py+Math.sin(b)*c+c*.12,mx=(px+ex)/2,my=(py+ey)/2,w=len*.034,nx=-Math.sin(b)*w,ny=Math.cos(b)*w;o+=`<path fill="${l<0?luz:cor}" d="M${px} ${py}Q${mx+nx} ${my+ny} ${ex} ${ey}Q${mx-nx} ${my-ny} ${px} ${py}"/>`}
 const[a1,b1]=p(.5),[a2,b2]=p(1);return o+`<path d="M${x} ${y}Q${a1} ${b1} ${a2} ${b2}" fill="none" stroke="${luz}" stroke-width="${len*.012}" stroke-linecap="round"/>`}

function rio(N: boolean): string {
const R = random()
const C=N?{c1:'#0d1033',c2:'#33235f',c3:'#a8447a',sol:'#fdf0d2',m1:'#8a3d74',m2:'#332a63',m3:'#0e1a3d',luz:'#ffdcc0',longe:'#4a2a63',p1:'#54295f',p2:'#26153f',pl:'#7b3a72',tr:'#0a0d26',fo:'#1a0e2e',fo2:'#33204d',fio:'#d9b6c8',jan:'#ffd98a'}
:{c1:'#ffb35c',c2:'#ff8a5e',c3:'#f0607a',sol:'#fff0b8',m1:'#e2667c',m2:'#7a4a80',m3:'#1c4468',luz:'#ffd98a',longe:'#d9607c',p1:'#a0476f',p2:'#5d2a5c',pl:'#c0587a',tr:'#2a1030',fo:'#2a1030',fo2:'#43184a',fio:'#3a1430',jan:'#ffd98a'};
const SX=742,SY=N?330:420,SR=N?48:92;
let br='';for(let i=0;i<13;i++){const y=510+i*11,w=(N?150:240)*(1-i/18)+R()*44;br+=`<rect x="${SX-w/2+(R()-.5)*40}" y="${y}" width="${w}" height="3" rx="1.500" fill="${C.luz}" opacity="${.85-i*.055}"/>`}
// noite: poucas estrelas e as luzes da orla
let es='';if(N){for(let i=0;i<60;i++){const x=R()*1280,y=16+R()*270;if((x<860&&y<84)||(x<560&&y>180)||x>1130&&y<50)continue;es+=`<circle cx="${x}" cy="${y}" r="${.8+R()*.9}" fill="#fff" opacity="${.3+R()*.5}"/>`}}
let orla='';if(N){for(let i=0;i<46;i++){const x=6+i*14.500+R()*9;orla+=`<rect x="${x}" y="${491-R()*13*(x<560?1:.3)}" width="2.600" height="2.600" rx="1" fill="${R()<.75?'#ffd98a':'#ff9fb0'}" opacity="${.6+R()*.4}"/>`}for(let i=0;i<9;i++)orla+=`<rect x="${800+i*17+R()*6}" y="${491-R()*7}" width="2.600" height="2.600" rx="1" fill="#ffd98a" opacity=".85"/>`}
return `<defs><linearGradient id=scene-c x2=0 y2=1><stop offset=0 stop-color="${C.c1}"/><stop offset=.55 stop-color="${C.c2}"/><stop offset=1 stop-color="${C.c3}"/></linearGradient><linearGradient id=scene-m x2=0 y2=1><stop offset=0 stop-color="${C.m1}"/><stop offset=.5 stop-color="${C.m2}"/><stop offset=1 stop-color="${C.m3}"/></linearGradient><linearGradient id=scene-p x2=1><stop offset=0 stop-color="${C.p1}"/><stop offset=1 stop-color="${C.p2}"/></linearGradient></defs>
<rect width=1280 height=500 fill="url(#scene-c)"/>${es}<circle class=sun cx=${SX} cy=${SY} r=${SR} fill="${C.sol}"/>
<path transform="translate(0 175) scale(1 .650)" d="M0 470C70 452 110 420 170 424C240 430 270 452 340 458C420 464 470 440 540 452C600 462 640 490 720 500H0Z" fill="${C.longe}"/>
<path d="M760 500C790 470 812 448 850 442C880 438 896 452 908 440C922 420 926 330 952 262C966 226 990 206 1014 208C1044 212 1060 244 1074 296C1090 354 1100 424 1128 452C1160 470 1230 470 1280 480V500Z" fill="url(#scene-p)"/><path d="M908 440C922 420 926 330 952 262C966 226 990 206 1014 208C990 226 978 262 970 316C962 376 960 440 940 500L850 500C880 470 896 452 908 440Z" fill="${C.pl}"/>${orla}
<path d="M842 443L1010 210" stroke="${C.fio}" stroke-width=1.500 /><g class=car><g transform="translate(917 339) rotate(-4)"><path d="M0 -1V7" stroke="${C.fio}" stroke-width=2 /><rect x=-15 y=6 width=30 height=15 rx=5.500 fill="${N?'#e9d3dc':'#3a1430'}"/><path d="M-10 10h8v5h-8zM2 10h8v5H2z" fill="${N?'#ff9d3d':C.jan}"/></g></g>
<rect y=498 width=1280 height=302 fill="url(#scene-m)"/><g class=glow>${br}</g>
<g class=boat><g transform="translate(548 566)"><path d="M-6 0V-74C18-58 34-34 38-8H-6Z" fill="${N?'#f0dfe0':'#3a1430'}"/><path d="M-11-6V-52C-22-38-28-22-30-8Z" fill="${N?'#c9aebf':'#5d2a4e'}"/><path d="M-8 0V-80" stroke="${C.tr}" stroke-width=2.500 /><path d="M-40 0H46L34 14H-28Z" fill="${C.tr}"/><path d="M-34 21H38" stroke="${C.luz}" stroke-width=2.500 stroke-linecap=round opacity=.5 /></g></g>
<path d="M980 676C1070 634 1180 626 1290 634V800H980Z" fill="${C.tr}"/><path d="M1212 660C1222 570 1214 492 1186 424L1198 420C1236 490 1246 570 1240 660Z" fill="${C.tr}"/>
<g class=palm>${[[-2.900,.5],[-2.350,.7],[-1.700,.9],[-1.050,.9],[-.450,.8],[.1,.9],[2.900,-.9]].map(([a,c])=>palma(1192,424,a,128,C.fo,C.fo2,a<-1.600?-c:c,.3)).join('')}<circle cx=1186 cy=434 r=9 fill="#5d8a1c"/><circle cx=1200 cy=437 r=9 fill="#78a828"/></g>`
}

function nordeste(N: boolean): string {
const R = random()
const C=N?{ceu1:'#0b2a3c',ceu2:'#1f5a68',sol:'#f7efcf',mar1:'#23767e',mar2:'#0b2f3f',luz:'#f7efcf',f1:'#6b3a3a',f2:'#8a4b42',f3:'#4d2b33',mato:'#1d4a3a',mato2:'#28604a',areia:'#8c7763',areia2:'#6f5e54',vela:'#f4ead2',vela2:'#cfc4ae',faixa:'#d8573a',casco:'#3a2420',casco2:'#5a3a2c',tr:'#33201f',pv:'#17443a',pl:'#23604c'}
:{ceu1:'#ffd9a0',ceu2:'#ffb08a',sol:'#fff4d2',mar1:'#4fb7b1',mar2:'#187c86',luz:'#fff4d2',f1:'#d9683f',f2:'#ee8a55',f3:'#b34c33',mato:'#3f8a4a',mato2:'#59a656',areia:'#ffe3b3',areia2:'#f0c78d',vela:'#fffaf0',vela2:'#f1dfc4',faixa:'#e2472f',casco:'#5b3222',casco2:'#8a5233',tr:'#6d4430',pv:'#25703f',pl:'#3c9150'};
let estrelas='';if(N){for(let i=0;i<50;i++){const x=R()*1280,y=16+R()*230;if((x<860&&y<84)||(x<470&&y>170)||(x>420&&x<570&&y>200)||(x>1130&&y<50))continue;estrelas+=`<circle cx="${x}" cy="${y}" r="${.8+R()*.9}" fill="#fff" opacity="${.3+R()*.5}"/>`}}
let br='';for(let i=0;i<9;i++){const y=463+i*11,w=170-i*13+R()*30;br+=`<rect x="${(N?492:520)-w/2+(R()-.5)*26}" y="${y}" width="${w}" height="3" rx="1.500" fill="${C.luz}" opacity="${.8-i*.075}"/>`}
const jang=`<g transform="translate(566 552) scale(.900)"><path d="M-66 24Q60 48 196 16L186 40Q60 66-52 42Z" fill="${C.casco}"/><path d="M-66 24Q60 48 196 16L194 23Q60 54-62 31Z" fill="${C.casco2}"/><path d="M8 32C6-60 22-160 62-244" stroke="${C.casco}" stroke-width="5" fill="none" stroke-linecap="round"/><path d="M62-244C16-150 8-70 10 10Q90 14 176-18C150-110 112-190 62-244Z" fill="${C.vela}"/><path d="M62-244C112-190 150-110 176-18Q160-12 144-8C124-104 98-184 62-244Z" fill="${C.vela2}"/><path d="M9-38Q92-34 166-54L176-18Q90 14 10 10Z" fill="${C.faixa}"/><path d="M-50 54Q60 74 190 48" stroke="${C.luz}" stroke-width="3" opacity=".55" fill="none" stroke-linecap="round"/></g>`;
const est=(x:number,y:number,r:number,c:string)=>{let d='';for(let i=0;i<16;i++){const a=i*Math.PI/8-Math.PI/2,q=i%2?r*.42:r;d+=(i?'L':'M')+(x+Math.cos(a)*q).toFixed(1)+' '+(y+Math.sin(a)*q).toFixed(1)}return `<path d="${d}Z" fill="${c}"/>`};
const HM=N?{p:'#8a5638',p2:'#6f432d',co:'#8a5a34',co2:'#6a4227',co3:'#a87345',cam:'#d9d0ba',cam2:'#b3aa98',ln:'#c94a34',ou:'#f0c766',es:'#1b1212',sf:'#a8322c',sf2:'#7d2424',mar:'#efe6d0',fo:'#d8a24a'}:{p:'#b0703f',p2:'#935731',co:'#a8672f',co2:'#814a20',co3:'#c98645',cam:'#fffaf0',cam2:'#e6d6bd',ln:'#e2472f',ou:'#ffd873',es:'#2c1712',sf:'#c5302a',sf2:'#96221f',mar:'#fffaf0',fo:'#f0b04c'};
const cur=(y:number)=>`C-60 ${y} 60 ${y} 104-46`, volta=(y:number)=>`C60 ${y}-60 ${y}-104-46`;
const listras=N?['#b5402f','#d9cfb8','#c9973f','#d9cfb8','#2a7078','#d9cfb8','#b5402f']:['#e2472f','#fff6e3','#f7b733','#fff6e3','#1f8f96','#fff6e3','#e2472f'];
let pano='';listras.forEach((c,i)=>{const y=(k:number)=>10+k*94/7;pano+=`<path d="M-104-46${cur(y(i))}${volta(y(i+1))}Z" fill="${c}"/>`});
let renda='';for(let i=1;i<20;i++){const t=i/20,u=1-t,x=-104*u*u*u-180*u*u*t+180*u*t*t+104*t*t*t,y=-46*(u*u*u+t*t*t)+30*u*t;renda+=`<path d="M${x-6.500} ${y}a6.500 8 0 0 0 13 0Z" fill="${HM.cam}"/><path d="M${x} ${y+7}v9" stroke="${HM.cam}" stroke-width="2.200" stroke-linecap="round"/>`}
const cordas=(k:number)=>[0,1,2,3].map(i=>`<path d="M${k*132}-72L${k*(104-i*3)} ${-46+i*4}" stroke="${HM.cam2}" stroke-width="1.800"/>`).join('');
const perna=N?'#8f8468':'#cdb88c', perna2=N?'#776d56':'#b39c70';
const homem=`<g transform="translate(1055 540) scale(1.250)" stroke-linejoin="round" stroke-linecap="round">
<path d="M-104-46C-60-30 60-30 104-46${volta(20)}Z" fill="${listras[0]}" opacity=".75"/>${cordas(-1)}${cordas(1)}<path d="M-137.500-76L-119-73M-137-71L-118.500-68M137.500-76L119-73M137-71L118.500-68" stroke="${HM.cam2}" stroke-width="3"/>
<path d="M20-6L56-50L82-20" fill="none" stroke="${perna2}" stroke-width="19"/>
<path d="M-36-18L22-2" fill="none" stroke="${HM.cam}" stroke-width="40"/><path d="M-30-26L18-12" fill="none" stroke="${HM.co}" stroke-width="22"/>
<path d="M-52-30l8 12" stroke="${HM.p2}" stroke-width="16"/><path d="M-60-24Q-46-12-28-24L-30-12Q-46-2-60-12Z" fill="${HM.ln}"/>
<g transform="translate(-54 -54) rotate(-9) scale(.560)"><ellipse cx=-28 cy=2 rx=6 ry=9 fill="${HM.p2}"/><ellipse cx=28 cy=2 rx=6 ry=9 fill="${HM.p2}"/>
<path d="M-28-18V6C-28 26-14 38 0 38C14 38 28 26 28 6V-18Z" fill="${HM.p}"/><path d="M12-18C18 8 14 28 0 38C14 38 28 26 28 6V-18Z" fill="${HM.p2}" opacity=.55 />
<path d="M-18-5q6-6 12 0M6-5q6-6 12 0" stroke="${HM.es}" stroke-width=2.800 fill=none stroke-linecap=round /><path d="M-1 0C-6 8-6 11 1 11" stroke="${HM.p2}" stroke-width=2.600 fill=none stroke-linecap=round />
<path d="M-11 20Q0 31 11 20Z" fill="${HM.mar}"/><path d="M-17 21C-13 12-5 12 0 15C5 12 13 12 17 21C9 18 5 20 0 19C-5 20-9 18-17 21Z" fill="${HM.es}"/>
<path d="M-72-8C-70-54-38-86 0-86C38-86 70-54 72-8C76-10 80-12 82-16C80-2 66 0 54-6C36-17 18-21 0-21C-18-21-36-17-54-6C-66 0-80-2-82-16C-80-12-76-10-72-8Z" fill="${HM.co}"/><path d="M0-86C38-86 70-54 72-8C76-10 80-12 82-16C80-2 66 0 54-6C48-10 42-13 36-15C40-46 28-72 0-86Z" fill="${HM.co2}"/>
<path d="M-62-16C-56-52-32-76 0-76C32-76 56-52 62-16" fill=none stroke="${HM.co3}" stroke-width=3 stroke-dasharray="6 4"/>
${est(0,-52,16,HM.ou)}${est(-35,-38,10.500,HM.ou)}${est(35,-38,10.500,HM.ou)}${[-48,-32,-16,0,16,32,48].map(x=>`<circle cx=${x} cy=${-27+x*x*.0066} r=2.800 fill="${HM.ou}"/>`).join('')}</g>
${pano}${renda}
<path d="M14-6Q32 4 33 26L35 62" fill="none" stroke="${perna}" stroke-width="19"/><path d="M35 68v8" stroke="${HM.p}" stroke-width="11"/><path d="M34 80h15" stroke="${HM.p}" stroke-width="9"/><path d="M31 86h21" stroke="${HM.co2}" stroke-width="4"/>
<path d="M-22-20L8-14L4-34" fill="none" stroke="${HM.cam2}" stroke-width="13"/>
<g transform="translate(-2 -46) rotate(-38)"><path d="M0-10L-20-43" stroke="${HM.fo}" stroke-width="3.200"/><circle r="15" fill="#6a9f22"/><path d="M15 0A15 15 0 0 1-6 13.700Q9 9 15 0Z" fill="#4f7d18"/><path d="M-10.500-10.700A15 15 0 0 1 10.500-10.700Q0-3-10.500-10.700Z" fill="#fff6e3"/><path d="M0-10L-20-43" stroke="${HM.fo}" stroke-width="3.200"/></g><path d="M-9-40q8-3 14 0M-8-34q7-2 12 1" stroke="${HM.p}" stroke-width="6" fill="none"/></g>`;
const cq=(x:number,k:number,fr:number[][])=>`<ellipse cx="${x+k*4}" cy="662" rx="40" ry="7" fill="${C.areia2}"/><path d="M${x-15} 664C${x-13+k*6} 560 ${x-13-k*2} 430 ${x-7-k*27} 322L${x+7-k*27} 320C${x+11-k*2} 430 ${x+13+k*6} 560 ${x+15} 664Z" fill="${C.tr}"/>${fr.map(([a,c])=>palma(x-k*27,321,a,152,C.pv,C.pl,c,.3)).join('')}<circle cx="${x-k*27-8}" cy="333" r="10" fill="#6a9f22"/><circle cx="${x-k*27+9}" cy="335" r="10" fill="#8cc63a"/>`;
const folhas=[[-2.850,-.6],[-2.300,-.8],[-1.700,-.8],[-1.150,.8],[-.600,.8],[-.100,.7]];
return `<defs><linearGradient id=scene-c x2=0 y2=1><stop offset=0 stop-color="${C.ceu1}"/><stop offset=1 stop-color="${C.ceu2}"/></linearGradient><linearGradient id=scene-m x2=0 y2=1><stop offset=0 stop-color="${C.mar1}"/><stop offset=1 stop-color="${C.mar2}"/></linearGradient></defs>
<rect width=1280 height=460 fill="url(#scene-c)"/>${estrelas}<circle class=sun cx=${N?492:520} cy=${N?268:404} r=${N?44:70} fill="${C.sol}"/><rect y=452 width=1280 height=230 fill="url(#scene-m)"/><g class=glow>${br}</g>
<path d="M862 462C876 430 880 380 904 352C950 338 1000 344 1040 318C1100 296 1180 300 1280 282V484H868Z" fill="${C.f1}"/>
<path d="M904 352C950 338 1000 344 1040 318L1026 470L884 480C878 440 884 390 904 352Z" fill="${C.f2}"/><path d="M1096 303C1086 360 1104 420 1080 500L1132 510C1150 430 1130 360 1150 299ZM1210 294C1204 370 1220 430 1206 510H1280V282Z" fill="${C.f3}" opacity=".55"/><path d="M880 420Q960 404 1034 412T1280 392" stroke="${C.f3}" stroke-width=3 fill=none opacity=.45 />
<path d="M898 356C912 336 940 340 956 330C990 326 1010 316 1036 302C1090 280 1180 284 1280 262V292C1180 310 1100 306 1044 328C1000 352 950 346 898 356Z" fill="${C.mato}"/><path d="M956 330C990 326 1010 316 1036 302C1090 280 1180 284 1280 262V274C1180 296 1096 290 1040 312C1012 326 990 334 956 330Z" fill="${C.mato2}"/>
<path d="M770 486C900 462 1080 486 1280 470V700H838C850 620 840 536 770 486Z" fill="${C.areia}"/><path d="M770 486C840 536 850 620 838 700H868C880 620 860 530 770 486Z" fill="${C.areia2}"/>
<g class=boat>${jang}</g>
<g transform="translate(1078 652) scale(.700) translate(-1055 -660)"><ellipse cx=1060 cy=660 rx=120 ry=9 fill="${C.areia2}"/>${cq(893,1,folhas)}${cq(1217,-1,folhas)}<g class=hammock>${homem}</g></g>`
}

const drawn = new Map<string, string>()

export function scene(theme: PresetId, hour: Hour): string {
  const key = theme + hour
  let svg = drawn.get(key)
  if (!svg) {
    svg = `<svg viewBox="0 0 ${SCENE_WIDTH} ${SCENE_HEIGHT}" preserveAspectRatio="xMaxYMax slice" aria-hidden="true">${(theme === 'rio' ? rio : nordeste)(hour === 'night')}</svg>`
    drawn.set(key, svg)
  }
  return svg
}

# The two achievement sounds, ours: electric piano for the common ones, guitar for the rare.
# python make.py <folder>  ->  unlock.wav, unlock-rare.wav (kept in crates/larp-hle/src/achievements)
import sys,math,random,array,wave
R=44100; TAU=math.tau; out=sys.argv[1]
def f(m): return 440*2**((m-69)/12)
class Mix:
    def __init__(s,d): s.n=int(d*R); s.l=[0.0]*s.n; s.r=[0.0]*s.n
    def add(s,t0,d,fn,pan=0.0,g=1.0):
        a=int(t0*R); gl=g*math.cos((pan+1)*math.pi/4); gr=g*math.sin((pan+1)*math.pi/4)
        for i in range(min(int(d*R),s.n-a)):
            x=fn(i/R); s.l[a+i]+=x*gl; s.r[a+i]+=x*gr
def sino(m,dec=4.0,br=1.0):   # sino FM: ataque brilhante que amacia
    w=TAU*f(m)
    return lambda t:min(t/.002,1)*math.exp(-dec*t)*(math.sin(w*t+br*1.6*math.exp(-9*t)*math.sin(w*3.5*t))+.35*math.exp(-3*t)*math.sin(2*w*t))
def baque(m=36,dec=7.0):      # impacto grave
    return lambda t:min(t/.002,1)*math.exp(-dec*t)*math.sin(TAU*(f(m)*t+3.2*(1-math.exp(-28*t))/1.0*.35))
def chiado(dec,semente):
    g=random.Random(semente); p=[0.0]
    def fn(t):
        x=g.uniform(-1,1); y=x-p[0]; p[0]=x; return y*.5*math.exp(-dec*t)
    return fn
def eco(x,semente,tam=.80):
    ds=[int(v*(1+.012*semente)) for v in (1557,1617,1491,1422,1277,1356)]; y=[0.0]*len(x)
    for d in ds:
        b=[0.0]*d; k=0; lp=0.0
        for i,v in enumerate(x):
            o=b[k]; lp=o*.72+lp*.28; b[k]=v+lp*tam; k=(k+1)%d; y[i]+=o
    for d in (225+semente*9,556+semente*7):
        b=[0.0]*d; k=0
        for i,v in enumerate(y):
            o=b[k]; b[k]=v+o*.5; k=(k+1)%d; y[i]=o-v
    return [v/6 for v in y]
def fim(m,nome,rms,molhado=.30):
    m.l,m.r=[[a+molhado*b for a,b in zip(c,eco(c,k))] for k,c in enumerate((m.l,m.r))]
    n=m.n; fo=int(.25*R)
    for c in (m.l,m.r):
        for i in range(fo): c[n-1-i]*=i/fo
    jan=int(.4*R); q=[a*a+b*b for a,b in zip(m.l,m.r)]; s=sum(q[:jan]); mx=s
    for i in range(jan,n): s+=q[i]-q[i-jan]; mx=max(mx,s)
    g=rms/math.sqrt(mx/jan/2); lim=lambda v:math.tanh(v*1.05)*.93
    b=array.array('h')
    for a,c in zip(m.l,m.r): b.append(int(lim(a*g)*32767)); b.append(int(lim(c*g)*32767))
    w=wave.open(f'{out}/{nome}.wav','wb'); w.setparams((2,2,R,0,'NONE','')); w.writeframes(b.tobytes()); w.close()
    print(nome,f'{n/R:.1f}s pico {max(map(abs,b))/32767:.2f}'); return b

def corda(m,d,semente,sat=0.0,brilho=.5):   # corda dedilhada (Karplus-Strong), com distorcao opcional
    g=random.Random(semente); n=int(R/f(m)); b=[g.uniform(-1,1) for _ in range(n)]
    for _ in range(2): b=[(b[i]+b[i-1])/2 for i in range(n)]
    y=[0.0]*(int(d*R)+2); k=0
    for i in range(len(y)):
        v=b[k]; j=(k+1)%n; y[i]=v; b[k]=(brilho*v+(1-brilho)*b[j])*.9985; k=j
    return (lambda t:y[int(t*R)]*2) if not sat else (lambda t:math.tanh(y[int(t*R)]*sat))
def guitarra(ms,d,semente,sat=14):      # acorde inteiro na mesma distorcao, com caixa que abafa o chiado
    cs=[corda(x,d,semente+i,0,.52) for i,x in enumerate(ms)]; e=[0.0,0.0,0.0]
    def fn(t):
        x=math.tanh(sat*sum(c(t) for c in cs)); e[0]+=.34*(x-e[0]); e[1]+=.34*(e[0]-e[1]); e[2]+=.012*(e[1]-e[2])
        return (e[1]-e[2])*min((d-t)/.35,1)
    return fn
def caixa80(semente):                  # caixa dos anos 80: eco que corta de repente
    c=chiado(1.5,semente)
    return lambda t:(c(t)*1.1+math.exp(-22*t)*math.sin(TAU*190*t))*(1 if t<.17 else max(0,1-(t-.17)/.025))
def serra(m,d,corte=5,glide=0.0):
    def fn(t):
        q=f(m)*(2**(-glide*math.exp(-26*t))); n=max(1,int(corte*(.35+math.exp(-4*t)))); n=min(n,int(9000/q)+1)
        return min(t/.004,1)*min((d-t)/.05,1)*sum(math.sin(TAU*q*r*k*t)/k for r in (.996,1.004) for k in range(1,n+1))*.5
    return fn
def tecla(m,dec=3.2,forca=1.0):       # piano eletrico: corpo de lamina, sino no ataque e tremolo
    w=TAU*f(m)
    return lambda t:min(t/.003,1)*math.exp(-dec*t)*(1+.18*math.sin(TAU*5.2*t))*(math.sin(w*t+forca*1.5*math.exp(-5*t)*math.sin(w*t))+.30*math.exp(-14*t)*math.sin(14*w*t if m<64 else 7*w*t)+.16*math.sin(2*w*t))
def solo(notas,d,semente,sat=16):     # guitarra solo: notas ligadas, com puxada e vibrato, na mesma distorcao
    ph=[0.0]; e=[0.0,0.0,0.0]
    def alt(t):
        k=0
        for i,(q,m,b) in enumerate(notas):
            if t>=q: k=i
        q,m,b=notas[k]; x=t-q; v=.28*math.sin(TAU*5.6*x)*min(max(x-.22,0)/.25,1)
        return m-b*math.exp(-x*16)+v, x
    def fn(t):
        m,x=alt(t); ph[0]+=f(m)/R; p=ph[0]*TAU
        s=sum(math.sin(k*p)/k*(1+.5*math.cos(k*.9)) for k in range(1,9))*(.55+.45*math.exp(-3*x))*min(x/.004+.35,1)
        y=math.tanh(s*sat*.12); e[0]+=.42*(y-e[0]); e[1]+=.42*(e[0]-e[1]); e[2]+=.02*(e[1]-e[2])
        return (e[1]-e[2])*min(t/.004,1)*min((d-t)/.6,1)
    return fn
def I(rara):   # clima da trilha: teclado (comum, 124 bpm, mi bemol e si bemol) e guitarra (rara, 126 bpm, do sustenido menor)
    if not rara:
        s=60/124/4; m=Mix(2.5)
        for t,ac,dec,g in ((0,(58,63,67,70),9,.8),(1.5,(58,63,67,70),12,.55),(3,(58,62,65,70),9,.8),(6,(58,62,65,70,77),2.0,1.0)):
            for i,x in enumerate(ac): m.add(t*s,1.7,tecla(x,dec),(-.5,.5,-.2,.2,0)[i],.30*g)
        for t,x in ((0,39),(3,34),(6,34)): m.add(t*s,.9 if t==6 else .3,serra(x,.9 if t==6 else .3,4),0,.40)
        for t in (0,6): m.add(t*s,.5,baque(38,10),0,.75)
        for t in (2,4,5): m.add(t*s,.06,chiado(60,int(t)+40),.4,.18)
        m.add(3*s,.25,caixa80(41),0,.30)
        for i,(t,x) in enumerate(((6,82),(6.5,86),(7,89))): m.add(t*s,1.4,sino(x,3.4),(-.4,.4)[i%2],.16)
        return m
    s=60/126/4; m=Mix(4.4); d=m.n/R
    for t,ac,l in ((0,(49,56,61),.36),(3,(45,52,57),.36),(6,(47,54,59),.24),(8,(49,56,61,64),d-8*s)):
        for p in (-.85,.85): m.add(t*s,l,guitarra(ac,l,int(t)*9+int(p*4)+30,10),p,.40)
        m.add(t*s,.6,baque(37,8),0,.85); m.add(t*s,l,serra(ac[0]-12,l,4),0,.20)
    m.add(4*s,.25,caixa80(51),0,.40); m.add(7*s,.2,caixa80(52),0,.30); m.add(8*s,1.8,chiado(2.3,53),.2,.20); m.add(8*s,.3,caixa80(54),0,.45)
    ns=[(0,68,0),(1.5,71,0),(3,73,2),(4.5,76,0),(5.5,75,0),(6,78,2),(7,80,0),(8,85,2)]
    m.add(0,d-.1,solo([(t*s,x,b) for t,x,b in ns],d-.1,1),.05,.62)
    m.add(3*s*.98,d-.1-3*s,solo([(max(t*s,0),x,b) for t,x,b in ns],d-.1-3*s,2),-.6,.10)
    return m
fim(I(False),'unlock',.17)
fim(I(True),'unlock-rare',.19)

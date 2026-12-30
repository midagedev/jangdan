"""여덟 마디의 꼴, 구절이 시작하는 자리, 음계 걸음의 이어짐을 센다. 통계만 낸다. PDMX(퍼블릭 도메인, CC0)용."""
import sys,os,csv,re,json,collections,random,time,subprocess
sys.path.insert(0,os.path.dirname(os.path.abspath(sys.argv[0])))
import mel
from multiprocessing import Pool
csv.field_size_limit(10**9);t0=time.time();R=sys.argv[1];LIM=float(sys.argv[2]);OUT=sys.argv[3]
JP=re.compile(r'vocaloid|hatsune|miku|anime|\bjpop|j-pop|touhou|初音|アニメ|ghibli',re.I)
C=collections.Counter
SCALE=[0,2,4,5,7,9,11]
def rel(a,b):
    """a: 지금 두 마디, b: 앞선 두 마디. 음은 (자리, 음, 길이)."""
    if len(a)<3 or len(b)<3: return ''
    A=[(s,p) for s,p,_ in a];B=[(s,p) for s,p,_ in b]
    if A==B: return '='
    ra=[s for s,_ in A];rb=[s for s,_ in B]
    ha=[x for x in A if x[0]<16];hb=[x for x in B if x[0]<16]
    if ra==rb:
        if sum(x==y for x,y in zip(A,B))>=.7*len(A): return '='
        d={x[1]-y[1] for x,y in zip(A,B)}
        if max(d)-min(d)<=1: return 't'
    if len(ha)>=2 and ha==hb: return '~'
    if len(ha)>=3 and [s for s,_ in ha]==[s for s,_ in hb]:
        d={x[1]-y[1] for x,y in zip(ha,hb)}
        if max(d)-min(d)<=1: return 't'
    if ra==rb or ([s for s,_ in ha]==[s for s,_ in hb] and len(ha)>=3): return 'r'
    return ''
def one(a):
    g,path=a
    try:
        d=json.load(open(R+path));q=d['resolution']
        if {(t['numerator'],t['denominator']) for t in d['time_signatures']}!={(4,4)}: return None
        K=[(k['time']/q*4,k['fifths']) for k in d['key_signatures'] if k.get('fifths') is not None]
        T=[t for t in d['tracks'] if not t['is_drum'] and t['notes']]
        if not K or not T: return None
        if g=='바이올린': T=[t for t in T if t['program']==40]
        ly=[t for t in T if len(t.get('lyrics') or [])>30]
        P=[t for t in ly if len(ly)>0] or T
        t=max(P,key=lambda t:sum(n['pitch'] for n in t['notes'])/len(t['notes']))
        N=[(n['time']/q*4,max(n['duration'],1)/q*4,n['pitch']) for n in t['notes'] if not n.get('is_grace')]
        if sum(abs(s-round(s))>.05 for s,_,_ in N)>.05*len(N): return None
        L=mel.mono(N)
        if len(L)<48 or len(N)>1.3*len(L): return None
        f={x:C() for x in('form2','form1','start','down','tie','step','from','first','end','peak','len','rep')}
        f['lyr']=bool(ly)
        B=collections.defaultdict(list)
        for s,l,p in L: B[s//16].append((s%16,p,l))
        ks=sorted(b for b in B if len(B[b])>=2);a0=ks[0]
        U=lambda b:[(s,p,l) for s,p,l in B.get(b,[])]+[(s+16,p,l) for s,p,l in B.get(b+1,[])]
        # 여덟 마디를 어디서 끊을지: 두 마디 말이 가장 많이 돌아오는 자리
        best=max(range(4),key=lambda o:(sum(bool(rel(U(b),U(b-4))) for b in range(a0+o+4,ks[-1],8)),-o))
        for b in range(a0+best,ks[-1]-6,8):
            u=[U(b+2*k) for k in range(4)]
            if any(len(x)<3 for x in u): continue
            w='A'
            names=['A'];
            for k in range(1,4):
                r=[(rel(u[k],u[j]),j) for j in range(k)];pick=None
                for want in '=~tr':
                    z=[j for x,j in r if x==want]
                    if z: pick=(names[z[0]][0],want);break
                nm=(pick[0]+('' if pick[1]=='=' else pick[1])) if pick else chr(ord(max(x[0] for x in names))+1)
                names.append(nm)
            f['form2'][' '.join(names)]+=1
            v=[(s+16*k*2,p) for k in range(4) for s,p,_ in u[k]];m=max(p for _,p in v)
            at=[s for s,p in v if p==m];f['peak'][(at[0]//32,min(len(at),4))]+=1
            h=[(0 if False else 0)]
        # 구절: 쉬거나 길게 끈 뒤 시작하는 자리(마디 안 16분), 끝 음의 도수
        k=[x for x in K if x[0]<=L[0][0]] or K[:1];fif=k[-1][1]
        major=(fif*7)%12
        deg=lambda p:(lambda c:(SCALE.index(c)+7*((p-major)//12)) if c in SCALE else None)((p-major)%12)
        last=L[-1][2];mode=0 if (last-major)%12 in(0,4,7) and (last-major)%12!=9 else (5 if (last-major)%12 in(9,) else 0)
        f['mode'+str(mode)]=1
        prev=None;pd=None;gap=99
        sp=set()
        for s,l,p in L:
            for z in range(s+1,s+max(1,round(l))):
                if z%16==0: sp.add(z//16)
        for b in ks: f['down']['on' if any(x[0]==0 for x in B[b]) else 'tied' if b in sp else 'rest']+=1
        for i,(s,l,p) in enumerate(L):
            g0=deg(p)
            if len([x for x in K if x[0]<=s])>1 and [x for x in K if x[0]<=s][-1][1]!=fif: g0=None
            new=i==0 or s-L[i-1][0]-L[i-1][1]>=3 or L[i-1][1]>=8
            if new:
                f['start'][s%16]+=1
                if i:
                    z=deg(L[i-1][2]);
                    if z is not None: f['end'][(z-mode)%7]+=1
                if g0 is not None: f['first'][(g0-mode)%7]+=1
            if g0 is not None and pd is not None:
                st=max(-8,min(8,g0-pd));f['step'][(None if new or prev is None else prev,st,min(int(l+.5),8)>=3)]+=1
                f['from'][((pd-mode)%7,st)]+=1;prev=None if new else st
            else: prev=None
            pd=g0
        return g,f
    except Exception as e: return ('err',type(e).__name__+str(e)[:50])
J=collections.defaultdict(list)
for x in csv.DictReader(open(R+'PDMX.csv',encoding='utf-8',errors='replace')):
    if x['subset:deduplicated']!='True': continue
    try:
        if float(x['song_length.bars'] or 0)<24: continue
    except ValueError: continue
    s=' '.join(x[c] or '' for c in('genres','tags','groups','title','song_name','artist_name','composer_name'));t=x['tracks'].split('-');g=x['genres']
    if JP.search(s): J['애니·보컬로이드'].append(x['path'])
    if 'soundtrack' in g and len(t)>=2: J['영상·게임'].append(x['path'])
    if '40' in t and len(t)>=2: J['바이올린'].append(x['path'])
    if ('pop' in g or 'rock' in g): J['팝·록'].append(x['path'])
print({k:len(v) for k,v in J.items()},round(time.time()-t0),file=sys.stderr)
Q=[]
for k,v in J.items(): random.Random(3).shuffle(v);Q+=[(i,k,p) for i,p in enumerate(v[:2500])]
Q=[(k,p) for i,k,p in sorted(Q)]
if subprocess.run(['flock','-s','-n','/root/bloomery-cpu.lock','true']).returncode: sys.exit('lease held')
G=collections.defaultdict(list);E=C()
with Pool(12) as P:
    for n,x in enumerate(P.imap_unordered(one,Q,8)):
        if time.time()-t0>LIM: print('그침',n,len(Q),file=sys.stderr);P.terminate();break
        if x and x[0]=='err': E[x[1]]+=1
        elif x: G[x[0]].append(x[1])
print(E.most_common(4),round(time.time()-t0),file=sys.stderr)
res={}
for g,v in G.items():
    print('==',g,len(v),'가사 있음',sum(f['lyr'] for f in v),'단조',sum('mode5' in f for f in v))
    S={}
    for k in('form2','start','down','first','end','peak','step','from'):
        c=collections.defaultdict(float)
        for f in v:
            t=sum(f[k].values())
            for a,b in f[k].items(): c[a]+=b/t
        t=sum(c.values());S[k]=sorted(((a,b/t) for a,b in c.items()),key=lambda x:-x[1])
    for k in('form2','start','down','first','end','peak'): print(k,' '.join(f'{str(a).replace(" ","")}:{100*b:.1f}' for a,b in S[k][:22]))
    res[g]={k:[(repr(a),b) for a,b in x] for k,x in S.items()}
json.dump(res,open(OUT,'w'))

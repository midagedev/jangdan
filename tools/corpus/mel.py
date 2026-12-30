"""가락의 짜임을 잰다. 파일 내용은 옮기지 않고 통계만 낸다."""
import struct,collections,re
def parse(b):
    if b[:4]!=b'MThd': return None
    div=struct.unpack('>H',b[12:14])[0]
    if div&0x8000 or div<24: return None
    i=14;T=[];sig=set()
    while i+8<=len(b):
        L=struct.unpack('>I',b[i+4:i+8])[0]
        if b[i:i+4]!=b'MTrk': i+=8+L;continue
        j=i+8;e=min(j+L,len(b));i+=8+L;t=0;st=0;on={};out=[];name=''
        def var():
            nonlocal j
            v=0
            while True:
                c=b[j];j+=1;v=v<<7|c&127
                if c<128: return v
        while j<e:
            t+=var();c=b[j]
            if c>=128: j+=1
            if c==0xff:
                ty=b[j];j+=1;v=var()
                if ty==0x58: sig.add((b[j],b[j+1]))
                if ty==3 and not name: name=b[j:j+v].decode('utf-8','replace') if b[j:j+v].isascii() else b[j:j+v].decode('shift_jis','replace')
                j+=v;continue
            if c in(0xf0,0xf7): j+=var();continue
            if c>=128: st=c
            k=st>>4;ch=st&15
            if k in(12,13): j+=1;continue
            p,q=b[j],b[j+1];j+=2
            if k==9 and q>0: on[ch,p]=t
            elif k in(8,9):
                s=on.pop((ch,p),None)
                if s is not None and ch!=9: out.append((s/div*4,max(t-s,1)/div*4,p))
        T.append((name,out))
    if not sig<={(4,2)}: return None
    return T
def mono(N):
    d={}
    for s,l,p in N:
        k=round(s)
        if k not in d or p>d[k][1]: d[k]=(l,p)
    ks=sorted(d);return [(k,min(d[k][0],(n-k) if n else 99),d[k][1]) for k,n in zip(ks,ks[1:]+[None])]
def look(N,other):
    L=mono(N)
    if len(L)<48 or len(N)>1.25*len(L): return None
    B=collections.defaultdict(list)
    for s,l,p in L: B[s//16].append((s%16,p,l))
    R={b:tuple(x[0] for x in v) for b,v in B.items() if len(v)>1}
    P={b:tuple((x[0],x[1]) for x in v) for b,v in B.items() if len(v)>1}
    C={b:(R[b],tuple(y[1]-x[1] for x,y in zip(B[b],B[b][1:]))) for b in R}
    f={'음/마디':len(L)/len(B)}
    for n in(1,2,4,8,16):
        q=[b for b in R if b-n in R]
        if len(q)>=6:
            f[f'리듬같음{n}']=sum(R[b]==R[b-n] for b in q)/len(q)
            f[f'모양같음{n}']=sum(C[b]==C[b-n] for b in q)/len(q)
            f[f'음까지같음{n}']=sum(P[b]==P[b-n] for b in q)/len(q)
            f[f'머리만같음{n}']=sum(P[b]!=P[b-n] and [x for x in P[b] if x[0]<8]==[x for x in P[b-n] if x[0]<8]!=[] for b in q)/len(q)
    w=[b for b in R if any(b-j in R for j in range(1,17))]
    if w: f['열여섯마디안 새 리듬']=sum(all(R.get(b-j)!=R[b] for j in range(1,17)) for b in w)/len(w)
    iv=[(b[2]-a[2]) for a,b in zip(L,L[1:]) if b[0]-a[0]<=16];n=len(iv)
    f['같은음']=sum(i==0 for i in iv)/n;f['순차']=sum(1<=abs(i)<=2 for i in iv)/n;f['도약5+']=sum(abs(i)>=5 for i in iv)/n
    j=[(a,b) for a,b in zip(iv,iv[1:]) if abs(a)>=5]
    if len(j)>5: f['도약뒤 되돌아옴']=sum(a*b<0 for a,b in j)/len(j)
    f['긴음(1박+)']=sum(l>=3.7 for _,l,_ in L)/len(L)
    f['박 밖에서 시작']=sum(s%4!=0 for s,_,_ in L)/len(L)
    # 구절: 한 박 넘게 쉬거나 두 박 넘게 끄는 음에서 끊는다
    ph=[];a=L[0][0]
    for x,y in zip(L,L[1:]):
        if y[0]-x[0]-x[1]>=3 or x[1]>=8: ph.append(y[0]-a if 0 else x[0]+x[1]-a);a=y[0]
    if len(ph)>3: ph.sort();f['구절 길이(박)']=ph[len(ph)//2]/4
    f['쉼 비율']=1-min(1,sum(l for _,l,_ in L)/(16*len(B)))
    top=[];rng=[];n1=[]
    ks=sorted(B)
    for b in ks[::8]:
        v=[(b2*16+x[0],x[1]) for b2 in range(b,b+8) for x in B.get(b2,[])]
        if len(v)>=12:
            m=max(p for _,p in v);top.append((min(s for s,p in v if p==m)-b*16)/128);rng.append(m-min(p for _,p in v));n1.append(sum(p==m for _,p in v))
    if top: f['꼭대기 자리']=sum(top)/len(top);f['8마디 음역']=sum(rng)/len(rng);f['꼭대기 횟수']=sum(n1)/len(n1)
    # 가락을 겹쳐 부르는 트랙은 반주가 아니다
    at={s:p%12 for s,_,p in L};keep=[]
    for tr in other:
        h=[(round(s),p%12) for s,_,p in tr if round(s) in at]
        if len(h)>=8 and sum(at[s]==p for s,p in h)/len(h)>.6 and len(h)>.4*len(tr): continue
        keep+=tr
    other=keep
    if other:
        g=collections.defaultdict(set)
        for s,l,p in other:
            for t in range(round(s),max(round(s)+1,min(round(s+l),round(s)+64))): g[t].add(p%12)
        for nm,c in(('센박',lambda s:s%8==0),('여린 자리',lambda s:s%4!=0)):
            v=[(p%12 in g[s]) for s,l,p in L if c(s) and len(g[s])>=2]
            if len(v)>10: f[nm+' 화음음']=sum(v)/len(v)
    return f
def table(G,keys=None):
    """G: 이름 -> [f]. 가운데값(사분위) 표"""
    ks=[];[ks.append(k) for v in G.values() for f in v for k in f if k not in ks]
    names=list(G);print('\t'.join(['']+[f'{n}({len(G[n])})' for n in names]))
    for k in ks:
        if keys and k not in keys: continue
        r=[k]
        for n in names:
            v=sorted(f[k] for f in G[n] if k in f)
            r.append('%.2f [%.2f %.2f]'%tuple(v[int(len(v)*a)] for a in(.5,.25,.75)) if len(v)>=5 else '-')
        print('\t'.join(r))

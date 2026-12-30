"""리듬이 돌아왔을 때 음도 돌아오는가. 반주는 얼마나 바뀌는가."""
import collections,mel
def bars(L):
    B=collections.defaultdict(list)
    for s,l,p in L: B[s//16].append((s%16,p))
    return {b:v for b,v in B.items() if len(v)>2}
sg=lambda v:tuple((b[1]>a[1])-(b[1]<a[1]) for a,b in zip(v,v[1:]))
def tune(N):
    L=mel.mono(N)
    if len(L)<48 or len(N)>1.25*len(L): return None
    B=bars(L);R={b:tuple(x[0] for x in v) for b,v in B.items()};n=e=near=sh=dr=0
    for b in B:
        for j in(1,2,3,4,6,8,12,16):
            if R.get(b-j)==R[b]:
                x,y=B[b],B[b-j];n+=1;same=sum(p[1]==q[1] for p,q in zip(x,y))
                iv=lambda v:[q[1]-p[1] for p,q in zip(v,v[1:])]
                if same==len(x): e+=1
                elif same>=len(x)-1 or same/len(x)>=.7: near+=1
                elif iv(x)==iv(y): sh+=1
                elif sg(x)==sg(y): dr+=1
                break
    if n<6: return None
    m=len(B);return {'돌아온 마디 비율':n/m,'음까지 그대로':e/n,'한 음쯤만 다름':near/n,'통째로 옮김':sh/n,'오르내림만 같음':dr/n,'리듬만 같음':1-(e+near+sh+dr)/n,'음이 돌아온 합':(e+near+sh)/n}
def back(T,skip):
    """베이스와 화음 반주에서 앞 마디와 똑같은 리듬인 비율, 네 마디째에 바뀌는 비율"""
    C=[o for i,o in enumerate(T) if i!=skip and len(o)>=48]
    if not C: return None
    f={}
    lo=min(C,key=lambda o:sum(n[2] for n in o)/len(o))
    for nm,o in(('베이스',lo),('가장 바쁜 반주',max(C,key=len))):
        if nm=='베이스' and sum(n[2] for n in o)/len(o)>55: continue
        B=collections.defaultdict(set)
        for s,l,p in o: B[round(s)//16].add(round(s)%16)
        q=[b for b in B if b-1 in B]
        if len(q)<16: continue
        f[nm+' 앞마디와 같은 리듬']=sum(B[b]==B[b-1] for b in q)/len(q)
        t=[b for b in q if b%4==3];r=[b for b in q if b%4 in(1,2)]
        if len(t)>5 and len(r)>5: f[nm+' 넷째 마디에 더 바뀜']=sum(B[b]!=B[b-1] for b in t)/len(t)-sum(B[b]!=B[b-1] for b in r)/len(r)
        W={b:frozenset(v) for b,v in B.items()};f[nm+' 32마디에 다른 리듬 수']=32*len(set(W.values()))/max(32,len(W))
    return f
def both(T,i):
    a=tune(T[i])
    if not a: return None
    a.update(back(T,i) or {});return a

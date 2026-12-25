# Section 4 of ../2-planner.md, load against capacity, worked out from ../planner/boards.json alone and compared with the
# numbers the prototype gives there. python3 load.py
import json, math, os
B=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','planner','boards.json')))
HZ={'days':3,'week':7,'month':30}
def jsround(x): return math.floor(x+0.5)      # half rounds up
ok=bad=0; miss=[]
for b in B:
    S=b['settings']; H0,H1=S['window']; N=b['days']; now=int(b['now'][11:13])*60+int(b['now'][14:16]); br=S['breath']
    T={t['id']:t for t in b['tasks']}; busy=lambda d:[z for z in b['busy'].get(str(d),[])]
    blocks=lambda d:[k for k in b['blocks'] if k['d']==d]
    start=lambda d: min(H1,max(H0,math.ceil(now/5)*5)) if d==0 else H0
    # free stretches of a day; job: the job's own hours are not busy; room: with breathing room on both sides
    def free(d,job=False,room=False):
        Z=sorted([[z[0],z[1]] for z in busy(d) if not(job and z[2]=='j')]+[[k['s'],k['e']] for k in blocks(d)]); m=[]
        for s,e in Z:
            if m and s<=m[-1][1]: m[-1][1]=max(m[-1][1],e)
            else: m.append([s,e])
        g=[];t=start(d)
        for s,e in m:
            if s>=H1: break
            if s-t>=15: g.append([t,s])
            t=max(t,e)
        if H1-t>=15: g.append([t,H1])
        if room: g=[[s+br if any(z[1]==s for z in m) else s, e-br if any(z[0]==e for z in m) else e] for s,e in g]; g=[z for z in g if z[1]-z[0]>=15]
        return g
    # free stretches inside the job's hours, for job tasks, in whole quarters
    def jobfree(d):
        out=[]
        for z in busy(d):
            if z[2]!='j': continue
            for s,e in free(d,True,True):
                a,c=math.ceil(max(s,z[0])/15)*15,min(e,z[1])//15*15
                if c-a>=15: out.append([a,c])
        return out
    ab=lambda d,m:d*1440+m; T0=ab(0,now)
    planned={}
    for k in b['blocks']: planned[k['task']]=planned.get(k['task'],0)+k['e']-k['s']
    left=lambda t:max(0,(t['est'] or 0)-t.get('done',0)-planned.get(t['id'],0))      # without an estimate there is nothing to count
    ahead=lambda k: 0 if k.get('done') or k['d']<0 else max(0,k['e']-max(k['s'],now if k['d']==0 else 0))
    # 1. job tasks first use the job's own hours, soonest due first, three quarters of what is free there
    dueof=lambda t: ab(t['due']['d'],t['due']['m']) if t.get('due') else ab({**HZ,'whenever':120}[t['horizon']],H1)
    jz={}; used={}; injob={}
    for t in sorted([t for t in b['tasks'] if t.get('job') and t['est']],key=lambda t:(dueof(t),-t['sev'])):
        u=left(t); x=0
        while x<N and ab(x,0)<dueof(t) and u>=15:
            if x not in jz: jz[x]=jobfree(x)
            m=math.floor(sum(max(0,min(z[1],dueof(t)-ab(x,0))-z[0]) for z in jz[x])*.75/15)*15-used.get(x,0)
            g=u if m>=15 and u-m==15 else min(u,m)          # the open quarter gives way for the last quarter of an hour of a task
            if g>=min(30,u): used[x]=used.get(x,0)+g; u-=g; injob[t['id']]=injob.get(t['id'],0)+g
            x+=1
    # 2. what still has to be done, and by when
    A=[]; U=0; over=0
    for t in b['tasks']:
        D=dueof(t) if t.get('due') or t.get('horizon')!='whenever' else None; od=bool(t.get('due')) and D<=T0
        mine=[k for k in b['blocks'] if k['task']==t['id']]; u=left(t)-injob.get(t['id'],0); ah=sum(ahead(k) for k in mine)
        if t.get('due') and not od:
            lp=sum(ahead(k) for k in mine if ab(k['d'],k['e'])>D)
            U+=lp
        if D is None: continue
        if D>=ab(N,0): continue            # due after the view
        if od: over+=u
        if u+ah<=0: continue
        A.append(dict(t=t,u=u,r=u+ah,D=ab(1,H1) if od else D,od=od)); U+=u
    A.sort(key=lambda j:j['D']); counted={j['t']['id'] for j in A}
    # 3. capacity: A is open time, B is open time and the blocks that already hold counted work
    segA=[];segB=[];day=[]
    for d in range(N):
        Bd=blocks(d); jobz=[z for z in busy(d) if z[2]=='j']
        ld=lambda k:(k['e']-k['s'])-(sum(max(0,min(z[1],k['e'])-max(z[0],k['s'])) for z in jobz) if T[k['task']].get('job') else 0)
        lim=b['limitLeftByJob'][d]; room=max(0,lim-sum(ld(k) for k in Bd)); fr=0
        for s,e in free(d):
            n=min(e-s,room)
            if n<=0: break
            segA.append((ab(d,s),ab(d,s+n),d)); segB.append((ab(d,s),ab(d,s+n),d)); fr+=n; room-=n
        pl=plj=0
        for k in Bd:
            n=ahead(k)
            if not n: continue
            pl+=n
            if k['task'] in counted: plj+=n; segB.append((ab(d,k['e']-n),ab(d,k['e']),d))
        day.append(dict(free=fr,placed=pl,plj=plj,target=0.0))
    cap=lambda S_,T_: sum(max(0,min(z[1],T_)-z[0]) for z in S_)
    # 4. does the work without a place still fit before each deadline?
    J=[j for j in A if j['u']>0]; y=0; short=0; first=None
    for i,j in enumerate(J):
        y+=j['u']
        if i<len(J)-1 and J[i+1]['D']==j['D']: continue
        gap=y-cap(segA,j['D'])
        if gap<15: continue
        if first is None: first=j['D']
        short=max(short,gap)
    # 5. the steady pace: the upper hull of work due by then against capacity until then
    P=[(T0,0,0)]; y=0
    for i,j in enumerate(A):
        y+=j['r']
        if i==len(A)-1 or A[i+1]['D']!=j['D']: P.append((j['D'],cap(segB,j['D']),y))
    H=[]; i=0; got=0
    while i<len(P)-1:
        best=i+1; bs=-1
        for j in range(i+1,len(P)):
            dx=P[j][1]-P[i][1]; dy=P[j][2]-got; s=dy/dx if dx>0 else (math.inf if dy>0 else 0)
            if s>=bs: bs=s; best=j
        H.append((P[i][0],P[best][0],min(1,max(0,bs)))); got=got+P[best][1]-P[i][1] if bs>1 else P[best][2]; i=best
    if P[-1][2]-got>=15: H.append((P[-1][0],math.inf,1))
    for z in segB:
        for h in H:
            o=min(z[1],h[1])-max(z[0],h[0])
            if o>0: day[z[2]]['target']+=o*h[2]
    # 6. each day's share
    cT=cP=cQ=0; pace=[]
    for x in day:
        cT+=x['target']; cP+=x['plj']; q=min(x['free'],U,jsround(max(0,cT-cP-cQ)/15)*15); pace.append(q); cQ+=q; U-=q
    L=b['load']; r=(L['free']==[x['free'] for x in day],L['placed']==[x['placed'] for x in day],L['pace']==pace,L['short']==short,L['miss']==first,L['overdue']==over)
    if all(r): ok+=1
    else: bad+=1; miss.append((b['id'],r))
print('boards that match in every number:',ok,'of',ok+bad)
for m in miss[:6]: print('  ',m[0],'free, placed, pace, short, miss, overdue:',m[1])

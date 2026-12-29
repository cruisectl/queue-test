# mem.py NAME CMD...: runs a command, samples memory of rustc and ld processes twice a second
import subprocess,sys,time,os
name,cmd=sys.argv[1],sys.argv[2:]
log=open(f'/tmp/mem-{name}.txt','w'); t0=time.time()
p=subprocess.Popen(cmd,stdout=open(f'/tmp/mem-{name}.log','w'),stderr=subprocess.STDOUT)
base=None; peak=0; crate={}
def avail():
    for l in open('/proc/meminfo'):
        if l.startswith('MemAvailable'): return int(l.split()[1])//1024
base=avail(); low=base; n=0
while p.poll() is None:
    rows=[]
    for d in os.listdir('/proc'):
        if not d.isdigit(): continue
        try:
            c=open(f'/proc/{d}/cmdline').read().split('\0')
            if not any(x in c[0] for x in('rustc','ld','cc','clang')): continue
            st=open(f'/proc/{d}/status').read()
            r=[sum(int(l.split()[1]) for l in st.splitlines() if l.startswith(('RssAnon','VmSwap')))//1024]
            if not r: continue
            who=(c[c.index('--crate-name')+1] if '--crate-name' in c else os.path.basename(c[0]))+('+test' if '--test' in c else '')
            if r[0]>50: rows.append((r[0],who)); crate[who]=max(crate.get(who,0),r[0])
        except (OSError,ValueError,IndexError): pass
    s=sum(r for r,_ in rows); a=avail(); low=min(low,a)
    if s>peak: peak=s; at=time.time()-t0; what=sorted(rows,reverse=True)
    if n%10==0: print(int(time.time()-t0),s,a,sorted(rows,reverse=True)[:5],file=log,flush=True)
    n+=1; time.sleep(0.5)
print('END',name,'exit',p.returncode,'secs',int(time.time()-t0),'peak MB',peak,'at',int(at),what,'| used most', base-low,'| each',sorted(crate.items(),key=lambda x:-x[1])[:6],file=log,flush=True)

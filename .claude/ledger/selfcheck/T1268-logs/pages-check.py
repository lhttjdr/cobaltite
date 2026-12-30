import re,sys; sys.path.insert(0,'/home/demo/.cobaltite/scratch-moved/T1268'); from pg import page
ok=bad=im=ou=0
for l in open(sys.argv[1]):
    if ' | ' not in l: continue
    n,r=l.rstrip('\n').split(' | ',1)
    for x in r.split(' ;; '):
        if x.startswith('IMG'): im+=1; continue
        if x.startswith('ours'): ou+=1; continue
        ref,rx=x.split('~',1); t=page(ref)
        if t and re.search(rx,re.sub(r'\s+',' ',t)): ok+=1; print('found',n[:30],ref,'|',rx)
        else: bad+=1; print('MISS' if t else 'NO PAGE',n[:30],ref,'|',rx)
print(ok,'phrases found in the text of their page,',bad,'not,',im,'read in a picture,',ou,'ours')

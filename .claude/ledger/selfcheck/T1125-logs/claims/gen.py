import os
out='/home/demo/.cobaltite/scratch-moved/T1125/claims/p'
os.makedirs(out,exist_ok=True)
def prog(source,body,decl_extra='',tail=''):
    head=['identification division.','program-id. M.']
    env=[];files=[];ws=['01 k pic 9 value 0.','01 c pic 9(4) value 7.','01 a pic x(3) value "---".','01 et value "123". 02 e pic 9 occurs 3.',
        '01 w pic x(8) value "abcd".','01 h pic x(8) value spaces.','01 h2 pic x(8) value spaces.','01 pt pointer.','01 vn pic x(8) value "NOPE_X".','01 n pic 9 value 0.']
    link=[];using='';setup=[];opt=''
    area='03 ua pic x(2). 03 tn pic 9(4) comp-5 occurs 3. 03 ub pic x(6).' if source not in ('ibm',) else '03 ua pic x(2). 03 tn pic 9(4) comp occurs 3. 03 ub pic x(6).'
    if source in ('hostfd','ibm'):
        if source=='hostfd': opt='$set hostfd'
        env=['environment division.','input-output section.','file-control.','select uf assign to "f.dat".']
        files=['file section.','fd uf record varying from 2 to 14 depending on ul.','01 us pic x(2).','01 t. '+area]
        ws+=['01 ul pic 9(4) comp value 2.']
        setup=['open output uf. move "AB" to us. write us. close uf.','open input uf. read uf.']
    elif source=='accept':
        ws+=['01 g pic x(14).','01 t redefines g. '+area]
        setup=['accept g from environment vn.']
    elif source=='alloc':
        link=['linkage section.','01 t. '+area]
        setup=['call "CBL_ALLOC_MEM" using pt by value 14 0.','set address of t to pt.']
    elif source=='desc':
        link=['linkage section.','01 t. '+area]; using=' using t'
    lines=([opt] if opt else [])+head+env+['data division.']+files+['working-storage section.']+ws+[decl_extra]+link+['procedure division%s.'%using]+setup+['display "in".']+body+['display "after".','stop run.',tail]
    return '\n'.join(l for l in lines if l)+'\n'
def emit(name,dialect,text):
    open(f'{out}/{name}.{dialect}.cbl','w').write(text)
ST={'s1':['move 0 to k. add 1 to k e(k). display k " " et.'],
    's2':['move 0 to k. compute c = 1 / k + e(k) on size error display "se" end-compute.'],
    's3':['move 0 to k. compute c = 1 / k + e(k).'],
    's4':['move 0 to k. call "NOSUCH" using e(k) on exception display "exc" end-call.'],
    's5':['move 0 to k. string "abcdef" e(k) delimited by size into a. display a.'],
    's6':['move 1 to tn(1). move 2 to k. subtract 1 from k tn(k). display k " " tn(1).'],
    's7':['move 2 to tn(1) e(tn(1)). display e(2).'],
    's8':['move 1 to tn(1). move 1 to k. add 1 to k tn(k). display k.'],
    's9':['move 0 to k. call "NOSUCH" returning e(k) on exception display "exc" end-call. display ub(1:2).'],
    's10':['call "NOSUCH" returning ub(1:2) on exception display "exc" end-call. display ub(1:2).']}
for src,dl in (('alloc','mf'),('hostfd','mf'),('accept','mf'),('ibm','ibm'),('desc','mf'),('desc','ibm')):
    for k,b in ST.items():
        if src=='desc' and k in ('s9','s10'): continue
        emit(f'{k}-{src}',dl,prog(src,b))
SET=['set pt to address of w. set pt up by 1.']
for src in ('hostfd','accept','alloc'):
    emit(f't1use-{src}','mf',prog(src,SET+['display ub(1:2).']))
offs={'none':'','call':'call "NOSUB" on exception continue end-call','inspect':'inspect h2 tallying c for all "a"','acceptenv':'accept h2 from environment vn',
 'string':'string "a" delimited by size into h2','unstring':'unstring w delimited by "b" into h2','json':'json generate h2 from w','xml':'xml generate h2 from w'}
for name,st in offs.items():
    tail=[f'if n = 9 {st} end-if.'] if st else []
    emit(f't2elem-{name}','mf',prog('hostfd',SET+['move ub to h.','display "moved".','display h(1:2).']+tail))
    if name=='none':
        emit('t2noset','mf',prog('hostfd',['move ub to h.','display "moved".','display h(1:2).']))
emit('t2group-src','mf',prog('hostfd',SET+['move t to h.','display "moved".','display h(1:2).','display h(3:2).']))
emit('t2group-dst','mf',prog('hostfd',SET+['move ub to gd.','display "moved".','display gd1.'],decl_extra='01 gd. 03 gd1 pic x(4). 03 gd2 pic x(4).'))

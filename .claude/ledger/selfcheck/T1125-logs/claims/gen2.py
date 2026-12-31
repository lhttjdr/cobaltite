exec(open('gen.py').read().split('ST={')[0])
import shutil,glob,os
out='/home/demo/.cobaltite/scratch-moved/T1125/claims/p2'; os.makedirs(out,exist_ok=True)
V={'a1':'move 1 to e2(1). move 0 to k. add 1 to k e2(k). display k.',
   'a2':'move 1 to e2(1). move 0 to k. compute c = 1 / k + e2(k) on size error display "se" end-compute.',
   'a3':'move 1 to e2(1). move 0 to k. compute c = 1 / k + e2(k).',
   'a4':'move 1 to e2(1). move 0 to k. call "NOSUCH" using e2(k) on exception display "exc" end-call.',
   'a5':'move 1 to e2(1). move 0 to k. string "abcdef" e2(k) delimited by size into a. display a.',
   'a9':'move 0 to k. call "NOSUCH" returning e2(k) on exception display "exc" end-call. display ub(1:2).',
   'a10':'move 1 to k. call "NOSUCH" returning e2(k) on exception display "exc" end-call. display e2(1).'}
for src,dl in (('hostfd','mf'),('accept','mf'),('ibm','ibm')):
    for n,b in V.items():
        t=prog(src,[b]).replace('03 ub pic x(6).','03 e2 pic 9 occurs 3. 03 ub pic x(6).').replace('1 to 14','1 to 17').replace('2 to 14','2 to 17').replace('01 g pic x(14).','01 g pic x(17).')
        emit(f'{n}-{src}',dl,t)

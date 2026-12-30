# writes design/cases/screens.tsv from out.json of cases.py
import json,os,sys
rows=json.load(open(os.path.expanduser('~/.cobaltite/scratch-moved/T1197/out.json')))
A='BKCICIADISS043 (ED 7.0 en)'; A45='BKCICIADISS043, BKCICIADISS045 (ED 7.0 en)'; N='HRLHLHPDF50N (ED 7.0 en)'; MAP='GUID-405EF5D3 (ED 7.0 en), the picture of Map Adis Keys in uiadcf (SE 4.0 SP2)'
AN='BKCICIADISS043, HRLHLHPDF50N (ED 7.0 en)'; UI='uiadis (OC 4.1), the examples of ZZZ99.99 with the cursor underlined'; KEEP='BKCICIADCFS023 (VC 11.0 ja), End of field effects: the cursor stays at the end of the field'
src={'F11':A45+': function 11','F11P':AN+': function 11','P53':AN+': the place behind a text is a reading (USC053)','P53S':'HRLHLHPDF50N (ED 7.0 en), uiadcf (SE 4.0 SP2), option 3: a place into which data was entered is no prompt (USC053)','AUTO':'HRLHLHPDF502, BKCICIADISS043 (ED 7.0 en): function 11','VAL':'BKCICIADISS040 (ED 7.0 en); Validate is Y for each key: '+MAP,
'F12':A45+': function 12','F12V':'BKCICIADISS043, BKCICIADISS040 (ED 7.0 en): function 12','F3':A+': function 3','F3S':'uiadis (OC 4.1): insertion characters are skipped as the cursor is moved','F3P':AN+': function 3',
'F3E':A+': function 3; '+KEEP,'F4':A+': function 4','50N':N,'50NL':AN+': function 4, as there is no next field','F6':A+': function 6','F5':A+': function 5','F5C':A+': function 5','F6P':A+': function 6, a protected position','F6L':AN+': function 6',
'F7':A+': function 7; '+MAP,'F22':A+': function 7, and function 22, by which the home position is in the first field','F10':A+': function 10','F10P':AN+': function 10, the last character','F25':A+': function 25','P54':A+': function 25, its state when the cursor came into it, is read for the cursor too (USC054)',
'F19':A+': function 19','F20':A+': function 20','50D':'HRLHLHPDF50D (ED 7.0 en)','50DT':'HRLHLHPDF50D (ED 7.0 en): the key is rejected; only HRLHLHPDF50O (ED 7.0 en) moves the cursor of a text','50O':'HRLHLHPDF50O (ED 7.0 en)','UIN':UI,
'F58':'BKCICIADISS045, BKCICIADISS046 (ED 7.0 en): Insert Toggle','F23':A+': function 24','SKIP':'uiadis (SE 4.0 SP2), the number 81: not Backspace','CFG1':'BKCICIADCFS023 (VC 11.0 ja), option 1','MS':'HRLHLHDMSO01U909 (VC 11.0 ja)','509':'HRLHLHPDF509 (ED 7.0 en)',
'F14':A+': function 14, the unusual effect','PZ':'HRLHLHPDF50D (ED 7.0 en): the decimal point position, which is behind the last digit here; '+A+': function 3'}
fr={'X':'a field X(5)','Xv':'a field X(5) with vwxyz','Xvn':'a field X(5) with vwxyz','Xp':'X(5) WITH PROMPT "."','Xpc':'X(5) WITH PROMPT','Xps':'X(5) WITH PROMPT "." SECURE','Xms':'$SET MS, X(5) WITH UPDATE','Xfull':'X(5) WITH FULL','Xreq':'X(5) WITH REQUIRED','N':'9(5) with 0','V':'9(3)V99 with 0','E':'ZZ9.99 with 0','Ev':'ZZ9.99 with 12.34','E0':'ZZZ.99 with 0','Z':'ZZ9 with 0','Efull':'ZZ9.99 with 0, WITH FULL','Zfull':'ZZ9 with 0, WITH FULL','Ereq':'ZZ9.99 with 0, WITH REQUIRED','Esgn':'ZZ9.99- with -12.34','Xref':'X(2:3) of X(5) with -','M':'a field X(170) at 1,1, three lines','Mx':'X(170) all x at 1,1, three lines','M75':'X(10) with vwxyzvwxyz at 1,76, two lines','Link':'X(5) of the caller, accepted in LINKAGE',
'T':'a group, A X(5) at 1,1 and B X(5) at 2,1','Tp':'the group WITH PROMPT "."','Treq':'the group WITH REQUIRED','Tbreq':'the group WITH REQUIRED','Tfull':'the group WITH FULL','Tside':'a group, A X(5) at 1,1 and B X(5) at 2,40','Tgap':'a group, A X(5) at 1,1 and B X(5) at 5,1','Tthree':'a group, X(5) A at 1,1, B at 2,40, D at 3,1','Te':'a group, A X(6) at 1,1 and B ZZ9.99 with 12.34 at 2,1','Tes':'a group, A X(8) at 1,1 and B ZZ9.99- with -12.34 at 2,1','Z2':'a group, A ZZ9 with 12 at 1,1 and B X(5) at 2,1','Tz2':'a group, A X(5) at 1,1 and B ZZ9 with 12 at 2,1','Tn':'a group, A 9(4) with 0 at 1,1 and B X(3) with pqr at 2,1','Tq':'a group, A X(5) at 1,1 and B X(2) with pq at 2,1','Tocc':'a table, T X(5) OCCURS 3 at 1,1, 2,1 and 3,1','Tred':'the group redefines R X(85)','Tjust':'the group, A JUSTIFIED',
'S':'Screen Section, X(5) TO A at 1,1 and X(5) TO B at 2,1','S1':'Screen Section, X TO A at 1,1 and X TO B at 2,1','Sauto':'Screen Section, A and B X(5) with AUTO','Ssec':'Screen Section, A X(5) SECURE and B X(5)','Snum':'Screen Section, 9(5) TO A and X(5) TO B','Sv':'Screen Section, X(5) USING A, empty, and B, pqrs','Svn':'Screen Section, X(5) USING A, empty, and B, pq','Sord':'Screen Section, first item TO A at 3,1, second TO B at 1,1','Sn3':'Screen Section, X(5) A, B, D at 1,1, 2,1, 3,1','Sone':'Screen Section, one item X(5) TO A','Snopr':'Screen Section, A with CONTROL K, K has NO PROMPT, and B','Sreq':'Screen Section, A and B with REQUIRED'}
fr.update({'SM':'Screen Section, X(170) TO A at 1,1, three lines, and X(5) TO B at 5,1','SMx':'Screen Section, X(170) USING A with 100 x at 1,1, three lines, and X(5) TO B at 5,1','SM1':'Screen Section, X(170) TO A at 1,1, three lines','Sc1':'Screen Section, one item X(5) TO A, CURSOR at 1,4','Sc2':'Screen Section, X(5) TO A at 1,1 and X(5) TO B at 2,1, CURSOR at 1,4','Su':'Screen Section, X(10) USING A with Tokyo'}); fr['Sn']=fr['S']
def exp(e):
    if e=='POINT none': return 'not decided: the last digit or the one before is typed over'
    if e.startswith('POINT'): return {'USC053':'refused at the character, with the text of USC053','USC054':'refused at the character, with the text of USC054'}[e[6:]]
    o=[]
    for x in e.split(';'):
        k,v=x.split('=',1)
        if k=='W': o.append(f'one warning with {v} after the run'); continue
        if k=='C': o.append(f'cursor {int(v[:2])},{int(v[2:])}'); continue
        import re
        m=re.fullmatch(r'([XTA])(\d+)',k); k={'X':f'X({m[2]}:)','A':f'A({m[2]}:)','T':f'T({m[2]})'}[m[1]] if m else k
        o.append(f'{k} `{v}`' if v else f'{k} spaces')
    return ', '.join(o)
out=[]
for r in rows:
    st='unsettled' if ';W=' in r['exp'] else 'no-test' if r['ok'] else 'defect'
    k=r['keys'] or 'nothing'
    out.append([f"SCR-{r['num']:03}",f"{fr[r['frame']]}; keys `{k}` and Enter: {r['sit'].removeprefix('Screen Section, ').removeprefix('Screen Section: ')}",exp(r['exp']),src[r['tag']],'read' if st!='defect' else 'yes','read','no','',st])
extra=[l.rstrip('\n').split('|') for l in open(os.path.dirname(os.path.abspath(__file__))+'/extra.txt') if l.strip()]
out+= [[f'SCR-{x[0]}']+x[1:4]+x[4].split(',')+[x[6] if len(x)>6 else '',x[5]] for x in extra]
out.sort(key=lambda r:r[0])
open(sys.argv[1],'w').write('\n'.join('\t'.join(r) for r in [['id','situation','expected','source','run','compiled','java','test','state']]+out)+'\n')
print(len(out))

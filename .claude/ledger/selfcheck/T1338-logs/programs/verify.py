# verify.py <log> <out>: the rows against the rule: what each program gave on the open tree, against what the row expects
import sys,re,json
sys.argv=[sys.argv[0],'base3.log']+sys.argv[1:]
src=open('show.py').read().split('E=json')[0]; exec(src)
o=rd(sys.argv[2])
can=lambda f,x:f'can change the operand {x} beside it'
G='where one of the two is a group'
R={
'MUF-052':{'pl_link':'00013|0013 0030','pl_table':'00031|0012 0031','pl_redef':'00013|0013','pl_based':'00013 0013','pl_file':'00013 0013|00014 0014|0014|00015','pl_samearea':'00013 0013','pl_extfile':'00013 0013','pl_ext':'00013|0013','pl_glob':'00013 0013|00014|00013|0014 0013|0013','pl_local':'00013 0013','pl_localglob':'00013|0013','pl_qual':'00013 0004 0013','pl_conds':'NO|YES|0014'},
'MUF-436':{'pl_passon':'00013 0013','pl_ownr':'00014 0012','pl_ownr0':'~UCA081','pl_notgiven':'~00013|8:5: P is used, but the program was called without it','gr_subit':'00008 ab0008WXYZ'},
'MUF-437':{'pl_localagain':'in 0005|out 00014 0014','ob_method':'00013 0013|0012','ob_link':'00025 0012|0013'},
'MUF-438':{'rn_y':'00043|0013 0030','rn_recv':'0043|0014|0016|0016 0030','rn_pure':'00043|00054|00044|0012 0030','rn_two':'00044|0013 0030','rn_content':'00017|0013 0030','rn_based':'00035','rn_localunit':'00043|00015','rn_file_other':'00043 0013','rn_ext2':'00016','rn_ext2part':'00012','rn_rc':'00010+|+000000000'},
'MUF-439':{'rc_linkop':can('','LB'),'rc_linkrecv':'can change the receiver LB, which is an operand too','rc_two':can('','LB'),'rc_given':can('','K'),'rc_again':can('','K'),'rc_ext':can('','E'),'rc_extrecv':'can change the receiver E, which is an operand too','rc_exttell':'can change E, which tells where the receiver T (E) is','rc_glob':can('','K'),'rc_index':can('','IX'),'rc_rcinner':can('','RETURN-CODE'),'rc_based':can('','K'),'rc_file2':can('','FR'),'rc_samearea':can('','FR'),'rc_ext2desc':can('','E1'),'seq_again1':'00010','seq_again2':'00009','seq_ext1':'00010','seq_ext2':'00009','seq_glob1':'00010','seq_glob2':'00009','seq_index1':'00000','seq_index2':'00001'},
'MUF-440':{'ot_report':'~with SC as argument, which is no data item but a report group; give an item','ot_screen':'~with SF as argument, which is no data item but a screen item; give an item','ot_block':'~with BL as argument, which is declared in the procedure division; MOVE it to an item','ot_report_fix':'00013','ot_screen_fix':'00013','ot_block_fix':'00001','pl_hostfd':'~FR is passed BY REFERENCE, whose record area is there only while the file FF is open (HOSTFD','nb_link':'~the function ONE beside LT (I), whose subscript is not checked with NOBOUNDOPT'},
'MUF-044':{'gr_ok':'ab0007 ab0008WXYZ|8WXYZ *    8WXYZ|ab0007 zzzzzzWXYZ|cd0009 cd0010QRST','gr_short':'~H has 10 bytes, fewer than the 12 of the parameter G of TWELVE','gr_short_fix':'ab000','gr_elem':'.2222 row1..1111*    .2222','gr_elemshort':'~OXR has 10 bytes, fewer than the 12','gr_link':'LA0001|EE0020 EE0021ZZ|LA0002ZZ'},
'MUF-045':{'gr_shortx':'~X3 has 3 bytes, fewer than the 6'},
'MUF-046':{k:'~'+G for k in('gr_fornum','gr_numfor','gr_editfor','gr_alphafor','gr_natfor')}|{'gr_numfor_fix':'0005  '},
'MUF-047':{'gr_lit':'[Q     ]|[QQ0050]|[      ]|[000000]|[5     ]|[AB    ]','gr_expr':'~N4 + 1 is an arithmetic expression, and the parameter G of TX is no number (a group)'},
'MUF-441':{'gr_table':'00109 0901030006','gp_idx':'[      ]','gp_sign':'[      ]'},
'MUF-442':{'gr_beside':can('','H2'),'gr_behind':can('','H3'),'od_count':can('','N'),'gr_beside_pure':'00015|ab0007WXYZ'},
'MUF-243':{'od_ten':'cddee|*    cddee next|UVWXY','od_six':'aabbcc','od_twelve':'~O has 10 bytes, fewer than the 12','od_x6':'aabbcc|zzzzzzddee'},
'MUF-443':{'os_ten':'~with O as argument, as it is not known before the run whether it is at least as long as the parameter G','os_twelve':'~O has 10 bytes, fewer than the 12','os_enough':'abcdef'},
'MUF-444':{'ca_ten':'[aabbccddee]|*         ','ca_twelve':'~it has 10 bytes, fewer than the 12 of the parameter (HRLHLHPDF620S002)','ca_two':'[aa]|* bbccddee','ca_content':'[aabb      ]|aabbccddee','ca_slide':'~it is not known before the run','ca_slide12':'~it has 10 bytes, fewer than the 12','ca_part':'~it is not known before the run','cj_2':'[aa]|[aa]|aabbccddee','cj_6':'~the parameter is JUSTIFIED, and the length of the group varies','cj_10':'~the parameter is JUSTIFIED, and the length of the group varies','cj_1':'~the parameter is JUSTIFIED and shorter than the group','cj_ref2':'[aa]|aabbccddee'},
'MUF-445':{'gp_odo':'~with G, which is a group with OCCURS DEPENDING ON','gp_nat':'~with G, which is a national group','gp_bit':'~with G, which is a group with BIT','gp_unb':'~with G, which is a group with OCCURS UNBOUNDED','gp_ptr':'~has the pointer GP'},
'MUF-431 and 432 (rule 3 of slice 2a, which these places do not change)':{k:'~is left out there and is that of a reference before' for k in('st_zkeep_linkage','st_zkeep_external','st_zkeep_global','st_zkeep_own','st_zkeep_outer','st_through')},
}
R['ways out, as the messages say']={'fx_linkop':'00043|0013 0030','fx_given':'00017|0013 0030','fx_recv':'0013 0043','fx_nobound':'00013|0012 0030','fx_slide':'cddee','fx_fornum':'00012'}
R['the guide']={'gd_1':'IN0042|OR0008|QU0002|IN0042 EUR','gd_2':'can change the operand E beside it','gd_3':'0016|0027'}
bad=n=0; L=[]
for row,ps in R.items():
    for p,w in ps.items():
        for way in('run','compiled'):
            g='|'.join(o[p][way]) if p in o else 'NOT RUN'
            soft=w.startswith('~') or w.startswith('can change'); w2=w.lstrip('~')
            ok=(w2 in g) if soft else g.replace('| ','|')==w2 or g==w2
            n+=1; bad+=not ok; L.append(f"{'ok ' if ok else 'BAD'} {row} {p} {way}: {g[:260]}")
L.append(f'{n} results of {n//2} programs, {bad} against their row')
open(sys.argv[3],'w').write('\n'.join(L)+'\n'); print(L[-1]); print('\n'.join(l for l in L if l.startswith('BAD')))
print('programs without a row:',[k for k in o if not any(k in v for v in R.values())])

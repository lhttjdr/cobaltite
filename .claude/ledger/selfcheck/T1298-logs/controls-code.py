# puts each condition of plain_write.rs behind a switch read at run time, in a copy: MUT=<n> drops it
import sys
p=sys.argv[1]; s=open(p).read(); names=[]
def m(name,a,b,count=1):
    global s
    assert s.count(a)==count,(name,s.count(a)); names.append(name); s=s.replace(a,b.replace('ON',f'off({len(names)})'))
m('RECMODE F','rules.run.record_lengths == Some(RecordLengths::Fixed)\n','(ON || rules.run.record_lengths == Some(RecordLengths::Fixed))\n')
m('RECORDING MODE F lets OCCURS DEPENDING ON','(recording_mode(file).is_some_and(|m| matches!(m.as_str(), "F" | "FIXED")) ||','(ON || !ON && recording_mode(file).is_some_and(|m| matches!(m.as_str(), "F" | "FIXED")) ||'.replace('ON || !ON','!ON'))
m('OCCURS DEPENDING ON','!file.records.iter().any(|&r| self.has_variable_table(r))','(ON || !file.records.iter().any(|&r| self.has_variable_table(r)))')
m('OCCURS DEPENDING ON below','item.children.iter().any(|&c| self.has_variable_table(c))','!ON && item.children.iter().any(|&c| self.has_variable_table(c))')
m('EBCDIC','rules.storage.ebcdic != Some(true)','(ON || rules.storage.ebcdic != Some(true))')
m('DIALECT RM','self.settings.rules.mf_is_dialect_of_rm(self.settings.mf_dialect)','!ON && self.settings.rules.mf_is_dialect_of_rm(self.settings.mf_dialect)')
m('INDEXED','is_told("INDEXED")','!ON && is_told("INDEXED")')
m('RELATIVE','is_told("RELATIVE")','!ON && is_told("RELATIVE")')
m('line sequential','no_rewind::is_line_sequential(self, file)','!ON && no_rewind::is_line_sequential(self, file)')
m('PRINTER','Some(Device::Printer | Device::LineAdvancing) => true','Some(Device::Printer) => !ON,\n            Some(Device::LineAdvancing) => true')
m('LINE ADVANCING FILE','Some(Device::LineAdvancing) => true','Some(Device::LineAdvancing) => !ON')
m('KEYBOARD, DISPLAY','=> self.settings.rules.mf_console_devices_disagree()','=> !ON && self.settings.rules.mf_console_devices_disagree()')
m('KEYBOARD, DISPLAY only in these versions','!ON'.replace('!ON','!off(12)')+' && self.settings.rules.mf_console_devices_disagree()','!off(12) && (ON || self.settings.rules.mf_console_devices_disagree())')
m('SEQUENTIAL ADVANCING','= self.settings.sequential_advancing','= !ON && self.settings.sequential_advancing')
m('RECORD beside it','!is_told("RECORD")','(ON || !is_told("RECORD"))')
m('BINARY beside it','!is_told("BINARY")','(ON || !is_told("BINARY"))')
m('RECORDING MODE V','let varies = recording_mode','let varies = !ON && recording_mode')
m('RECORD VARYING','|| description.children_named("recordClause")','|| !ON && description.children_named("recordClause")')
m('LINAGE','description.has_child("linageClause")','!ON && description.has_child("linageClause")')
m('REPORT','description.has_child("reportClause")','!ON && description.has_child("reportClause")')
m('writes_without_line','run.writes_without_line == Some(true)','(ON || run.writes_without_line == Some(true))')
m('lines_of_micro_focus','run.lines_of_micro_focus == Some(true)','(ON || run.lines_of_micro_focus == Some(true))')
m('spaces and nulls at the end',"name.trim_end_matches([' ', '\\0'])","if ON { name.as_str() } else { name.trim_end_matches([' ', '\\0']) }")
m('colon at the end',"name.strip_suffix(':').unwrap_or(name)","name.strip_suffix(':').filter(|_| !ON).unwrap_or(name)")
m('device names','is_detected(name','!ON && is_detected(name')
m('/dev','|| is_below_dev','|| !ON && is_below_dev')
m('LPT1','|| Path::new(name).file_name()','|| !ON && Path::new(name).file_name()')
m('process','starts_process(name) &&','!ON && starts_process(name) &&')
for v in ('ObjectCobol','Cobol32','Level10'): m('process, '+v,'MappingVersion::'+v+(')' if v=='Level10' else ' |'),'MappingVersion::'+v+(' if !ON)' if v=='Level10' else ' |')) if v=='Level10' else None
m('offer: no diskClause','!name.is_node_named("diskClause")','(ON || !name.is_node_named("diskClause"))')
m('offer: no device','self.device(&clause).is_none()','(ON || self.device(&clause).is_none())')
m('offer: not EXTERNAL','external_name(file).is_none()','(ON || external_name(file).is_none())')
m('offer: only with a name','_ => false,\n        };\n        has_name','_ => ON,\n        };\n        has_name')
m('not into units','filter(|c| !is_unit(c))','filter(|c| ON || !is_unit(c))')
m('into a WRITE','        writes(&c, found);','        if !(ON && c.is_node_named("writeStatement")) { writes(&c, found); }')
m('EXTERNAL together','else { return vec![place] };','else { return vec![place] };\n    if ON { return vec![place] }')
m('EXTERNAL case','let has_case = ','let has_case = ON || ')
m('EXTERNAL case counts','ON'.replace('ON',f'off({len(names)})')+' || program.settings.rules.run.external_files_have_case == Some(true)',f'off({len(names)})'+' || !ON && program.settings.rules.run.external_files_have_case == Some(true)')
m('another WRITE with the phrase','!all.iter().any(|w| w.has_phrase && same.contains(&w.file))','!ON && !all.iter().any(|w| w.has_phrase && same.contains(&w.file))')
m('of the same file','same.contains(&w.file)','(ON || same.contains(&w.file))')
m('all descriptions','!same.iter().copied().all(is_told)','(!ON && !same.iter().copied().all(is_told) || !is_told(write.file))')
s+='''
fn off(n: u32) -> bool {
    std::env::var("MUT").is_ok_and(|m| m == n.to_string())
}
'''
open(p,'w').write(s)
print('\n'.join(f'{i+1}\t{n}' for i,n in enumerate(names)))

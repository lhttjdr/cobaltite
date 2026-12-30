import os
W=os.path.expanduser('~/src/')
p=W+'crates/cobaltite-ir/src/shared.rs'; s=open(p).read()
a="    let is_reached = |p: &Place| p.area != Area::Own || global.iter().any(|g| meet(g, &bytes(p).0));\n"
assert s.count(a)==1
open(p,'w').write(s.replace(a,"    let is_reached = |p: &Place| p.area != Area::Own || true || global.iter().any(|g| meet(g, &bytes(p).0));\n"))
p=W+'crates/cobaltite-java/src/sent.rs'; s=open(p).read()
a="        self.can_overlap(a, b) || self.world.can_overlap_by_pointer(self.id, a, b)\n    }\n"
assert s.count(a)==1
s=s.replace(a,'''        self.can_overlap(a, b) || self.world.can_overlap_by_pointer(self.id, a, b) || self.can_be_given_by_perform(a, b)
    }

    /// The records which a place can be: that of its item, and for a parameter BY REFERENCE of a section those of each argument.
    fn records_of(&self, p: &Place) -> Vec<cobaltite_semantics::ItemId> {
        let Some(item) = p.item else { return Vec::new() };
        let mut found = vec![crate::areas::first_of(self.program, self.record_of(item))];
        let mut i = 0;
        while i < found.len() {
            for (o, _) in self.ir.blocks.iter().flat_map(|b| &b.operations) {
                let Operation::Point { to, at: cobaltite_ir::Address::Of(argument) } = o else { continue };
                let [pointer] = &to[..] else { continue };
                let based = self.ir.based.iter().find(|b| b.pointer.area == pointer.area && b.pointer.address == pointer.address);
                let Some(based) = based.filter(|b| self.is_section_parameter(b.records[0])) else { continue };
                if let (true, Some(item)) = (crate::areas::first_of(self.program, based.records[0]) == found[i], argument.item) {
                    let r = crate::areas::first_of(self.program, self.record_of(item));
                    if !found.contains(&r) {
                        found.push(r);
                    }
                }
            }
            i += 1;
        }
        found
    }

    fn can_be_given_by_perform(&self, a: &Place, b: &Place) -> bool {
        let (x, y) = (self.records_of(a), self.records_of(b));
        (x.len() > 1 || y.len() > 1) && x.iter().any(|r| y.contains(r))
    }
''')
open(p,'w').write(s)

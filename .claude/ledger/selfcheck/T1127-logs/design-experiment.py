import os
W=os.path.expanduser('~/src/')
p=W+'crates/cobaltite-ir/src/shared.rs'; s=open(p).read()
a="    let is_reached = |p: &Place| p.area != Area::Own || global.iter().any(|g| meet(g, &bytes(p).0));\n"
assert s.count(a)==1
open(p,'w').write(s.replace(a,"    let is_reached = |p: &Place| p.area != Area::Own || true || global.iter().any(|g| meet(g, &bytes(p).0));\n"))
p=W+'crates/cobaltite-java/src/sent.rs'; s=open(p).read()
a="        self.can_overlap(a, b) || self.world.can_overlap_by_pointer(self.id, a, b)\n    }\n"
assert s.count(a)==1
s=s.replace(a,'''        let (x, y) = (self.places_given(a), self.places_given(b));
        let record = |p: &Place| p.item.map(|i| crate::areas::first_of(self.program, self.record_of(i)));
        let is_one = |p: &Place, q: &Place| (x.len() > 1 || y.len() > 1) && p.item.is_some() && record(p) == record(q);
        x.iter().any(|p| y.iter().any(|q| is_one(p, q) || self.can_overlap(p, q) || self.world.can_overlap_by_pointer(self.id, p, q)))
    }

    /// What a place can be by its name in this program: itself, and for a parameter BY REFERENCE of a section each argument.
    fn places_given(&self, p: &Place) -> Vec<Place> {
        let mut found = vec![p.clone()];
        let mut i = 0;
        while i < found.len() {
            for (o, _) in self.ir.blocks.iter().flat_map(|b| &b.operations) {
                let Operation::Point { to, at: cobaltite_ir::Address::Of(argument) } = o else { continue };
                let [pointer] = &to[..] else { continue };
                let based = self.ir.based.iter().find(|b| b.pointer.area == pointer.area && b.pointer.address == pointer.address);
                let Some(based) = based.filter(|b| self.is_section_parameter(b.records[0])) else { continue };
                let Some(item) = argument.item.filter(|_| found[i].item.is_some_and(|own| based.records.contains(&self.record_of(own)))) else { continue };
                let place = argument.clone();
                let _ = item;
                if !found.iter().any(|q| q.item == place.item && q.area == place.area) {
                    found.push(place);
                }
            }
            i += 1;
        }
        found
    }
''')

open(p,'w').write(s)

//! SORT and MERGE, with what `cobaltite_runtime::sorting` shares with compiled programs.

use cobaltite_ir::{BlockId, File, FileId, Place, SortKey};
use cobaltite_runtime::connection;
use cobaltite_runtime::files::{self, OpenMode};
use cobaltite_runtime::sorting::{self, Lengths, Work, FAILED};
use cobaltite_runtime::Decimal;

use crate::files::Opened;
use crate::{Machine, Problem, Result1};

fn wrong<T>(text: String) -> Result1<T> {
    Err(Problem::Text(text))
}

impl<'a> Machine<'a> {
    fn description(&self, id: FileId) -> &'a File {
        let programs = self.programs;
        &programs[self.current.program].files[id]
    }

    pub(crate) fn sort(&mut self, id: FileId) -> &mut Option<Work> {
        match self.file(id) {
            Opened::Sort(s) => s,
            _ => unreachable!("is for SORT"),
        }
    }

    fn lengths(&self, f: &File) -> Lengths {
        Lengths { smallest: f.smallest, size: f.record.size, sorts_whole_area: self.rules().sorts_whole_area }
    }

    fn sort_return(&self) -> Option<&'a Place> {
        let programs = self.programs;
        programs[self.current.program].sort_return.as_ref()
    }

    fn set_sort_return(&mut self, code: i128) -> Result1<()> {
        match self.sort_return() {
            Some(place) => self.put(place, Decimal::new(code, 0), false, false),
            None => Ok(()),
        }
    }

    /// The program has put 16 in SORT-RETURN.
    fn is_stopped(&self) -> Result1<bool> {
        match self.sort_return() {
            Some(place) if !self.rules().sorts_without_files => Ok(self.integer(place)? == FAILED),
            _ => Ok(false),
        }
    }

    fn not_stopped(&self, when: &str) -> Result1<()> {
        if self.is_stopped()? { wrong(sorting::stopped_text(when)) } else { Ok(()) }
    }

    pub(crate) fn sort_begin(&mut self, id: FileId, after: BlockId) -> Result1<()> {
        self.not_stopped("from before")?;
        if !self.rules().sorts_without_files {
            let at = self.home_at(id);
            let all = self.loaded[self.files[at].program].as_ref().expect("it was called").files.clone();
            if let Some(&other) = all.iter().find(|&&f| f != at && matches!(self.files[f].connection.opened, Opened::Sort(Some(_)))) {
                return wrong(sorting::nested_text(&self.description(id).name, &self.files[other].file.name));
            }
        }
        let sort = Work::new(after, self.current.performs.len());
        if self.sort(id).replace(sort).is_some() {
            return wrong(sorting::sorted_again_text(&self.description(id).name));
        }
        if self.rules().sorts_without_files { self.set_sort_return(0) } else { Ok(()) }
    }

    pub(crate) fn sort_end(&mut self, id: FileId) -> Result1<()> {
        *self.sort(id) = None;
        if !self.rules().sorts_without_files {
            if self.rules().lines_of_micro_focus && self.is_stopped()? {
                return sorting::none_left(self.policy()).map_err(Problem::Text);
            }
            self.not_stopped("after the last RETURN")?;
            self.set_sort_return(0)?;
        }
        Ok(())
    }

    /// Where to go on if the program has ended the SORT. All which is
    /// performed for it is left. `implied`: if [`Machine::stops_itself`] found it.
    pub(crate) fn stop_sort(&mut self, id: FileId, implied: bool) -> Result1<Option<BlockId>> {
        let is_stopped = match implied {
            true => self.sort(id).as_ref().is_some_and(|s| s.is_stopped),
            false => self.is_stopped()?,
        };
        if !is_stopped {
            return Ok(None);
        }
        let Some(sort) = self.sort(id).take() else { unreachable!("RELEASE, RETURN, USING and GIVING need it") };
        self.current.performs.truncate(sort.performs);
        Ok(Some(sort.after))
    }

    /// [MF] After a RELEASE or RETURN which SORT did itself, for a file of USING or GIVING: whether 16 in SORT-RETURN ends it there
    /// (HRLHLHPDFC04). The file is closed first, then `End::StopSort` ends the SORT. Not for MERGE, see `can_stop_itself` of the lowering.
    fn stops_itself(&mut self, id: FileId, is_merge: bool) -> Result1<bool> {
        let stops = !is_merge && self.rules().lines_of_micro_focus && self.is_stopped()?;
        if let Some(sort) = self.sort(id).as_mut().filter(|_| stops) {
            sort.is_stopped = true;
        }
        Ok(stops)
    }

    pub(crate) fn sort_table(&mut self, table: &Place, stride: usize, keys: &[SortKey]) -> Result1<()> {
        let range = self.range(table)?;
        let mut all: Vec<Vec<u8>> = self.memory[range.clone()].chunks(stride).map(<[u8]>::to_vec).collect();
        sorting::in_order(&mut all, keys).map_err(Problem::Text)?;
        self.memory[range].copy_from_slice(&all.concat());
        Ok(())
    }

    fn add(&mut self, id: FileId, record: Vec<u8>) -> Result1<()> {
        let file = self.description(id);
        let lengths = self.lengths(file);
        sorting::add(self.sort(id), record, &lengths, &file.name).map_err(Problem::Text)
    }

    /// For what SORT does with a file itself. There is no phrase for errors. `false`: a USE procedure is needed, and the rest of what is done
    /// with the file is left out. For Micro Focus [`Machine::sort_declared`] goes on after it.
    fn sort_file_done(&mut self, what: &'static str, id: FileId, status: files::Status) -> Result1<bool> {
        if self.rules().sort_sets_status {
            self.done(what, id, status, false)?;
        }
        if self.performs_for_sort() {
            let connection = &mut self.home(id).connection;
            match what {
                "opening" => connection.forget_mode(false),
                "closing" => connection.closed(connection::Closing::Simple, false),
                _ => {}
            }
        }
        if status[0] == b'0' {
            return Ok(true);
        }
        if self.rules().sort_performs_use() && self.declared.is_some() {
            if self.performs_for_sort() {
                self.home(id).connection.sorting = Some((what, status));
            }
            return Ok(false);
        }
        let file = self.description(id);
        wrong(sorting::failed_text(what, &file.name, status, file.rm_statuses))
    }

    /// [MF] The USE procedures are for the files of USING and GIVING too (HRLHLHPDFC04, HRLHLHPDFA01).
    fn performs_for_sort(&self) -> bool {
        self.rules().lines_of_micro_focus
    }

    /// After a USE procedure which a file of USING or GIVING needed.
    pub(crate) fn sort_declared(&mut self, id: FileId, is_merge: bool) -> Result1<()> {
        let Some((what, status)) = self.home(id).connection.sorting.take() else { unreachable!("SORT needed the declarative") };
        let program = &self.programs[self.current.program];
        if sorting::ends_file(&program.files[id].name, what, status, is_merge, &program.unspecified).map_err(Problem::Text)? {
            self.sort_close(id)?;
        }
        Ok(())
    }

    fn sort_close(&mut self, id: FileId) -> Result1<()> {
        self.pass_displayed(id)?;
        let status = self.file(id).close();
        self.pass_output(id)?;
        self.sort_file_done("closing", id, status).map(drop)
    }

    /// Opens a file of USING or GIVING. `false` if it is left out, or a USE procedure is needed.
    fn sort_open(&mut self, id: FileId, path: Result<Result<std::path::PathBuf, files::Device>, files::Status>, mode: OpenMode) -> Result1<bool> {
        self.check_print(id, "SORT with", false)?;
        let status = match path {
            Ok(Ok(path)) => self.open_file(id, &path, mode)?,
            Ok(Err(device)) => {
                let name = &self.description(id).name;
                self.open_device(id, name, device, mode)?
            }
            Err(status) => status,
        };
        // [MF] NOKEYCHECK: keys which do not match, which the page leaves to the I/O that names them, so the 3/9
        // of the open is not what the run would get (HRCDRHCDIR3Z), as in OPEN.
        if status == *b"39" {
            let name = &self.description(id).name;
            if let Some(why) = self.file(id).refused_open(name) {
                return Err(Problem::Text(why));
            }
        }
        self.pass_output(id)?;
        if status[0] != b'0' && self.rules().sorts_without_files {
            self.set_sort_return(FAILED)?;
            return Ok(false);
        }
        self.sort_file_done("opening", id, status)
    }

    /// Closes a file of USING or GIVING whose reading or writing failed. What counts is that status. [MF] It is closed after the procedure.
    fn sort_leaves(&mut self, id: FileId) -> Result1<()> {
        if self.performs_for_sort() {
            return Ok(());
        }
        self.pass_displayed(id)?;
        self.file(id).close();
        self.pass_output(id)
    }

    /// `f` opens the file `id` for SORT, and closes it.
    fn with_mode_of_sort(&mut self, id: FileId, f: impl FnOnce(&mut Self) -> Result1<()>) -> Result1<()> {
        if self.performs_for_sort() {
            return f(self);
        }
        let before = self.home(id).connection.mode;
        let result = f(self);
        let has_modes = self.rules().closed_files_have_modes;
        self.home(id).connection.sorted(before, has_modes);
        result
    }

    /// [MF] OPEN of SORT begins, before the name of the file is looked up.
    fn sort_opens(&mut self, id: FileId, mode: OpenMode) {
        if self.performs_for_sort() {
            self.home(id).connection.starts_opening(mode);
        }
    }

    pub(crate) fn sort_using(&mut self, id: FileId, from: FileId, merges: Option<&[SortKey]>) -> Result1<()> {
        self.with_mode_of_sort(from, |m| m.used_by_sort(id, from, merges))
    }

    fn used_by_sort(&mut self, id: FileId, from: FileId, merges: Option<&[SortKey]>) -> Result1<()> {
        let (file, sorted) = (self.description(from), self.description(id));
        let (lengths, to) = (self.lengths(file), self.lengths(sorted));
        self.sort_opens(from, OpenMode::Input);
        let path = self.located(file, false)?;
        if !self.sort_open(from, path, OpenMode::Input)? {
            return Ok(());
        }
        let mut last: Option<Vec<u8>> = None;
        loop {
            let mut record = vec![cobaltite_runtime::charset::local(b' '); file.record.size];
            self.feed(from)?;
            let (status, length, _) = self.file(from).read_next(&mut record);
            if status == files::AT_END {
                break;
            }
            // [MF] NOKEYCHECK, with another record key than that of the file.
            let name = &self.description(from).name;
            if let Some(why) = self.file(from).refused_change(name, "READ") {
                return Err(Problem::Text(why));
            }
            if !self.sort_file_done("reading", from, status)? {
                return self.sort_leaves(from);
            }
            let record = sorting::used(record, length, &lengths, &to, merges, &mut last, &file.name).map_err(Problem::Text)?;
            self.add(id, record)?;
            if self.stops_itself(id, merges.is_some())? {
                break;
            }
        }
        self.sort_close(from)
    }

    pub(crate) fn sort_records(&mut self, id: FileId, keys: &[SortKey]) -> Result1<()> {
        let Some(sort) = self.sort(id) else { unreachable!("SORT began") };
        sort.sorted(keys).map_err(Problem::Text)
    }

    pub(crate) fn sort_giving(&mut self, id: FileId, to: FileId, is_merge: bool) -> Result1<()> {
        self.with_mode_of_sort(to, |m| m.given_by_sort(id, to, is_merge))
    }

    fn given_by_sort(&mut self, id: FileId, to: FileId, is_merge: bool) -> Result1<()> {
        let file = self.description(to);
        let lengths = self.lengths(file);
        self.sort_opens(to, OpenMode::Output);
        let path = self.located(file, true)?;
        if is_merge || !self.rules().lines_of_micro_focus {
            self.not_stopped("and GIVING")?;
        }
        if !self.sort_open(to, path, OpenMode::Output)? {
            return Ok(());
        }
        // The first RETURN, also where there are no records.
        if self.stops_itself(id, is_merge)? {
            return self.sort_close(to);
        }
        let records = self.sort(id).as_mut().map(Work::take_records).unwrap_or_default();
        let mut is_done = true;
        for (i, record) in records.iter().enumerate() {
            let given = match (&file.length, self.rules().sorts_whole_area) {
                (Some(place), true) => Some(self.integer(place)?),
                _ => None,
            };
            self.pass_displayed(to)?;
            let status = sorting::give(self.file(to), record, i, &lengths, given);
            self.pass_output(to)?;
            is_done = self.sort_file_done("writing", to, status)?;
            if !is_done {
                break;
            }
        }
        if let Some(s) = self.sort(id) {
            s.put_back(records);
        }
        if is_done { self.sort_close(to) } else { self.sort_leaves(to) }
    }

    pub(crate) fn release(&mut self, id: FileId, record: &Place) -> Result1<()> {
        if self.description(id).length.is_some() {
            return match self.record_bytes(id, record, false, false)? {
                Some(bytes) => self.add(id, bytes),
                None => wrong(sorting::no_length_text(&self.description(id).name)),
            };
        }
        let place = if self.rules().sorts_whole_area { &self.description(id).record } else { record };
        let bytes = self.memory[self.range(place)?].to_vec();
        self.add(id, bytes)
    }

    pub(crate) fn return_record(&mut self, id: FileId) -> Result1<()> {
        let file = self.description(id);
        let range = self.range(&file.record)?;
        let again = self.rules().returns_after_end;
        let record = sorting::next_record(self.sort(id), again, &file.name).map_err(Problem::Text)?;
        self.outcome = if record.is_some() { crate::Outcome::Succeeded } else { crate::Outcome::Failed };
        if let Some(mut record) = record {
            let length = record.len();
            record.resize(range.len(), cobaltite_runtime::charset::local(b' '));
            self.defines(&range);
            self.memory[range].copy_from_slice(&record);
            if let Some(place) = &file.length {
                self.set_integer(place, length as i128)?;
            }
        }
        Ok(())
    }
}

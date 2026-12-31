//! Hitachi OpenTP1: CALL 'CBLDCRPC' and the other programs of its COBOL interface, with
//! `[opentp1]` in the description of the input, with `cobaltite_description::opentp1`, which tells
//! what each call does and refuses, naming the page of 3000-3-D55-A0, what is not executed.

use std::io;

use cobaltite_ir::{Argument, Block, End, Operation, Position, Returning};
use cobaltite_runtime::{is_little, record_locks, Kind};

use crate::description::opentp1::data::Files;
use crate::description::opentp1::{self, xatmi, Around, Does, Next, OpenTp1, Occupied, ServiceCall, ServicePoint, Session};
use crate::files::OpenFile;
use crate::mq::Args;
use crate::{machine, Machine, Problem, Result1, World};

/// The process of a service group, which executes its service programs. It has storage, files and
/// all else of a run unit of its own, as "サーバUAPは，クライアントUAPとは別のプロセスで実行します"
/// (PCBL0114, (9)); its programs keep their storage from one service to the next (PCBL0030).
pub(crate) struct Server<'a> {
    group: String,
    /// `None` while it executes a service program.
    machine: Option<Box<Machine<'a>>>,
    occupied: Occupied,
}

/// What a service program gets.
struct Service<'s> {
    /// For messages.
    what: String,
    program: &'s str,
    input: &'s [u8],
    /// Data name D as the client set it; `None` for RPC without an answer.
    room: Option<i32>,
    /// It is one of XATMI, whose program has no parameters: TPSVCSTART gives it the input.
    is_xatmi: bool,
}

impl<'a> Machine<'a> {
    /// Makes a call of a program of OpenTP1, if the description has `[opentp1]` and does not tell
    /// what the program does itself (`calls`). Gives whether it was one.
    pub(crate) fn call_opentp1(&mut self, name: &str, arguments: &[Argument], returning: Option<&Returning>) -> Result1<bool> {
        let Some(o) = self.described.as_ref().and_then(|d| d.description.opentp1.clone()) else { return Ok(false) };
        let Some(p) = opentp1::program(name) else { return Ok(false) };
        if self.described.as_ref().is_some_and(|d| d.description.calls.iter().any(|c| c.program.trim().eq_ignore_ascii_case(name.trim()))) {
            return Ok(false);
        }
        self.look_for_arguments(arguments)?;
        // A CALL by a literal of such a program was refused before the run started; this one is
        // by an identifier.
        if let Some(text) = opentp1::refused_program(name) {
            return Err(Problem::Text(text));
        }
        debug_assert!(matches!(p.does, Does::InPart | Does::Executed));
        self.returning_from(name, returning)?;
        self.eib_outside(name, false, arguments)?;
        let has_sql = self.programs.iter().any(has_sql);
        let mut session = std::mem::take(&mut self.opentp1);
        let mut files = std::mem::take(&mut self.opentp1_files);
        let mut log = Vec::new();
        let policy = self.policy();
        // The process of a service group has the transaction attribute of the group.
        let atomic_update = match session.is_server() {
            true => self.group.as_ref().map(|g| o.joins(g.as_bytes())),
            false => o.atomic_update,
        };
        let before = session.own_transaction();
        let in_subprogram = self.serving.is_some_and(|depth| self.callers.len() != depth + 1);
        let now = self.time_now().ok();
        let result = opentp1::execute(name, &mut Args { m: self, arguments }, &mut session, &mut Around { opentp1: &o, has_sql, atomic_update, in_subprogram, policy, log: &mut log, files: &mut files, now });
        self.opentp1_files = files;
        if let Some(ended) = before.filter(|_| session.own_transaction() != before) {
            self.transaction_ended(ended);
        }
        self.opentp1 = session;
        self.errors.write_all(&log).map_err(|e| Problem::Text(cobaltite_runtime::end_of_run::io_text(&e)))?;
        match result.map_err(Problem::Text)? {
            Next::Done => self.has_given_back = self.serving.is_some() && self.opentp1.has_returned(),
            Next::Service(call) => {
                let reply = self.serve_elsewhere(&o, &call, None)?;
                let mut session = std::mem::take(&mut self.opentp1);
                let done = opentp1::answered(&mut Args { m: self, arguments }, &call, reply, &mut session, policy);
                self.opentp1 = session;
                done.map_err(Problem::Text)?;
            }
            Next::Xatmi(call, request) => {
                self.serve_elsewhere(&o, &call, Some(request))?;
                let mut session = std::mem::take(&mut self.opentp1);
                let done = xatmi::answered(&mut Args { m: self, arguments }, &call, &mut session, policy);
                self.opentp1 = session;
                done.map_err(Problem::Text)?;
            }
            Next::MainLoop(requests) => {
                for r in &requests {
                    self.serve_request(&o, r)?;
                }
                opentp1::main_loop_ended(&mut Args { m: self, arguments }).map_err(Problem::Text)?;
            }
            Next::McfMainLoop(messages) => {
                for m in &messages {
                    self.serve_mcf(&o, m)?;
                }
                opentp1::main_loop_ended(&mut Args { m: self, arguments }).map_err(Problem::Text)?;
            }
        }
        Ok(true)
    }

    /// Executes the service program of an MHP for one message of `[[opentp1.mcf-messages]]`,
    /// without parameters (PCBL0031), in the process of the run itself.
    fn serve_mcf(&mut self, o: &OpenTp1, message: &opentp1::mcf::McfMessage) -> Result1<()> {
        let app = o.mcf.application_of(&message.application).cloned().expect("the description was read with it");
        let id = service_program(self.programs, "mcf-applications", &app.program).map_err(Problem::Text)?;
        let what = format!("the MHP service program {} of the application {}", app.program, app.name);
        let joins = o.atomic_update == Some(true);
        self.pending_nulls.clear();
        self.pending_omitted.clear();
        opentp1::mcf::serve_mhp(&mut self.opentp1, joins);
        opentp1::mcf::start_service(&mut self.opentp1, app, message.clone(), joins);
        self.run_service(id, Vec::new(), &what)?;
        let (ended, lines) = opentp1::mcf::end_service(&mut self.opentp1, o, &mut self.opentp1_files).map_err(Problem::Text)?;
        if let Some(t) = ended {
            self.transaction_ended(t);
        }
        for line in lines {
            writeln!(self.errors, "{line}").map_err(Problem::Output)?;
        }
        Ok(())
    }

    /// Before the run: the files of the host which have the DAM files and TAM tables of the description.
    pub(crate) fn prepare_opentp1(&mut self) -> Result<(), String> {
        if let Some(o) = self.described.as_ref().and_then(|d| d.description.opentp1.as_ref()) {
            self.opentp1_files = Files::new(o)?;
        }
        Ok(())
    }

    /// At the end of a run which did not fail: "同期点を取得する関数を呼び出さないで，ルートトランザクションブランチのUAPがexit()した場合は，
    /// OpenTP1が自動的にコミットの処理をします" (2.3.2 (4) of 3000-3-D51-A0, PROG0060). One which can only roll back does
    /// so, as after a failure, where nothing is written.
    pub(crate) fn opentp1_ends(&mut self) -> Result1<()> {
        let Some(open) = self.opentp1.own_transaction() else { return Ok(()) };
        let Some(o) = self.described.as_ref().and_then(|d| d.description.opentp1.clone()) else { return Ok(()) };
        // No program reaches this: with EXEC SQL in the run the first change is refused at its call (`can_be_committed`).
        if self.opentp1_files.changes(open) && self.programs.iter().any(has_sql) {
            return Err(Problem::Text("internal error: a transaction of OpenTP1 changed DAM files or TAM tables in a run with EXEC SQL".into()));
        }
        self.opentp1_files.ended(&o, open, !self.opentp1.rolls_back()).map_err(Problem::Text)
    }

    /// Which DAM file or TAM table of the description is the file at `path`.
    pub(crate) fn opentp1_file(&self, path: &std::path::Path, real: impl Fn(&std::path::Path) -> std::path::PathBuf) -> Option<String> {
        self.described.as_ref()?.description.opentp1.as_ref()?.files.has_path(path, real)
    }

    /// A transaction which this process began has ended, and what it kept of the service groups.
    fn transaction_ended(&mut self, ended: u64) {
        for s in &mut self.servers {
            s.occupied.transaction_ended(ended);
            if let Some(m) = &mut s.machine {
                m.opentp1.transaction_ended(ended);
            }
        }
    }

    /// Executes the service program of a CALL in the process of its service group. Gives data name D
    /// and the answer; for TPCALL, with `request`, the answer goes to the session of the client.
    fn serve_elsewhere(&mut self, o: &OpenTp1, call: &ServiceCall, request: Option<xatmi::Request>) -> Result1<Option<(i32, Vec<u8>)>> {
        let what = format!("the service {} of the group {}", call.name, call.group);
        let fail = |text: String| Err(Problem::Text(text));
        let occupied = |why: &str| match call.room() {
            Some(_) => format!(
                "not supported: {what} needs another process of its service group, as {why}: the run has one process for a service group, \
                 parallel_count = 1 where nothing sets it (DEFI0133 of 3000-3-D52-C0); nothing of the call was executed"
            ),
            // The client goes on at once, so this one could also wait for the process.
            None => format!(
                "not supported: {what} cannot be executed at the CALL, as {why}: RPC without an answer comes back at once (PCBL0114, (1)), and \
                 the run does not keep the request until the process of the group is free; nothing of the call was executed"
            ),
        };
        if o.own_group() == Some(call.group.as_str()) {
            return fail(occupied("the run itself is the one which it has, by [[opentp1.requests]], and is in use (PROG0043, PROG0044)"));
        }
        let programs = self.programs;
        let at = match self.servers.iter().position(|s| s.group == call.group) {
            Some(at) => at,
            None => {
                let mut m = self.server(self.servers.len() + 1);
                m.group = Some(call.group.clone());
                // The main program can initialize the process (PCBL0029), which the service programs then do not find.
                writeln!(
                    self.errors,
                    "OpenTP1: the process of the service group {} starts without its main program: what that does before CBLDCRSV('MAINLOOP') (PCBL0029) is not executed",
                    call.group
                )
                .map_err(Problem::Output)?;
                self.servers.push(Server { group: call.group.clone(), machine: Some(Box::new(m)), occupied: Occupied::default() });
                self.servers.len() - 1
            }
        };
        if let Some(why) = self.servers[at].occupied.keeps_from(call, &self.opentp1) {
            return fail(occupied(why));
        }
        let continues = self.servers[at].occupied.continues(call);
        let Some(mut m) = self.servers[at].machine.take() else {
            return fail(occupied("the one which it has executes a service program (PROG0044)"));
        };
        let service = Service { what: format!("{} (PROGRAM-ID {})", what, call.program), program: &call.program, input: &call.input, room: call.room(), is_xatmi: request.is_some() };
        m.others_open = self.others_open.iter().cloned().chain(self.open_files()).collect();
        self.swap_world(&mut m);
        let unit = record_locks::enter_run_unit(at + 1);
        m.opentp1.serve(call.joins, continues, Some(&mut self.opentp1));
        m.opentp1.called_by(&self.opentp1);
        if let Some(r) = request {
            m.opentp1.deliver(r);
        }
        let done = m.serve(&service);
        let done = done.and_then(|reply| m.opentp1.served(&service.what, Some(&mut self.opentp1), service_policy(programs, &service)).map(|_| reply).map_err(Problem::Text));
        record_locks::enter_run_unit(unit);
        self.swap_world(&mut m);
        m.others_open.clear();
        self.failed_inside = m.failed_inside.take();
        self.servers[at].occupied.after(call, &mut self.opentp1, &m.opentp1, &self.opentp1_files, &o.files);
        self.servers[at].machine = Some(m);
        done
    }

    /// Executes the service program of one of the requests of the description, in this process.
    fn serve_request(&mut self, o: &OpenTp1, r: &opentp1::ServiceRequest) -> Result1<()> {
        let what = format!("the service {} of the group {}", r.name, r.group);
        let joins = joins_client(o, r);
        let program = o.program_of(&r.group, &r.name).expect("the description was read with it");
        let service = Service { what: format!("{what} (PROGRAM-ID {program})"), program, input: &r.input, room: r.answer_length, is_xatmi: false };
        self.opentp1.serve(joins, false, None);
        let reply = self.serve(&service)?;
        let mut rolls_back = self.opentp1.rolls_back();
        self.opentp1.served(&service.what, None, service_policy(self.programs, &service)).map_err(Problem::Text)?;
        // What the client gets, which is not there: to the messages of the run.
        let given = match (&reply, r.answer_length) {
            (Some((length, answer)), Some(room)) => {
                let status = opentp1::status_of_answer((*length).into(), room, joins);
                rolls_back |= opentp1::rolls_back(status);
                match status {
                    "00000" => format!("00000, {}", opentp1::shown_bytes(answer)),
                    _ => format!("{status}, as data name D is {length} and data name I {room}"),
                }
            }
            _ => "no answer".to_string(),
        };
        let transaction = match (joins, rolls_back, r.commits) {
            (false, ..) => "",
            (_, true, _) => "; the transaction can only roll back",
            (_, _, None) => "; its branch of the transaction ended normally",
            (_, _, Some(true)) => "; its branch of the transaction ended normally, and the client commits",
            (_, _, Some(false)) => "; its branch of the transaction ended normally, and the client rolls back",
        };
        // The client's transaction ends before the next request, as what it does then is not there.
        if joins {
            let ended = self.opentp1.last_transaction();
            self.opentp1_files.ended(o, ended, r.commits == Some(true) && !rolls_back).map_err(Problem::Text)?;
            self.transaction_ended(ended);
            self.opentp1.transaction_ended(ended);
        }
        writeln!(self.errors, "OpenTP1: {what} gives its client {given}{transaction}").map_err(Problem::Output)
    }

    /// The files which the other processes of the run have open: those which wait for this one, and
    /// those of the service groups which execute nothing now.
    pub(crate) fn files_of_others(&self) -> Vec<OpenFile> {
        let idle = self.servers.iter().filter_map(|s| s.machine.as_ref()).flat_map(|m| m.open_files());
        self.others_open.iter().cloned().chain(idle).collect()
    }

    /// Executes a service program until it comes back, with the four data areas of PCBL0030. Gives
    /// data name D and that many bytes of data name C, as far as the client has room.
    fn serve(&mut self, s: &Service) -> Result1<Option<(i32, Vec<u8>)>> {
        let id = service_program(self.programs, if s.is_xatmi { "xatmi-services" } else { "services" }, s.program).map_err(Problem::Text)?;
        if s.is_xatmi {
            self.pending_nulls.clear();
            self.pending_omitted.clear();
            self.run_service(id, Vec::new(), &s.what)?;
            return Ok(None);
        }
        let little = |n| length_is_little(&self.programs[id], n).ok_or_else(|| Problem::Text("the form of the service program was checked before the run started".into()));
        let (input_little, room_little) = (little(1)?, little(3)?);
        let bytes = |n: i32, little: bool| if little { n.to_le_bytes() } else { n.to_be_bytes() };
        let start = self.memory.len();
        self.memory.extend_from_slice(s.input);
        let input = start..self.memory.len();
        self.memory.extend(bytes(s.input.len() as i32, input_little));
        let length = input.end..self.memory.len();
        // Without an answer, data names C and D cannot be used (PCBL0030).
        let (answer, room) = match s.room {
            None => (None, None),
            Some(n) => {
                let answer = length.end..length.end + n as usize;
                self.memory.resize(answer.end, 0);
                self.memory.extend(bytes(n, room_little));
                (Some(answer.clone()), Some(answer.end..self.memory.len()))
            }
        };
        let end = self.memory.len();
        let policy = &self.programs[id].unspecified;
        if let Some(answer) = &answer {
            let why = opentp1::service_point(ServicePoint::Unset, format!("data name C of {}, the area for its answer, which it did not set (PCBL0030)", s.what), policy);
            self.unknown.mark(answer.clone(), &why);
        }
        let parameters = vec![Some(input), Some(length), answer.clone(), room.clone()];
        self.service_areas = parameters.iter().flatten().cloned().collect();
        self.pending_nulls = vec![false; 4];
        self.pending_omitted.clear();
        self.run_service(id, parameters, &s.what)?;
        let reply = match (answer, room) {
            (Some(answer), Some(room)) => {
                let d: [u8; 4] = self.memory[room].try_into().expect("4 bytes");
                let d = if room_little { i32::from_le_bytes(d) } else { i32::from_be_bytes(d) };
                let given = answer.start..answer.start + (d.max(0) as usize).min(answer.len());
                let sent = d <= answer.len() as i32;
                if sent {
                    self.unknown.check(given.clone(), "the answer which goes to the client").map_err(Problem::Text)?;
                }
                Some((d, if sent { self.memory[given].to_vec() } else { Vec::new() }))
            }
            _ => None,
        };
        // The data areas are gone. Their storage is used again if nothing came after it.
        self.service_areas.clear();
        self.forget(start..end);
        if self.memory.len() == end {
            self.memory.truncate(start);
        }
        Ok(reply)
    }

    /// Executes the program `id` as a service program, until it comes back.
    fn run_service(&mut self, id: usize, parameters: Vec<Option<std::ops::Range<usize>>>, what: &str) -> Result1<()> {
        cobaltite_ir::check_called_by_system(&self.programs[id], what, self.policy()).map_err(Problem::Text)?;
        let depth = self.callers.len();
        let entry = self.enter_program(id, parameters, Vec::new(), Some(&Returning::Nothing), 0)?;
        let outer = self.serving.replace(depth);
        let ran = self.run_at(entry);
        self.serving = outer;
        self.has_given_back = false;
        if let Err(failure) = ran {
            self.failed_inside = Some(failure);
            return Err(Problem::Text(format!("{what} failed")));
        }
        Ok(())
    }

    /// The machine of a process of a service group. Its main program is not executed, but waits in
    /// CBLDCRSV('MAINLOOP').
    fn server(&self, process: usize) -> Machine<'a> {
        // These have no size, so nothing is allocated.
        let (input, out, errors) = (Box::leak(Box::new(io::empty())), Box::leak(Box::new(io::sink())), Box::leak(Box::new(io::sink())));
        let world = World { input, out, errors, now: self.now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
        let mut m = machine(self.programs, world);
        (m.switches, m.first_switches, m.debugging) = (self.first_switches, self.first_switches, self.debugging);
        m.started = self.started;
        m.unit_test = self.unit_test;
        m.opentp1 = Session::server(process);
        m
    }

    /// Exchanges what a run has once for all of its processes.
    fn swap_world(&mut self, other: &mut Machine<'a>) {
        use std::mem::swap;
        swap(&mut self.input, &mut other.input);
        swap(&mut self.out, &mut other.out);
        swap(&mut self.errors, &mut other.errors);
        swap(&mut self.described, &mut other.described);
        swap(&mut self.terminal, &mut other.terminal);
        swap(&mut self.on_screen, &mut other.on_screen);
        swap(&mut self.coverage, &mut other.coverage);
        swap(&mut self.coverage_shared, &mut other.coverage_shared);
        swap(&mut self.servers, &mut other.servers);
        swap(&mut self.opentp1_files, &mut other.opentp1_files);
    }

    /// At the end of the run the processes of the service groups end, which closes their files. `closed`: how those of the run
    /// itself were closed. The run ends with the first failure; the others are told, as each knows that something has failed.
    pub(crate) fn close_servers(&mut self, is_failed: bool, mut closed: io::Result<()>) -> io::Result<()> {
        for mut m in std::mem::take(&mut self.servers).into_iter().filter_map(|s| s.machine) {
            self.swap_world(&mut m);
            let after = m.close_all(is_failed || closed.is_err());
            closed = closed.and(after);
            self.swap_world(&mut m);
        }
        closed
    }

    /// A statement which ends the run unit is reached: in a service program of OpenTP1 it is the
    /// point UTP006.
    pub(crate) fn stops_service(&self) -> Result1<()> {
        if self.serving.is_none() {
            return Ok(());
        }
        let page = if self.opentp1.mcf.is_serving() { "PCBL0031" } else { "PCBL0030" };
        let place = format!("{} ends the run unit in a service program, which such a statement must not leave ({page})", self.programs[self.current.program].name);
        Err(Problem::Text(opentp1::service_point(ServicePoint::Stops, place, self.policy())))
    }

    /// After TPRETURN a service program can only come back: "tpreturn()を呼び出したあとで何らかの処理をした場合，その動作については
    /// 保証しません" (5.1.7 (1)(a) of 3000-3-D51-A0, PROG0192). A block which does something else is the point UTP028, before it is
    /// executed; one which ends the run unit is UTP006.
    pub(crate) fn after_tpreturn<'b>(&self, block: &'b Block) -> Result<(), (Problem, &'b Position)> {
        let position = match (block.operations.first(), &block.end) {
            (Some((_, position)), _) => position,
            (None, End::Jump(_) | End::Return { .. } | End::Perform { .. } | End::Leave { .. } | End::Stop { .. }) => return Ok(()),
            (None, _) => &block.end_position,
        };
        let place = format!("{} goes on after TPRETURN, which ends the service program: only EXIT PROGRAM or GOBACK can come after it (PROG0192 of 3000-3-D51-A0)", self.programs[self.current.program].name);
        Err((Problem::Text(opentp1::service_point(ServicePoint::Returned, place, self.policy())), position))
    }

    /// Why a parameter of a program cannot be used: of a service program of OpenTP1 it is the point
    /// UTP009.
    pub(crate) fn of_service_data(&self, text: String) -> String {
        match self.serving {
            Some(depth) if self.callers.len() == depth + 1 => {
                let place = format!("{text}; a service program can use data name A only up to its length B, data name C up to the length which the client gave, and neither C nor D for RPC without an answer (PCBL0030)");
                opentp1::service_point(ServicePoint::Beyond, place, self.policy())
            }
            _ => text,
        }
    }
}

/// The policy of a service program, for what it left undone when it came back: that of its source file, which has the
/// statement that came back.
fn service_policy<'p>(programs: &'p [cobaltite_ir::Program], s: &Service) -> &'p cobaltite_rules::unspecified::Policy {
    let id = service_program(programs, if s.is_xatmi { "xatmi-services" } else { "services" }, s.program).expect("it was executed");
    &programs[id].unspecified
}

/// The program of the run which a service of the description names, in the list `key`.
fn service_program(programs: &[cobaltite_ir::Program], key: &str, name: &str) -> Result<usize, String> {
    use cobaltite_runtime::letters::{Finding, Wanted};
    use cobaltite_runtime::programs::{namesakes, several_programs, By};
    // Found by either reading of a name without quotation marks: no statement of COBOL names it.
    let mut found = cobaltite_ir::programs::findings(programs, 0, &Wanted { name, in_capitals: None, by: By::Call, is_dynamic: true });
    found.retain(|f| *f != Finding::Nothing);
    let found = match found[..] {
        [] | [Finding::Entry(..) | Finding::SeveralEntries] => None,
        // The name is one of a table of OpenTP1, not of a CALL, for which the files tell which program it is.
        [Finding::Program(id)] if namesakes(programs, id).is_empty() => Some(id),
        _ => return Err(several_programs(name)),
    };
    let found = found.filter(|&i| programs[i].parent.is_none() && matches!(programs[i].unit, cobaltite_ir::Unit::Program));
    found.ok_or_else(|| format!("[[opentp1.{key}]] has the program {name}, which is not among the programs of the run; nothing was executed"))
}

/// Whether the length which is the parameter `n` of a service program, data name B or D of PCBL0030,
/// has its last byte first; `None` if the parameter does not start with a binary item of 4 bytes.
fn length_is_little(program: &cobaltite_ir::Program, n: usize) -> Option<bool> {
    use cobaltite_ir::Area;
    let is_it = |area: Area| match area {
        Area::Parameter(i) => i == n,
        Area::Based(b) => program.based[b].parameter == Some(n),
        _ => false,
    };
    program.data.iter().filter(|d| is_it(d.area) && d.address == 0 && d.size == 4 && !d.is_group).find_map(|d| match &*d.kind {
        Kind::Number(k) => is_little(k),
        _ => None,
    })
}

/// Whether the service of a request is a branch of the transaction of its client.
fn joins_client(o: &OpenTp1, r: &opentp1::ServiceRequest) -> bool {
    r.in_transaction && o.atomic_update == Some(true)
}

/// Whether the program has EXEC SQL.
fn has_sql(p: &cobaltite_ir::Program) -> bool {
    p.blocks.iter().any(|b| b.operations.iter().any(|(o, _)| matches!(o, Operation::Sql(_))))
}

/// The first program with something which only the process of the run itself has, and what that is.
/// `[mq]` is refused with the description.
fn only_in_the_run(programs: &[cobaltite_ir::Program]) -> Option<(usize, &'static str)> {
    use cobaltite_ir::End;
    let ends = |p: &cobaltite_ir::Program, f: fn(&End) -> bool| p.blocks.iter().any(|b| f(&b.end));
    programs.iter().enumerate().find_map(|(i, p)| {
        let what = if has_sql(p) {
            "EXEC SQL"
        } else if ends(p, |e| matches!(e, End::Cics { .. })) {
            "EXEC CICS"
        } else if ends(p, |e| matches!(e, End::Dli { .. })) {
            "EXEC DLI"
        } else if !p.communications.is_empty() {
            "the communication module"
        } else {
            return None;
        };
        Some((i, what))
    })
}

/// Before the run: why the service programs of the description cannot be executed.
fn refused_service(programs: &[cobaltite_ir::Program], o: &OpenTp1) -> Option<(usize, String)> {
    for s in &o.services {
        let Some(name) = o.program_of(&s.group, &s.name) else { continue };
        let id = match service_program(programs, "services", name) {
            Ok(id) => id,
            Err(text) => return Some((0, text)),
        };
        if id == 0 {
            return Some((0, format!("[[opentp1.services]] has the program {name}, with which the run starts, as a service program; a service program is called by OpenTP1 (PCBL0030); nothing was executed")));
        }
        let p = &programs[id];
        let why = if p.parameters.len() != 4 {
            format!("{} parameters", p.parameters.len())
        } else if p.by_value.iter().any(Option::is_some) {
            "a parameter BY VALUE".to_string()
        } else if p.returning.is_some() || p.returning_is_first && p.has_giving {
            "RETURNING".to_string()
        } else if let Some(n) = [1, 3].into_iter().find(|&n| length_is_little(p, n).is_none()) {
            format!("{}, which does not start with a binary item of 4 bytes, PIC S9(9) COMP", p.parameters[n])
        } else {
            continue;
        };
        let place = format!("the service program {} has {why}, not the four data areas of its page: the input, its length, the answer and its length (PCBL0030); nothing was executed", p.name);
        return Some((id, opentp1::service_point(ServicePoint::Form, place, &p.unspecified)));
    }
    for s in &o.xatmi.services {
        let xatmi::Answer::Program(name) = &s.answer else { continue };
        let id = match service_program(programs, "xatmi-services", name) {
            Ok(id) => id,
            Err(text) => return Some((0, text)),
        };
        if id == 0 {
            return Some((0, format!("[[opentp1.xatmi-services]] has the program {name}, with which the run starts, as a service program; a service program is called by OpenTP1 (PCBL0176); nothing was executed")));
        }
        let p = &programs[id];
        let why = if !p.parameters.is_empty() {
            format!("{} parameters", p.parameters.len())
        } else if p.returning.is_some() || p.returning_is_first && p.has_giving {
            "RETURNING".to_string()
        } else {
            continue;
        };
        let place = format!("the service program {} of XATMI has {why}, where its example has none and TPSVCSTART gives it the data (PCBL0176, PCBL0206); nothing was executed", p.name);
        return Some((id, opentp1::service_point(ServicePoint::Form, place, &p.unspecified)));
    }
    for a in &o.mcf.applications {
        let id = match service_program(programs, "mcf-applications", &a.program) {
            Ok(id) => id,
            Err(text) => return Some((0, text)),
        };
        if id == 0 {
            return Some((0, format!("[[opentp1.mcf-applications]] has the program {}, with which the run starts, as an MHP service program; a service program is called by MCF (PCBL0031); nothing was executed", a.program)));
        }
        let p = &programs[id];
        let why = if !p.parameters.is_empty() {
            format!("{} parameters", p.parameters.len())
        } else if p.returning.is_some() || p.returning_is_first && p.has_giving {
            "RETURNING".to_string()
        } else {
            continue;
        };
        let place = format!("the service program {} of the MHP application {} has {why}, where an MHP service program has no data areas (PCBL0031); nothing was executed", p.name, a.name);
        return Some((id, opentp1::service_point(ServicePoint::Form, place, &p.unspecified)));
    }
    if o.atomic_update == Some(true) && !o.mcf.applications.is_empty() {
        if let Some(i) = programs.iter().position(has_sql) {
            let text = "not supported: an MHP with the transaction attribute in a run with EXEC SQL, whose database would be a resource manager of its transactions, which the run does not commit or roll back with it; nothing was executed".to_string();
            return Some((i, text));
        }
    }
    if let (Some((name, group)), Some((i, what))) = (o.served_elsewhere(), only_in_the_run(programs)) {
        let text = format!("not supported: the service {name} of the group {group} is executed by a process of its own (PCBL0114, (9)), which a run with {what} does not have yet; nothing was executed");
        return Some((i, text));
    }
    let joins = o.requests.iter().flatten().find(|r| joins_client(o, r));
    if let (Some(r), Some(i)) = (joins, programs.iter().position(has_sql)) {
        let text = format!(
            "not supported: the service {} of the group {} as part of the transaction of its client in a run with EXEC SQL, whose database would be a resource manager of the transaction, which the run does not commit or roll back with it; nothing was executed",
            r.name, r.group
        );
        return Some((i, text));
    }
    None
}

/// With `[opentp1]`: the first CALL of the programs, by a literal, of a program of OpenTP1 of
/// which nothing is executed, so that the run does not start; or a run unit whose data are EBCDIC,
/// as the run takes the request and status codes as characters of ASCII only. A call which
/// `calls` of the description answers, or which finds a program or an entry point of the run, is
/// not one of OpenTP1, as at the CALL (`Machine::call`).
pub(crate) fn refused_call(programs: &[cobaltite_ir::Program], o: &OpenTp1, described: &[&str]) -> Option<(usize, cobaltite_ir::Position, String)> {
    use cobaltite_ir::programs::can_find;
    use cobaltite_runtime::programs::By;
    if programs.first().is_some_and(|p| p.ebcdic) {
        return Some((0, cobaltite_ir::Position::default(), opentp1::EBCDIC.to_string()));
    }
    if let Some((i, text)) = refused_service(programs, o) {
        return Some((i, cobaltite_ir::Position::default(), text));
    }
    for (i, program) in programs.iter().enumerate() {
        for b in &program.blocks {
            let cobaltite_ir::End::Call { program: cobaltite_ir::Operand::Text(name), letters, .. } = &b.end else { continue };
            let Ok(name) = std::str::from_utf8(name) else { continue };
            let Some(text) = opentp1::refused_program(name) else { continue };
            let (name, dynamic) = (name.trim(), !program.calls_statically);
            let is_program = can_find(programs, i, By::Call, (name, cobaltite_ir::second_name(letters)), dynamic);
            if is_program || described.iter().any(|c| c.trim().eq_ignore_ascii_case(name)) {
                continue;
            }
            return Some((i, b.end_position.clone(), text));
        }
    }
    None
}

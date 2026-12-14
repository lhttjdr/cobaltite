//! An engine together with the files which stand for devices.

use crate::config::{Configuration, Route};
use crate::device::Printer;
use crate::engine::{Change, Engine, Spot, Unit};
use crate::message::*;
use crate::shown;

/// Who gets the requests of a program.
pub trait Control {
    /// With `waits` in the request this only comes back when there is a
    /// message. An error is for what makes it impossible to go on.
    fn ask(&mut self, request: Request) -> Result<Answer, String>;

    /// Whether it wants to be told the time before each request.
    fn needs_time(&self) -> bool {
        false
    }

    fn set_time(&mut self, _now: Moment) {}

    /// The queue with the message which the program was started for, or the
    /// terminal.
    fn started(&self) -> Option<&Started>;
}

pub struct System {
    pub(crate) engine: Engine,
    /// For the destinations which have one, with their name.
    printers: Vec<(String, Printer)>,
}

impl System {
    /// With `continues`, files keep what is in them.
    pub fn new(configuration: &Configuration, continues: bool) -> Result<System, String> {
        System::with(configuration, Engine::new(configuration), continues)
    }

    /// The engine has to be one for this configuration.
    pub(crate) fn with(configuration: &Configuration, engine: Engine, continues: bool) -> Result<System, String> {
        let mut printers = Vec::new();
        for d in &configuration.destinations {
            let Route::File { path, width } = &d.route else { continue };
            let printer = Printer::open(path, *width, continues).map_err(|e| format!("{}: {e}", path.display()))?;
            printers.push((d.name.clone(), printer));
        }
        Ok(System { engine, printers })
    }

    /// The second one is what has to be kept, if the engine records that.
    pub fn ask(&mut self, unit: Unit, request: &Request, now: Moment) -> Result<(Outcome, Vec<Change>), String> {
        if let Request::Take { from: To::Destinations(names), .. } = request {
            if let Some((name, _)) = self.printers.iter().find(|(n, _)| names.contains(n)) {
                let why = format!("what is sent to {name} goes to a file");
                return Ok((Outcome::Done(Answer { data: Data::Refused(why), ..Answer::default() }), Vec::new()));
            }
        }
        let outcome = self.engine.ask(unit, request, now);
        let mut changes = self.engine.changes();
        self.print(&mut changes)?;
        Ok((outcome, changes))
    }

    /// Lets messages go on which were there at the start.
    pub(crate) fn move_on(&mut self, now: Moment) -> Result<Vec<Change>, String> {
        self.engine.move_on(now);
        let mut changes = self.engine.changes();
        self.print(&mut changes)?;
        Ok(changes)
    }

    /// Writes what was sent to files, as far as these are enabled.
    fn print(&mut self, changes: &mut Vec<Change>) -> Result<(), String> {
        for (name, printer) in &mut self.printers {
            let from = To::Destinations(vec![name.clone()]);
            while let Outcome::Done(Answer { data: Data::Message(m), .. }) =
                self.engine.ask(0, &Request::Take { from: from.clone(), waits: false }, Moment::default())
            {
                printer.show(&m).map_err(|e| format!("what is sent to {name} cannot be written: {e}"))?;
            }
        }
        changes.extend(self.engine.changes());
        Ok(())
    }
}

/// A message control system in the same process, for one program run.
pub struct Local {
    system: System,
    now: Moment,
    started: Option<Started>,
}

/// The only one.
const UNIT: Unit = 1;

impl Local {
    /// Files start anew. `now` is when the messages arrive which are put in
    /// before the program tells the time.
    pub fn new(configuration: &Configuration, now: Moment, started: Option<Started>) -> Result<Local, String> {
        Ok(Local { system: System::new(configuration, false)?, now, started })
    }

    /// Puts a message in before the program starts.
    pub fn put(&mut self, queue: From, source: &str, segments: Vec<Vec<u8>>, ends_group: bool) -> Result<(), String> {
        let request = Request::Put { to: queue, source: source.to_string(), segments, ends_group };
        match self.ask(request)?.data {
            Data::Refused(why) => Err(why),
            _ => Ok(()),
        }
    }

    /// What is left at the end, which nobody will ever get.
    pub fn left(&self) -> Vec<String> {
        let mut out: Vec<(String, usize)> = Vec::new();
        for (_, spot, _) in self.system.engine.messages() {
            let what = match spot {
                Spot::BeforeQueue(q) => format!("for the queue {}, which did not get in, as it or the terminal is disabled", shown(&q)),
                Spot::Queue(q) => format!("in the queue {}, which the program did not receive", shown(&q)),
                Spot::Destination(d) => format!("sent to {d}, which nobody took"),
                Spot::BeforeTerminal(t) => format!("from the terminal {t}, which did not get in, as it is disabled"),
                Spot::Terminal(t) => format!("from the terminal {t}, which the program did not receive"),
                Spot::ToTerminal(t) => format!("sent to the terminal {t}, which nobody took"),
            };
            match out.iter_mut().find(|(w, _)| *w == what) {
                Some((_, n)) => *n += 1,
                None => out.push((what, 1)),
            }
        }
        out.into_iter().map(|(what, n)| if n == 1 { format!("1 message {what}") } else { format!("{n} messages {what}") }).collect()
    }
}

impl Control for Local {
    fn ask(&mut self, request: Request) -> Result<Answer, String> {
        match self.system.ask(UNIT, &request, self.now)?.0 {
            Outcome::Done(answer) => Ok(answer),
            Outcome::Waits => Err("the program waits for a message, but there is none, and in this process nobody else can send one".into()),
        }
    }

    fn needs_time(&self) -> bool {
        true
    }

    fn set_time(&mut self, now: Moment) {
        self.now = now;
    }

    fn started(&self) -> Option<&Started> {
        self.started.as_ref()
    }
}

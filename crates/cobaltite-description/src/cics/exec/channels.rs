//! Channels and their containers: PUT, GET, MOVE and DELETE CONTAINER, and
//! CHANNEL of LINK, XCTL, RETURN, START and ASSIGN.
//!
//! After "Channels and containers" in the documentation of CICS: a program's
//! current channel is the one it was started with, and it can use that one, those
//! which its own link level made and DFHTRANSACTION. Those which a link level
//! made are gone when it is. LINK passes the channel itself, so the program which
//! called sees what was changed in it; START passes a copy.

use std::collections::BTreeMap;

use cobaltite_runtime::cics::{Command, Value};
use cobaltite_runtime::Decimal;

use super::{has, option, quoted, raised, wrong, Done, Executes};

/// The channel which all programs of the task can use.
const TRANSACTION: &str = "DFHTRANSACTION";

/// DFHVALUE(CHAR) and DFHVALUE(BIT).
const CHAR: i128 = 1019;
const BIT: i128 = 1020;

#[derive(Default)]
pub struct Channels {
    all: BTreeMap<u64, Channel>,
    next: u64,
}

struct Channel {
    name: String,
    /// The link level which made it, or `None` for DFHTRANSACTION.
    owner: Option<usize>,
    containers: BTreeMap<String, Container>,
}

pub struct Container {
    data: Vec<u8>,
    is_char: bool,
    /// The address of the copy which GET CONTAINER SET gave last.
    copy: Option<u64>,
}

/// A copy of a channel, which START passes to the task it starts.
pub struct Passed {
    name: String,
    containers: BTreeMap<String, Container>,
}

/// Whether a name of a channel or container has only what it can have. Those of PUT
/// CONTAINER cannot have `&` and `<`.
fn is_name(name: &str, for_put: bool) -> bool {
    let more: &[u8] = if for_put { b"" } else { b"&<" };
    let is_allowed = |b: u8| b.is_ascii_alphanumeric() || b"$@#/%?!:|\"=,;>.-_".contains(&b) || more.contains(&b);
    !name.is_empty() && name.len() <= 16 && name.bytes().all(is_allowed)
}

/// The commands of channels and containers.
pub trait Containers: Executes {
    fn channel_name(&self, id: u64) -> &str {
        &self.state().channels.all[&id].name
    }

    /// The channel of that name which the program can use.
    fn channel_named(&self, name: &str) -> Option<u64> {
        let level = self.link_level();
        let all = &self.state().channels.all;
        let current = self.current_channel().filter(|id| all[id].name == name);
        let is_it = |c: &Channel| c.name == name && (c.owner.is_none() || c.owner == level);
        current.or_else(|| all.iter().find(|(_, c)| is_it(c)).map(|(id, _)| *id))
    }

    /// The same, which is made if there is none, for a name which an option has.
    fn channel_for(&mut self, c: &Command<Self::Parts>, option_name: &str, for_put: bool) -> Done<Option<u64>> {
        let Some(name) = self.name_in(c, option_name)? else { return Ok(None) };
        if !is_name(&name, for_put) {
            return raised("CHANNELERR", 1);
        }
        if let Some(id) = self.channel_named(&name) {
            return Ok(Some(id));
        }
        let owner = if name == TRANSACTION { None } else { self.link_level() };
        let channels = &mut self.state_mut().channels;
        let id = channels.next;
        channels.next += 1;
        channels.all.insert(id, Channel { name, owner, containers: BTreeMap::new() });
        Ok(Some(id))
    }

    /// The channel which a command names and which has to be there, or the current one.
    fn channel_there(&self, c: &Command<Self::Parts>, option_name: &str) -> Done<u64> {
        match self.name_in(c, option_name)? {
            Some(name) => self.channel_named(&name).map_or_else(|| raised("CHANNELERR", 2), Ok),
            // Without one it would be a command of BTS.
            None => self.current_channel().map_or_else(|| raised("INVREQ", 4), Ok),
        }
    }

    fn container_name(&self, c: &Command<Self::Parts>, option_name: &str) -> Done<String> {
        Ok(self.name_in(c, option_name)?.expect("it has a container"))
    }

    fn container(&mut self, id: u64, name: &str) -> Done<&mut Container> {
        let containers = &mut self.state_mut().channels.all.get_mut(&id).expect("it is there").containers;
        containers.get_mut(name).map_or_else(|| raised("CONTAINERERR", 10), Ok)
    }

    /// Gives back the copy of GET CONTAINER SET.
    fn forget_copy(&mut self, copy: Option<u64>) {
        if let Some(address) = copy {
            self.give_back_copy(address);
        }
    }

    /// The channels which the link level made are gone, but `kept`.
    fn leave_channels(&mut self, level: usize, kept: Option<u64>) {
        let all = &self.state().channels.all;
        let gone: Vec<u64> = all.iter().filter(|(id, c)| c.owner == Some(level) && Some(**id) != kept).map(|(id, _)| *id).collect();
        for id in gone {
            let channel = self.state_mut().channels.all.remove(&id).expect("it is there");
            channel.containers.into_values().for_each(|c| self.forget_copy(c.copy));
        }
    }

    /// A copy of the channel as it is now.
    fn pass(&self, id: u64) -> Passed {
        let channel = &self.state().channels.all[&id];
        let copy = |c: &Container| Container { data: c.data.clone(), is_char: c.is_char, copy: None };
        Passed { name: channel.name.clone(), containers: channel.containers.iter().map(|(n, c)| (n.clone(), copy(c))).collect() }
    }

    /// All channels of the task are gone, and the next one starts with this one.
    fn new_channels(&mut self, passed: Option<Passed>) -> Option<u64> {
        let channels = &mut self.state_mut().channels;
        channels.all.clear();
        let Passed { name, containers } = passed?;
        let id = channels.next;
        channels.next += 1;
        // That of the first link level, which is gone with it.
        channels.all.insert(id, Channel { name, owner: Some(0), containers });
        Some(id)
    }

    /// The lines which tell what a channel has, for RETURN and START.
    fn told_containers(&self, id: Option<u64>) -> Vec<String> {
        let Some(id) = id else { return Vec::new() };
        self.state().channels.all[&id].containers.iter().map(|(name, c)| format!("{name} = {}", quoted(&c.data))).collect()
    }

    fn put_length(&mut self, c: &Command<Self::Parts>, length: usize) -> Done<()> {
        if let Some(Value::Number(n)) = option(c, "FLENGTH") {
            self.set_count(n, Decimal::new(length as i128, 0))?;
        }
        Ok(())
    }

    fn put_container(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let is_char = match self.count(c, "DATATYPE")? {
            None => None,
            Some(CHAR) => Some(true),
            Some(BIT) => Some(false),
            Some(_) => return raised("INVREQ", 32),
        };
        let id = match self.channel_for(c, "CHANNEL", true)?.or(self.current_channel()) {
            Some(id) => id,
            None => return raised("INVREQ", if is_char.is_some() { 1 } else { 4 }),
        };
        let name = self.container_name(c, "CONTAINER")?;
        if !is_name(&name, true) {
            return raised("CONTAINERERR", 18);
        }
        let length = match self.count(c, "FLENGTH")? {
            Some(n) if n < 0 => return raised("LENGERR", 1),
            Some(n) => n as usize,
            None => self.area_in(c, "FROM")?.unwrap_or(0),
        };
        let data = self.bytes(self.part_of(c, "FROM", length)?, length).to_vec();
        let containers = &mut self.state_mut().channels.all.get_mut(&id).expect("it is there").containers;
        match containers.get_mut(&name) {
            Some(old) if is_char.is_some_and(|x| x != old.is_char) => return raised("INVREQ", 33),
            Some(old) if has(c, "APPEND") => old.data.extend(data),
            Some(old) => old.data = data,
            None => {
                containers.insert(name, Container { data, is_char: is_char.unwrap_or(false), copy: None });
            }
        }
        Ok(())
    }

    fn get_container(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let id = self.channel_there(c, "CHANNEL")?;
        let name = self.container_name(c, "CONTAINER")?;
        let data = self.container(id, &name)?.data.clone();
        if has(c, "NODATA") {
            return self.put_length(c, data.len());
        }
        let offset = match self.count(c, "BYTEOFFSET")? {
            Some(n) if n.max(0) as usize >= data.len() => return raised("LENGERR", 12),
            Some(n) => Some(n.max(0) as usize),
            None => None,
        };
        let rest = &data[offset.unwrap_or(0)..];
        if let Some(Value::Target(pointer)) = option(c, "SET") {
            // It stays until the next GET SET of the container, or until it is gone.
            let Some((at, address)) = self.copy_storage(rest.len().max(1) as u128) else {
                return wrong(format!("not supported: {}, as it is not known whether there is room for it", c.text));
            };
            self.bytes_mut(at, rest.len()).copy_from_slice(rest);
            let old = self.container(id, &name)?.copy.replace(address);
            self.forget_copy(old);
            self.put_pointer(pointer, address)?;
            return self.put_length(c, rest.len());
        }
        let most = match self.count(c, "FLENGTH")? {
            Some(n) => n.max(0) as usize,
            None => self.area_in(c, "INTO")?.unwrap_or(0),
        };
        if offset.is_some() && rest.len() > most {
            return wrong(format!("not supported: {}, as the API reference does not say whether LENGERR is raised when BYTEOFFSET leaves more than there is room for", c.text));
        }
        let n = rest.len().min(most);
        let at = self.part_of(c, "INTO", n)?;
        self.bytes_mut(at, n).copy_from_slice(&rest[..n]);
        self.put_length(c, if offset.is_some() { n } else { data.len() })?;
        if rest.len() > most { raised("LENGERR", 11) } else { Ok(()) }
    }

    fn delete_container(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let id = self.channel_there(c, "CHANNEL")?;
        let name = self.container_name(c, "CONTAINER")?;
        self.container(id, &name)?;
        let gone = self.state_mut().channels.all.get_mut(&id).expect("it is there").containers.remove(&name).expect("it is there");
        self.forget_copy(gone.copy);
        Ok(())
    }

    fn move_container(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let from = self.channel_there(c, "CHANNEL")?;
        let to = match self.channel_for(c, "TOCHANNEL", false)?.or(self.current_channel()) {
            Some(id) => id,
            None => return raised("INVREQ", 4),
        };
        let (name, new_name) = (self.container_name(c, "CONTAINER")?, self.container_name(c, "AS")?);
        if !is_name(&new_name, false) {
            return raised("CONTAINERERR", 18);
        }
        self.container(from, &name)?;
        if from == to && name == new_name {
            return Ok(());
        }
        let mut moved = self.state_mut().channels.all.get_mut(&from).expect("it is there").containers.remove(&name).expect("it is there");
        self.forget_copy(moved.copy.take());
        let old = self.state_mut().channels.all.get_mut(&to).expect("it is there").containers.insert(new_name, moved);
        self.forget_copy(old.and_then(|o| o.copy));
        Ok(())
    }
}

impl<E: Executes + ?Sized> Containers for E {}

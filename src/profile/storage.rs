//! A locked, bounded replacement in one application directory.
//! Only a missing file counts as the first run. Corrupt saves stay untouched.

use std::io::{self, Read, Write};

use cap_std::fs_utf8::{Dir, OpenOptions};
use cap_tempfile::TempFile;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

const LIMIT: u64 = 4096;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record<T> {
    version: u32,
    value: T,
}

enum State {
    Ready,
    Unreadable(io::Error),
    Pending(io::Error),
}

pub(super) struct Slot {
    folder: io::Result<Dir>,
    name: &'static str,
    state: State,
}

/// A non-file, truncated record or unsupported version must survive a launch.
fn read<T: Default + DeserializeOwned>(dir: &Dir, name: &str) -> io::Result<T> {
    match dir.symlink_metadata(name) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(T::default()),
        Err(e) => return Err(e),
        Ok(md) if !md.is_file() => return Err(io::ErrorKind::InvalidData.into()),
        Ok(_) => (),
    }
    let mut bytes = Vec::new();
    dir.open(name)?.take(LIMIT + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).is_ok_and(|n| n > LIMIT) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let record: Record<T> = serde_json::from_slice(&bytes)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    if record.version != 1 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unknown save version",
        ));
    }
    Ok(record.value)
}

/// The lock covers the last read through replacement, including two open windows.
fn replace<T: Default + DeserializeOwned + Serialize>(
    dir: &Dir,
    name: &str,
    combine: impl FnOnce(T) -> T,
) -> io::Result<T> {
    let lock_name = format!("{}.lock", name.trim_end_matches(".json"));
    let lock = dir
        .open_with(
            lock_name,
            OpenOptions::new().read(true).write(true).create(true),
        )?
        .into_std();
    lock.try_lock().map_err(io::Error::from)?;
    let value = combine(read(dir, name)?);
    let bytes = serde_json::to_vec_pretty(&Record {
        version: 1,
        value: &value,
    })?;
    let mut file = TempFile::new(dir.as_cap_std())?;
    file.write_all(&bytes)?;
    file.as_file().sync_all()?;
    file.replace(name)?;
    Ok(value)
}

impl Slot {
    /// Open e.g. progress.json, pairing a session default with a visible diagnostic on failure.
    pub(super) fn load<T: Default + DeserializeOwned>(
        folder: io::Result<Dir>,
        name: &'static str,
    ) -> (Self, T) {
        let mut slot = Self {
            folder,
            name,
            state: State::Ready,
        };
        let value = match &slot.folder {
            Ok(dir) => match read(dir, name) {
                Ok(t) => t,
                Err(e) => {
                    slot.state = State::Unreadable(e);
                    T::default()
                }
            },
            Err(_) => T::default(),
        };
        (slot, value)
    }

    /// Save the current record, e.g. keep the larger of two completed prefixes.
    pub(super) fn save<T: Default + DeserializeOwned + Serialize>(
        &mut self,
        current: &mut T,
        merge: impl FnOnce(T, &T) -> T,
    ) {
        if matches!(self.state, State::Unreadable(_)) {
            return;
        }
        let Ok(folder) = &self.folder else {
            return;
        };
        match replace(folder, self.name, |earlier| merge(earlier, current)) {
            Ok(value) => {
                *current = value;
                self.state = State::Ready;
            }
            Err(e) => self.state = State::Pending(e),
        }
    }

    /// Only retry actual edits, e.g. after the other game releases its lock.
    pub(super) const fn pending(&self) -> bool { matches!(self.state, State::Pending(_)) }

    /// Use stable categories on screen without disclosing the player's home directory.
    pub(super) fn failure(&self) -> Option<io::ErrorKind> {
        match &self.state {
            State::Pending(e) | State::Unreadable(e) => Some(e.kind()),
            State::Ready => self.folder.as_ref().err().map(io::Error::kind),
        }
    }
}

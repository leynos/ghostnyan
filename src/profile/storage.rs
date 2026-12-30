//! A locked, bounded replacement in one application directory.
//! Only a missing file counts as the first run. Corrupt saves stay untouched.

use std::io::{self, Read, Write};

use cap_std::fs_utf8::{Dir, OpenOptions};
use cap_tempfile::TempFile;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use super::{Dialogue, Options, Progress};

const LIMIT: u64 = 4096;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record<T> {
    version: u32,
    value: T,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Dialogue", deny_unknown_fields)]
struct StoredDialogue {
    voice: bool,
    subtitles: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Options", deny_unknown_fields)]
struct OptionsWire {
    #[serde(with = "StoredDialogue")]
    dialogue: Dialogue,
    reduced: bool,
    flashes: bool,
    #[serde(default = "music_on")]
    music: bool,
}

/// Version-one saves predate the score toggle.
fn music_on() -> bool { Options::default().music }

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
struct StoredOptions {
    #[serde(with = "OptionsWire")]
    value: Options,
}

trait Persisted: Default + Copy {
    type Wire: Serialize + DeserializeOwned;
    fn decode(wire: Self::Wire) -> io::Result<Self>;
    fn encode(self) -> Self::Wire;
}

impl Persisted for Options {
    type Wire = StoredOptions;

    fn decode(wire: Self::Wire) -> io::Result<Self> { Ok(wire.value) }

    fn encode(self) -> Self::Wire { StoredOptions { value: self } }
}

impl Persisted for Progress {
    type Wire = usize;

    fn decode(wire: Self::Wire) -> io::Result<Self> {
        Self::try_from(wire).map_err(|message| io::Error::new(io::ErrorKind::InvalidData, message))
    }

    fn encode(self) -> Self::Wire { self.cleared() }
}

/// The command changes the live session even when publication fails.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SaveOutcome {
    Unchanged,
    Saved,
    SessionOnly(io::ErrorKind),
    Protected(io::ErrorKind),
}

/// Keep IO diagnoses available to presentation without carrying UI wording.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct SaveIssues {
    pub progress: Option<io::ErrorKind>,
    pub options: Option<io::ErrorKind>,
}

enum State {
    Ready,
    Unreadable(io::Error),
    Pending(io::Error),
}

struct Slot {
    folder: io::Result<Dir>,
    name: &'static str,
    state: State,
}

pub(super) struct Store {
    config: Slot,
    data: Slot,
}

/// A non-file, truncated record or unsupported version must survive a launch.
fn read<T: Persisted>(dir: &Dir, name: &str) -> io::Result<T> {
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
    let record: Record<T::Wire> = serde_json::from_slice(&bytes)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    if record.version != 1 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unknown save version",
        ));
    }
    T::decode(record.value)
}

/// The lock covers the last read through replacement, including two open windows.
fn replace<T: Persisted>(
    dir: &Dir,
    name: &str,
    combine: impl FnOnce(T) -> T,
    publish: impl FnOnce(TempFile<'_>, &str) -> io::Result<()>,
) -> io::Result<T> {
    let lock_name = format!("{}.lock", name.trim_end_matches(".json"));
    let lock = dir
        .open_with(
            lock_name,
            OpenOptions::new().read(true).write(true).create(true),
        )?
        .into_std();
    lock.try_lock().map_err(io::Error::from)?;
    let result = (|| {
        let value = combine(read(dir, name)?);
        let bytes = serde_json::to_vec_pretty(&Record {
            version: 1,
            value: value.encode(),
        })?;
        let mut file = TempFile::new(dir.as_cap_std())?;
        file.write_all(&bytes)?;
        file.as_file().sync_all()?;
        publish(file, name)?;
        Ok(value)
    })();
    let release = lock.unlock();
    match (result, release) {
        (Err(error), _) | (Ok(_), Err(error)) => Err(error),
        (Ok(value), Ok(())) => Ok(value),
    }
}

impl Slot {
    /// Open e.g. progress.json, pairing a session default with a visible diagnostic on failure.
    fn load<T: Persisted>(folder: io::Result<Dir>, name: &'static str) -> (Self, T) {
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
    fn save<T: Persisted>(
        &mut self,
        current: &mut T,
        merge: impl FnOnce(T, &T) -> T,
    ) -> SaveOutcome {
        if let State::Unreadable(e) = &self.state {
            return SaveOutcome::Protected(e.kind());
        }
        let folder = match &self.folder {
            Ok(folder) => folder,
            Err(e) => return SaveOutcome::SessionOnly(e.kind()),
        };
        match replace(
            folder,
            self.name,
            |earlier| merge(earlier, current),
            |file, name| file.replace(name),
        ) {
            Ok(value) => {
                *current = value;
                self.state = State::Ready;
                SaveOutcome::Saved
            }
            Err(e) => {
                let kind = e.kind();
                self.state = State::Pending(e);
                if kind == io::ErrorKind::InvalidData {
                    SaveOutcome::Protected(kind)
                } else {
                    SaveOutcome::SessionOnly(kind)
                }
            }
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

impl Store {
    /// Load independent application directories without interpreting their content as UI text.
    pub(super) fn open(
        data_dir: io::Result<Dir>,
        settings_dir: io::Result<Dir>,
    ) -> (Self, Progress, Options) {
        let (data, progress) = Slot::load(data_dir, "progress.json");
        let (config, options) = Slot::load(settings_dir, "options.json");
        (Self { config, data }, progress, options)
    }

    /// Persist one choice; a failed publication leaves the in-memory choice intact.
    pub(super) fn configure(&mut self, options: &mut Options) -> SaveOutcome {
        self.config.save(options, |_, session| *session)
    }

    /// Merge a won prefix with the latest record from another open window.
    pub(super) fn complete(&mut self, progress: &mut Progress) -> SaveOutcome {
        self.data.save(progress, |disk, session| disk.max(*session))
    }

    /// Retry only writes that failed after a valid read.
    pub(super) fn retry(&mut self, progress: &mut Progress, options: &mut Options) {
        if self.config.pending() {
            self.configure(options);
        }
        if self.data.pending() {
            self.complete(progress);
        }
    }

    pub(super) const fn progress_pending(&self) -> bool { self.data.pending() }

    /// Report independent save faults without treating invalid data as a missing first run.
    pub(super) fn issues(&self) -> SaveIssues {
        SaveIssues {
            progress: self.data.failure(),
            options: self.config.failure(),
        }
    }
}

impl super::Profile {
    /// Open separate platform data and settings directories at the composition boundary.
    pub fn open(data_dir: io::Result<Dir>, settings_dir: io::Result<Dir>) -> Self {
        let (store, progress, options) = Store::open(data_dir, settings_dir);
        Self {
            options,
            progress,
            store,
        }
    }
}

#[cfg(test)]
mod tests {
    //! Exercise publication failure after the new record has been flushed.

    use cap_tempfile::{ambient_authority, utf8::TempDir};

    use super::*;

    #[test]
    fn failed_replacement_preserves_last_committed_record() {
        let root = TempDir::new(ambient_authority()).expect("profile directory");
        let name = "progress.json";
        replace(
            &root,
            name,
            |_| Progress::try_from(4).expect("valid fixture prefix"),
            |file, path| file.replace(path),
        )
        .expect("initial record");
        let before = root.read(name).expect("published bytes");
        let error = replace(
            &root,
            name,
            |previous: Progress| {
                Progress::try_from(previous.cleared() + 1).expect("valid next fixture prefix")
            },
            |file, path| {
                assert_eq!(path, name, "replacement must target the existing record");
                assert!(
                    file.as_file().metadata()?.len() > 0,
                    "a nonempty candidate must reach publication"
                );
                Err(io::ErrorKind::PermissionDenied.into())
            },
        )
        .expect_err("failed publication should be reported");
        assert_eq!(
            error.kind(),
            io::ErrorKind::PermissionDenied,
            "keep the original error"
        );
        assert_eq!(
            root.read(name).expect("prior save"),
            before,
            "do not truncate the live file"
        );
        assert_eq!(
            read::<Progress>(&root, name)
                .expect("read prior record")
                .cleared(),
            4,
            "reopen the prior value"
        );
    }
}

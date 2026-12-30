//! Preserve deterministic trial fingerprints when recording changes to doors.

use super::Frame;

// The district-v1 fingerprint includes this representation. Omit an empty
// set of openings so established trials keep their original fingerprints.
// Destructure exhaustively so adding evidence forces a format decision.
impl std::fmt::Debug for Frame {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            command,
            selected,
            units,
            seen,
            openings,
            contacts,
            random,
            turn,
            defender,
            status,
            offline,
            smoke,
            cache,
            residents,
            events,
        } = self;
        let mut record = formatter.debug_struct("Frame");
        record
            .field("command", command)
            .field("selected", selected)
            .field("units", units)
            .field("seen", seen);
        if !openings.is_empty() {
            record.field("openings", openings);
        }
        record
            .field("contacts", contacts)
            .field("random", random)
            .field("turn", turn)
            .field("defender", defender)
            .field("status", status)
            .field("offline", offline)
            .field("smoke", smoke)
            .field("cache", cache)
            .field("residents", residents)
            .field("events", events)
            .finish()
    }
}

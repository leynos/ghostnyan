//! `GhostNyan` library support for the application crate.

/// Returns the generated application greeting.
///
/// # Examples
///
/// ```
/// use ghostnyan::greet;
///
/// assert_eq!(greet(), "Hello from GhostNyan!");
/// ```
#[must_use]
pub const fn greet() -> &'static str { "Hello from GhostNyan!" }

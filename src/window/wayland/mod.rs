//! Select the `WSLg` window backend by the actual compositor socket.

use std::path::{Path, PathBuf};

/// `XWayland` avoids a reported Weston crash with native windows on `WSLg` (#28).
pub(super) fn wslg_prefers_x11(
    read: impl Fn(&str) -> Option<String>,
    is_standard_socket: impl Fn(&Path) -> bool,
) -> bool {
    if read("GHOSTNYAN_NATIVE_WAYLAND").as_deref() == Some("1") {
        return false;
    }
    if !has_wslg_x11(&read) {
        return false;
    }
    selected_wayland_socket(&read).is_some_and(|socket| is_standard_socket(&socket))
}

/// Require both `WSLg` and an X server without a deliberately inherited socket.
fn has_wslg_x11(read: &impl Fn(&str) -> Option<String>) -> bool {
    let present = |key| read(key).is_some_and(|value| !value.is_empty());
    let under_wsl = present("WSL_DISTRO_NAME") || present("WSL_INTEROP");
    if !under_wsl {
        return false;
    }
    if !present("DISPLAY") {
        return false;
    }
    !present("WAYLAND_SOCKET")
}

/// Resolve the selected compositor against the configured runtime directory.
fn selected_wayland_socket(read: &impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let display = read("WAYLAND_DISPLAY").filter(|name| !name.is_empty())?;
    if Path::new(&display).is_absolute() {
        return Some(display.into());
    }
    read("XDG_RUNTIME_DIR")
        .filter(|runtime| !runtime.is_empty())
        .map(|runtime| Path::new(&runtime).join(display))
}

pub(super) fn standard_wslg_socket(socket: &Path) -> bool {
    same_socket(socket, Path::new("/mnt/wslg/runtime-dir/wayland-0"))
}

fn same_socket(socket: &Path, standard: &Path) -> bool {
    let Ok(canonical) = std::fs::canonicalize(standard) else {
        return false;
    };
    std::fs::canonicalize(socket).is_ok_and(|candidate| candidate == canonical)
}
#[cfg(test)]
mod tests;

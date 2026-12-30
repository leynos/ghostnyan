//! Preserve explicit connections and ordinary Linux desktops.

use std::{os::fd::AsRawFd, path::Path};

use cap_tempfile::{ambient_authority, utf8::TempDir};
use rstest::rstest;

use super::{same_socket, wslg_prefers_x11};

#[rstest]
#[case::default_displays(&[], true)]
#[case::standard_opt_out(&[("GHOSTNYAN_NATIVE_WAYLAND", "1")], false)]
#[case::absolute_socket(&[("WAYLAND_DISPLAY", "/mnt/wslg/runtime-dir/wayland-0")], true)]
#[case::interop_only(&[("WSL_DISTRO_NAME", ""), ("WSL_INTEROP", "/run/WSL/1_interop")], true)]
#[case::ordinary_linux(&[("WSL_DISTRO_NAME", "")], false)]
#[case::no_x_server(&[("DISPLAY", "")], false)]
#[case::custom_compositor(&[("WAYLAND_DISPLAY", "nested")], false)]
#[case::explicit_native_default_name(&[
    ("XDG_RUNTIME_DIR", "/run/user/1000/nested"),
    ("GHOSTNYAN_NATIVE_WAYLAND", "1"),
], false)]
#[case::nested_default_name(&[("XDG_RUNTIME_DIR", "/run/user/1000/nested")], false)]
#[case::inherited_socket(&[("WAYLAND_SOCKET", "7")], false)]
#[case::x11_only(&[("WAYLAND_DISPLAY", "")], false)]
fn display_selection(#[case] overrides: &[(&str, &str)], #[case] expected: bool) {
    let defaults = [
        ("WSL_DISTRO_NAME", "Fedora"),
        ("DISPLAY", ":0"),
        ("WAYLAND_DISPLAY", "wayland-0"),
        ("XDG_RUNTIME_DIR", "/mnt/wslg/runtime-dir"),
    ];
    let actual = wslg_prefers_x11(
        |key| {
            overrides
                .iter()
                .chain(&defaults)
                .find_map(|&(name, value)| (name == key).then(|| value.into()))
        },
        |socket| socket == Path::new("/mnt/wslg/runtime-dir/wayland-0"),
    );
    assert_eq!(actual, expected, "WSLg display choice with {overrides:?}");
}

#[test]
fn matching_name_resolves_symlinks_but_respects_a_custom_socket() {
    let root = TempDir::new(ambient_authority()).expect("socket fixture root");
    root.create_dir("standard").expect("standard runtime");
    root.create_dir("nested").expect("custom runtime");
    root.write("standard/wayland-0", b"socket")
        .expect("standard socket stand-in");
    root.write("nested/wayland-0", b"different socket")
        .expect("custom socket stand-in");
    let base = format!("/proc/self/fd/{}", root.as_cap_std().as_raw_fd());
    let standard = Path::new(&base).join("standard/wayland-0");
    let nested = Path::new(&base).join("nested");
    let read = |key: &str| match key {
        "WSL_DISTRO_NAME" => Some("Fedora".into()),
        "DISPLAY" => Some(":0".into()),
        "WAYLAND_DISPLAY" => Some("wayland-0".into()),
        "XDG_RUNTIME_DIR" => Some(nested.to_string_lossy().into_owned()),
        _ => None,
    };
    assert!(
        !wslg_prefers_x11(read, |socket| same_socket(socket, &standard)),
        "a distinct compositor with the same socket name keeps Wayland"
    );
    root.remove_file("nested/wayland-0")
        .expect("remove custom fixture");
    root.symlink("../standard/wayland-0", "nested/wayland-0")
        .expect("link to standard fixture");
    assert!(
        wslg_prefers_x11(read, |socket| same_socket(socket, &standard)),
        "a symlink to the WSLg socket selects X11"
    );
}

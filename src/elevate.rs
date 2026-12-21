// SPDX-License-Identifier: GPL-3.0-only

use std::env;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::spawn_detached::spawn_detached;

const FORWARDED_ENV_VARS: &[&str] = &[
    "XDG_RUNTIME_DIR",
    "WAYLAND_DISPLAY",
    "DISPLAY",
    "XAUTHORITY",
    "XDG_SESSION_TYPE",
    "XDG_CURRENT_DESKTOP",
    "XDG_SESSION_DESKTOP",
    "LANG",
    "LC_ALL",
    "LC_MESSAGES",
];

pub fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

fn program_path(name: &str, system_path: &str) -> PathBuf {
    let system = PathBuf::from(system_path);
    if system.is_file() {
        system
    } else {
        PathBuf::from(name)
    }
}

pub fn build_command(
    exe: &Path,
    dir: &Path,
    get_env: &dyn Fn(&str) -> Option<OsString>,
) -> Command {
    let pkexec = program_path("pkexec", "/usr/bin/pkexec");
    let env_program = program_path("env", "/usr/bin/env");

    let mut command = Command::new(pkexec);
    command.arg(env_program);
    for name in FORWARDED_ENV_VARS {
        if let Some(value) = get_env(name) {
            let mut assignment = OsString::from(name);
            assignment.push("=");
            assignment.push(value);
            command.arg(assignment);
        }
    }
    command.arg(exe).arg("--no-daemon").arg(dir);
    command
}

pub fn open_as_admin(dir: &Path) -> io::Result<()> {
    let exe = env::current_exe()?;
    let mut command = build_command(&exe, dir, &|name| env::var_os(name));
    spawn_detached(&mut command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_command_forwards_allowlisted_env_only() {
        let command = build_command(
            Path::new("/usr/bin/files-rsdev"),
            Path::new("/etc"),
            &|name| match name {
                "WAYLAND_DISPLAY" => Some(OsString::from("wayland-0")),
                "LANG" => Some(OsString::from("es_ES.UTF-8")),
                "DBUS_SESSION_BUS_ADDRESS" => Some(OsString::from("unix:path=/run/user/1000/bus")),
                _ => None,
            },
        );

        let args: Vec<String> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();

        assert_eq!(
            args,
            vec![
                program_path("env", "/usr/bin/env")
                    .to_string_lossy()
                    .into_owned(),
                "WAYLAND_DISPLAY=wayland-0".to_string(),
                "LANG=es_ES.UTF-8".to_string(),
                "/usr/bin/files-rsdev".to_string(),
                "--no-daemon".to_string(),
                "/etc".to_string(),
            ]
        );
    }

    #[test]
    fn build_command_keeps_path_with_spaces_as_single_argument() {
        let command = build_command(
            Path::new("/usr/bin/files-rsdev"),
            Path::new("/mnt/My Files/System Folder"),
            &|_| None,
        );

        let args: Vec<OsString> = command.get_args().map(|arg| arg.to_os_string()).collect();

        assert_eq!(args[args.len() - 3], OsString::from("/usr/bin/files-rsdev"));
        assert_eq!(args[args.len() - 2], OsString::from("--no-daemon"));
        assert_eq!(
            args[args.len() - 1],
            OsString::from("/mnt/My Files/System Folder")
        );
    }
}

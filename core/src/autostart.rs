//! Whether Fleck starts with the session, as an XDG autostart entry.
//!
//! A reminder can only fire if something is running, so Fleck offers to wait
//! in the background. Installing Fleck does not arrange that - a notes app has
//! no business adding a login process for someone who never set a reminder -
//! so the entry is written here, when the user asks for it, and removed when
//! they stop asking.
//!
//! The file is the one the packaging used to install, built here rather than
//! copied so there is one description of it and no data file to find at
//! runtime.

use std::path::{Path, PathBuf};

/// The application id, which is also the entry's file name.
pub const APP_ID: &str = "io.github.joelebukatobi.Fleck";

/// Where the entry goes, under a config directory (`XDG_CONFIG_HOME`, or
/// `~/.config`). The desktop reads every `.desktop` file in there at login.
#[must_use]
pub fn path(config_home: &Path) -> PathBuf {
    config_home
        .join("autostart")
        .join(format!("{APP_ID}-autostart.desktop"))
}

/// The entry itself. `exec` is the command the session runs - Fleck with
/// `--background`, which opens no windows and waits to fire reminders.
#[must_use]
pub fn entry(exec: &str) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Fleck reminders\n\
         Comment=Waits in the background to remind you\n\
         Exec={exec} --background\n\
         Icon={APP_ID}\n\
         Terminal=false\n\
         NoDisplay=true\n\
         X-GNOME-Autostart-enabled=true\n"
    )
}

/// Whether Fleck is set to start with the session.
#[must_use]
pub fn enabled(config_home: &Path) -> bool {
    path(config_home).is_file()
}

/// Starts Fleck with the session, or stops it. Writing the entry twice is
/// harmless, and so is removing one that was never there.
pub fn set(config_home: &Path, exec: &str, enabled: bool) -> std::io::Result<()> {
    let path = path(config_home);
    if !enabled {
        return match std::fs::remove_file(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            other => other,
        };
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, entry(exec))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entry_runs_fleck_with_no_windows() {
        let entry = entry("/usr/bin/fleck");

        assert!(
            entry.contains("Exec=/usr/bin/fleck --background"),
            "{entry}"
        );
        assert!(entry.starts_with("[Desktop Entry]"));
        assert!(entry.ends_with('\n'), "a desktop entry ends in a newline");
    }

    #[test]
    fn it_goes_where_the_desktop_looks_for_it() {
        assert_eq!(
            path(Path::new("/home/someone/.config")),
            Path::new(
                "/home/someone/.config/autostart/io.github.joelebukatobi.Fleck-autostart.desktop"
            )
        );
    }

    #[test]
    fn turning_it_on_writes_the_entry_and_off_removes_it() {
        let tmp = tempfile::tempdir().unwrap();

        assert!(!enabled(tmp.path()), "nothing is written until asked");

        set(tmp.path(), "fleck", true).unwrap();
        assert!(enabled(tmp.path()));
        assert!(std::fs::read_to_string(path(tmp.path()))
            .unwrap()
            .contains("--background"));

        set(tmp.path(), "fleck", false).unwrap();
        assert!(!enabled(tmp.path()));
    }

    #[test]
    fn turning_it_off_when_it_is_already_off_is_not_an_error() {
        let tmp = tempfile::tempdir().unwrap();

        assert!(set(tmp.path(), "fleck", false).is_ok());
    }

    #[test]
    fn turning_it_on_twice_leaves_one_entry() {
        let tmp = tempfile::tempdir().unwrap();

        set(tmp.path(), "fleck", true).unwrap();
        set(tmp.path(), "fleck", true).unwrap();

        assert!(enabled(tmp.path()));
        let entries: Vec<_> = std::fs::read_dir(tmp.path().join("autostart"))
            .unwrap()
            .collect();
        assert_eq!(entries.len(), 1);
    }
}

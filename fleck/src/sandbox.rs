//! A guard on the one habit that breaks Fleck inside a Flatpak: reaching for
//! a program that is on the developer's machine but not in the runtime.
//!
//! Fleck ships as a Flatpak, where `/usr` is the freedesktop runtime and not
//! this system. `pw-record` and `pw-play` were how dictation and the alarm
//! worked for months; neither exists in there, so both were silent in the
//! sandbox and nothing said so until someone built the package. Audio now
//! goes through `audio`, downloads through `ureq`, and this test is what
//! keeps it that way - the mistake fails CI on the commit that makes it,
//! rather than weeks later.

/// The files allowed to spawn a process, and why. Only the tests below read
/// it; the rule it describes is the whole point of the module.
#[cfg(test)]
const ALLOWED: [(&str, &str); 1] = [(
    "applet.rs",
    "the applet starts Fleck itself, which is the same binary and so is \
     inside the sandbox with it",
)];

/// Every Rust file in this crate and in `fleck-core`.
#[cfg(test)]
fn sources() -> Vec<std::path::PathBuf> {
    fn walk(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, found);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                found.push(path);
            }
        }
    }

    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crate sits in the workspace")
        .to_path_buf();
    let mut found = Vec::new();
    for crate_dir in ["fleck/src", "core/src"] {
        walk(&crates.join(crate_dir), &mut found);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing shells out to another program, bar the exceptions in `ALLOWED`.
    ///
    /// A binary that exists here need not exist in the Flatpak runtime, and a
    /// missing one fails at the moment a user reaches for the feature - not at
    /// build time, and not on this machine at all.
    #[test]
    fn fleck_does_not_shell_out() {
        let mut offenders = Vec::new();
        for path in sources() {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default()
                .to_string();
            if ALLOWED.iter().any(|(allowed, _)| *allowed == name) {
                continue;
            }
            let Ok(source) = std::fs::read_to_string(&path) else {
                continue;
            };
            for (number, line) in source.lines().enumerate() {
                // This file names the thing it forbids, in prose and in the
                // test below; neither is a call.
                if name == "sandbox.rs" {
                    continue;
                }
                if line.contains("process::Command") {
                    offenders.push(format!("{name}:{}: {}", number + 1, line.trim()));
                }
            }
        }

        assert!(
            offenders.is_empty(),
            "Fleck ships as a Flatpak, where the runtime is not this machine: \
             a spawned program may simply not be there. Do it in-process, or \
             add the file to `ALLOWED` with a reason.\n{}",
            offenders.join("\n")
        );
    }

    /// Every exception carries a reason, so the list cannot quietly grow.
    #[test]
    fn every_exception_says_why() {
        for (file, reason) in ALLOWED {
            assert!(reason.len() > 20, "{file} needs a reason, not a shrug");
        }
    }
}

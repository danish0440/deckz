//! macOS: notice when DeckZ runs from somewhere Finder can't make it the default app (#1305).
//!
//! Finder's Get Info › Change All records the app by its path. An app started from the mounted
//! disk image, or from Downloads while it is still quarantined, runs from a read-only `/Volumes/…`
//! path or from a random, temporary App Translocation path that is gone once the app quits. Open
//! With still works for a single file, but Change All fails with "You can't change the item …
//! to always open in the selected application (error code 2)". Copying the app to Applications
//! avoids it, so the app says so instead of leaving the user guessing.

use std::path::Path;

/// Where the running app lives, when that blocks making it the default for a file type.
#[derive(Debug, PartialEq, Eq)]
pub enum Misplaced {
    /// Started from a mounted volume: the disk image, or any other volume that can be ejected
    /// (an external or network drive).
    Volume,
    /// Gatekeeper's App Translocation: a quarantined app run from Downloads or the like.
    Translocated,
}

impl Misplaced {
    /// The status-bar text: what is wrong and what to do about it.
    pub fn message(&self) -> &'static str {
        match self {
            Self::Volume => {
                "DeckZ is running from a mounted volume or disk image: drag it to Applications, eject the volume and reopen it to make it the default app"
            }
            Self::Translocated => "DeckZ is running from a temporary location: move it to Applications and reopen it to make it the default app",
        }
    }
}

/// Classify the path of the running executable (`…/DeckZ.app/Contents/MacOS/DeckZ`).
pub fn check(exe: &Path) -> Option<Misplaced> {
    let s = exe.to_str()?;
    if s.contains("/AppTranslocation/") {
        Some(Misplaced::Translocated)
    } else if s.starts_with("/Volumes/") {
        Some(Misplaced::Volume)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The verdict for an executable path.
    fn exe(p: &str) -> Option<Misplaced> {
        check(Path::new(p))
    }

    #[test]
    /// A disk image or any other mounted volume is no place to make an app the default from.
    fn a_mounted_volume_is_misplaced() {
        assert_eq!(exe("/Volumes/DeckZ/DeckZ.app/Contents/MacOS/DeckZ"), Some(Misplaced::Volume));
    }

    #[test]
    /// Gatekeeper's temporary App Translocation path is misplaced.
    fn a_translocated_app_is_misplaced() {
        let p = "/private/var/folders/ab/xyz/T/AppTranslocation/6F1B/d/DeckZ.app/Contents/MacOS/DeckZ";
        assert_eq!(exe(p), Some(Misplaced::Translocated));
    }

    #[test]
    /// Applications folders and a development build raise no hint.
    fn installed_apps_are_fine() {
        assert_eq!(exe("/Applications/DeckZ.app/Contents/MacOS/DeckZ"), None);
        assert_eq!(exe("/Users/a/Applications/DeckZ.app/Contents/MacOS/DeckZ"), None);
        assert_eq!(exe("/Users/a/src/deckz/target/release/deckz"), None);
    }

    #[test]
    /// Each case tells the user where to move the app.
    fn every_case_has_advice() {
        for m in [Misplaced::Volume, Misplaced::Translocated] {
            assert!(m.message().contains("Applications"));
        }
    }
}

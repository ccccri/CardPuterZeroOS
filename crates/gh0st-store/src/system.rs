// [fork begin] New file: the apps the image ships, for the Store's System
// view (docs/store.md, System apps).
//! The apps the image ships. They are not in M5's catalog, so the Store
//! keeps their names and words here. What may be removed is decided by
//! `gh0st_core::store::SYSTEM_PACKAGES`, which the root helper reads too.

use gh0st_core::store;

/// What the user may do with one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A package of its own: open, hide, reinstall or delete.
    Removable,
    /// Stays on the device: open or hide.
    BuiltIn,
    /// Gh0st OS needs it, or it keeps something others need: open only.
    Protected,
}

pub struct SysApp {
    /// The `.desktop` file's stem, which opens it.
    pub stem: &'static str,
    /// The Debian package it comes in.
    pub package: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    /// A few words under its name.
    pub what: &'static str,
    /// Its page's text.
    pub about: &'static str,
    /// What the removal question says stays. Empty if not removable.
    pub keeps: &'static str,
    pub builtin: bool,
    pub protected: bool,
}

impl SysApp {
    pub fn kind(&self) -> Kind {
        if self.protected {
            Kind::Protected
        } else if !self.builtin && store::is_system_package(self.package) {
            Kind::Removable
        } else {
            Kind::BuiltIn
        }
    }

    /// The `.desktop` file's name, which home's settings are keyed by.
    pub fn file(&self) -> String {
        format!("{}.desktop", self.stem)
    }
}

const fn app(
    stem: &'static str,
    package: &'static str,
    icon: &'static str,
    name: &'static str,
    what: &'static str,
    about: &'static str,
) -> SysApp {
    SysApp {
        stem,
        package,
        icon,
        name,
        what,
        about,
        keeps: "",
        builtin: true,
        protected: false,
    }
}

const fn removable(mut a: SysApp, keeps: &'static str) -> SysApp {
    a.builtin = false;
    a.keeps = keeps;
    a
}

const fn protected(mut a: SysApp) -> SysApp {
    a.protected = true;
    a
}

/// In the order the list shows them.
pub const APPS: &[SysApp] = &[
    app(
        "terminal",
        "gh0st-term",
        "square-terminal",
        "Terminal",
        "Command line of the device",
        "Can't be removed: apps made for a terminal run inside it.",
    ),
    removable(
        app(
            "camera",
            "gh0st-camera",
            "camera",
            "Camera",
            "Takes photos and videos",
            "Takes photos and videos with the CardputerZero camera.",
        ),
        "Your photos and videos stay.",
    ),
    removable(
        app(
            "media",
            "gh0st-media",
            "images",
            "Media",
            "Pictures, video and music",
            "Shows pictures, and plays video and music.",
        ),
        "Your pictures and music stay.",
    ),
    removable(
        app(
            "recorder",
            "m5cardputerzero-recorder",
            "mic",
            "Recorder",
            "Records sound, by M5Stack",
            "M5Stack's app that records sound from the microphone.",
        ),
        "Your recordings stay.",
    ),
    app(
        "files",
        "gh0st",
        "folder",
        "Files",
        "Browses files and servers",
        "Part of the system package, so it can't be removed by itself.",
    ),
    app(
        "text",
        "gh0st",
        "file-text",
        "Text",
        "Edits text and code",
        "Part of the system package, so it can't be removed by itself.",
    ),
    app(
        "keyboard",
        "gh0st",
        "keyboard",
        "Keyboard",
        "Types on a computer or phone",
        "Part of the system package, so it can't be removed by itself.",
    ),
    protected(app(
        "keyring",
        "gh0st",
        "key-round",
        "Keyring",
        "Keeps passwords, locked",
        "Other apps keep passwords in it. It can't be removed or hidden.",
    )),
    protected(app(
        "settings",
        "gh0st",
        "settings",
        "Settings",
        "Wi-Fi, screen, sound and more",
        "Gh0st OS needs it. It can't be removed or hidden.",
    )),
    protected(app(
        "update",
        "gh0st",
        "refresh-cw",
        "Updates",
        "Updates Gh0st OS and apps",
        "Gh0st OS needs it. It can't be removed or hidden.",
    )),
    protected(app(
        "store",
        "gh0st",
        "shopping-bag",
        "Store",
        "Installs and removes apps",
        "Gh0st OS needs it. It can't be removed or hidden.",
    )),
];

/// The system app that is `package`, if only one is: `gh0st` holds many.
pub fn by_package(package: &str) -> Option<&'static SysApp> {
    APPS.iter()
        .find(|a| a.package == package && package != "gh0st")
}

/// What the device has of one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// The installed package's version. None: removed.
    pub version: Option<String>,
    /// Not on home.
    pub hidden: bool,
}

/// Each app's version from dpkg's status file, in [`APPS`]'s order.
pub fn versions() -> Vec<Option<String>> {
    let status = std::fs::read_to_string(store::dpkg_status()).unwrap_or_default();
    let have = store::installed(&status, |n| APPS.iter().any(|a| a.package == n));
    APPS.iter().map(|a| have.get(a.package).cloned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_fixed_list_is_removable_and_all_of_it_shows() {
        let removable: Vec<&str> = APPS
            .iter()
            .filter(|a| a.kind() == Kind::Removable)
            .map(|a| a.package)
            .collect();
        assert_eq!(removable, store::SYSTEM_PACKAGES);
        for a in APPS {
            assert_eq!(
                a.keeps.is_empty(),
                a.kind() != Kind::Removable,
                "{}",
                a.name
            );
        }
    }

    #[test]
    fn the_terminal_stays() {
        let t = &APPS[0];
        assert_eq!((t.stem, t.kind()), ("terminal", Kind::BuiltIn));
        assert!(!store::is_system_package(t.package));
    }
}
// [fork end]

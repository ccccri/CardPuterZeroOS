//! A headset's volume and playback buttons, read raw. Its consumer-control
//! node is another evdev device, not the keyboard: the shell follows it
//! coming and going with inotify and never grabs it.

use crate::evdev::Device;
use crate::pointer::{INPUT_DIR, is_event, watch_dir};
use std::os::fd::{AsRawFd, RawFd};
use std::path::{Path, PathBuf};

/// The keys the shell acts on: mute, volume and the transport keys.
pub const CODES: &[u16] = &[113, 114, 115, 163, 164, 165, 166];

/// One key from a headset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub code: u16,
    pub value: i32,
    /// The device sends one central button and no separate next, previous
    /// or stop: the shell gives it short, double and long meanings.
    pub gesture: bool,
}

struct Open {
    dev: Device,
    gesture: bool,
}

pub struct MediaKeys {
    /// The keyboard's node, never opened here.
    keyboard: Option<PathBuf>,
    devs: Vec<Open>,
    /// inotify on `/dev/input`, while open.
    watch: Option<std::fs::File>,
}

impl MediaKeys {
    pub fn new(keyboard: Option<&Path>) -> MediaKeys {
        MediaKeys {
            keyboard: keyboard.and_then(|k| std::fs::canonicalize(k).ok()),
            devs: Vec::new(),
            watch: None,
        }
    }

    /// Opens every consumer device there is now, and the watch for more.
    pub fn open(&mut self) {
        // The watch first: a device that comes during the scan is still
        // seen.
        self.watch = watch_dir(Path::new(INPUT_DIR));
        let Ok(rd) = std::fs::read_dir(INPUT_DIR) else {
            return;
        };
        let mut paths: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| is_event(p))
            .collect();
        paths.sort();
        for p in paths {
            self.add(&p);
        }
    }

    pub fn close(&mut self) {
        self.devs.clear();
        self.watch = None;
    }

    fn add(&mut self, path: &Path) {
        if self.devs.iter().any(|d| d.dev.path == path) {
            return;
        }
        let real = std::fs::canonicalize(path).ok();
        if real.is_some() && real == self.keyboard {
            return;
        }
        // Not ours to read yet (udev sets its group a moment later), or not
        // a consumer device: the watch's IN_ATTRIB tries again.
        if let Ok(dev) = Device::open(path)
            // A keyboard node has letters, and the shell's own app
            // keyboards do too: taking one would echo the keys it types.
            && !dev.has_keys(&[30])
            && dev.has_keys(CODES)
        {
            let gesture = dev.has_keys(&[164]) && !dev.has_keys(&[163, 165, 166]);
            self.devs.push(Open { dev, gesture });
        }
    }

    fn remove(&mut self, i: usize) {
        self.devs.remove(i);
    }

    /// The fds to poll: each device, then the watch.
    pub fn fds(&self, out: &mut Vec<RawFd>) {
        out.extend(self.devs.iter().map(|d| d.dev.fd()));
        out.extend(self.watch.as_ref().map(|w| w.as_raw_fd()));
    }

    /// `fd` polled with `revents`: read all it has, so poll doesn't wake for
    /// it again. What it sends goes to `out`.
    pub fn ready(&mut self, fd: RawFd, revents: i16, out: &mut Vec<Event>) {
        if self.watch.as_ref().is_some_and(|w| w.as_raw_fd() == fd) {
            self.read_watch();
            return;
        }
        let Some(i) = self.devs.iter().position(|d| d.dev.fd() == fd) else {
            return;
        };
        let mut keys = Vec::new();
        let alive = self.devs[i].dev.read_keys_alive(&mut keys);
        let gesture = self.devs[i].gesture;
        out.extend(
            keys.into_iter()
                .filter(|(c, _)| CODES.contains(c))
                .map(|(code, value)| Event {
                    code,
                    value,
                    gesture,
                }),
        );
        let hung = revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL) != 0;
        if !alive || hung {
            self.remove(i);
        }
    }

    #[cfg(target_os = "linux")]
    fn read_watch(&mut self) {
        use std::io::Read;
        use std::os::unix::ffi::OsStrExt;
        let mut buf = [0u8; 4096];
        let head = std::mem::size_of::<libc::inotify_event>();
        loop {
            let Some(w) = self.watch.as_mut() else {
                return;
            };
            let n = match w.read(&mut buf) {
                Ok(n) if n > 0 => n,
                _ => return,
            };
            let mut at = 0;
            while at + head <= n {
                // SAFETY: the kernel writes whole inotify_event headers; read
                // unaligned from the byte buffer.
                let ev: libc::inotify_event =
                    unsafe { std::ptr::read_unaligned(buf[at..].as_ptr().cast()) };
                let name_end = (at + head + ev.len as usize).min(n);
                let raw = &buf[at + head..name_end];
                let name = &raw[..raw.iter().position(|&b| b == 0).unwrap_or(raw.len())];
                at = name_end;
                let path = Path::new(INPUT_DIR).join(std::ffi::OsStr::from_bytes(name));
                if !is_event(&path) {
                    continue;
                }
                if ev.mask & libc::IN_DELETE != 0 {
                    if let Some(i) = self.devs.iter().position(|d| d.dev.path == path) {
                        self.remove(i);
                    }
                } else {
                    self.add(&path);
                }
            }
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn read_watch(&mut self) {}

    /// How many devices are open: for tests and the log.
    pub fn count(&self) -> usize {
        self.devs.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_consumer_keys_are_taken() {
        assert!(CODES.contains(&163));
        assert!(CODES.contains(&115));
        assert!(!CODES.contains(&30));
    }
}

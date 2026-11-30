//! [fork] New file. The boot animation, `gh0st splash`, and the handover to
//! the shell (docs/boot-splash.md).
//!
//! The program draws from the moment the panel exists. It does not guess how
//! long the boot is: the shell says when its first frame is ready, and plays
//! the way out itself, since it has that frame's pixels.
//!
//! On the socket the shell writes `ready` and reads `done <step>`, the step
//! on the glass, or `done -` if nothing was drawn. The program stops drawing
//! before it answers.

use gh0st_core::{config, rt};
use gh0st_ui::display::{Display, Frames};
use gh0st_ui::fb::Framebuffer;
use gh0st_ui::splash::{MIN_MS, OUT_MS, STEP_MS, frame, reveal};
use gh0st_ui::theme::{self, PANEL_OFF};
use gh0st_ui::{Canvas, Color};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const SOCKET: &str = "/run/gh0st-splash/sock";
/// Another socket: how a test or a sim reaches the program.
pub const SOCKET_ENV: &str = "GH0ST_SPLASH_SOCK";
/// How long the shell waits for the answer: the least the animation shows,
/// and room. Past this it draws as if there were no animation.
const REPLY_MS: u64 = MIN_MS + 1_500;
/// How long the panel is looked for again while it is missing. Only until it
/// appears, and only at boot.
const LOOK_MS: u64 = 50;
/// The longest line read from the socket.
const LINE_MAX: usize = 32;

/// How long things may take. The tests shorten them.
#[derive(Clone, Copy)]
pub struct Limits {
    /// The least the animation shows, from its first frame.
    pub min_ms: u64,
    /// With no word by then, it stops moving and leaves the screen be, so a
    /// boot that hangs does not hide behind an animation.
    pub max_ms: u64,
}

pub const LIMITS: Limits = Limits {
    min_ms: MIN_MS,
    max_ms: 30_000,
};

/// Where the shell looks for the animation. A sim only when told.
pub fn socket(sim: bool) -> Option<PathBuf> {
    match std::env::var_os(SOCKET_ENV) {
        Some(p) => Some(p.into()),
        None if sim => None,
        None => Some(SOCKET.into()),
    }
}

/// The shell's end: says it is ready and waits for the animation to stop.
/// The step it left on the glass, or None: no animation, nothing was drawn,
/// or no answer in time.
pub fn hand_over(path: &Path) -> Option<u32> {
    let mut s = UnixStream::connect(path).ok()?;
    s.set_read_timeout(Some(Duration::from_millis(REPLY_MS)))
        .ok()?;
    s.write_all(b"ready\n").ok()?;
    let mut line = String::new();
    BufReader::new((&s).take(LINE_MAX as u64))
        .read_line(&mut line)
        .ok()?;
    line.trim().strip_prefix("done ")?.parse().ok()
}

/// Plays the way out from the loop's step `step` onto `next`, a frame as
/// fast as the panel takes them. `next` itself is not flushed: the caller's
/// next flush does that.
pub fn play_out(display: &mut dyn Display, next: &Canvas, accent: Color, step: u32) {
    let mut c = Canvas::new(next.width(), next.height());
    let start = rt::now_ms();
    loop {
        let t = rt::now_ms().saturating_sub(start);
        if t >= OUT_MS {
            return;
        }
        reveal(&mut c, next, accent, step, t);
        display.flush(&c, c.bounds());
        if !display.present() {
            std::thread::sleep(Duration::from_millis(30));
        }
    }
}

/// A connection that has not finished its line.
struct Caller {
    stream: UnixStream,
    line: Vec<u8>,
}

enum Heard {
    Ready,
    Wait,
    Drop,
}

impl Caller {
    fn read(&mut self) -> Heard {
        let mut buf = [0u8; LINE_MAX];
        match self.stream.read(&mut buf) {
            Ok(0) => Heard::Drop,
            Ok(n) => {
                self.line.extend_from_slice(&buf[..n]);
                if self.line == b"ready\n" {
                    Heard::Ready
                } else if self.line.len() >= LINE_MAX || self.line.contains(&b'\n') {
                    Heard::Drop
                } else {
                    Heard::Wait
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => Heard::Wait,
            Err(_) => Heard::Drop,
        }
    }
}

/// The animation on the glass.
struct Shown {
    display: Box<dyn Display>,
    canvas: Canvas,
    accent: Color,
    /// When the first frame went out.
    since: u64,
    /// Steps gone by since then.
    step: u64,
}

/// Draws the animation until a caller on `listener` is ready, or too long
/// has passed. `open` gives the panel once there is one.
pub fn serve(
    listener: &UnixListener,
    mut open: impl FnMut() -> Option<(Box<dyn Display>, Canvas)>,
    accent: impl Fn() -> Color,
    limits: Limits,
) -> std::io::Result<()> {
    listener.set_nonblocking(true)?;
    let start = rt::now_ms();
    let end = start + limits.max_ms;
    let mut shown: Option<Shown> = None;
    let mut caller: Option<Caller> = None;
    let mut ready: Option<UnixStream> = None;
    loop {
        let now = rt::now_ms();
        match &mut shown {
            None => {
                if let Some((mut display, mut canvas)) = open() {
                    let accent = accent();
                    frame(&mut canvas, accent, 0);
                    display.flush_all(&canvas);
                    shown = Some(Shown {
                        display,
                        canvas,
                        accent,
                        since: now,
                        step: 0,
                    });
                }
            }
            Some(on) => {
                let due = now.saturating_sub(on.since) / STEP_MS;
                if due != on.step {
                    on.step = due;
                    frame(&mut on.canvas, on.accent, (due % 4) as u32);
                    on.display.flush(&on.canvas, on.canvas.bounds());
                }
            }
        }
        if let Some(s) = &mut ready {
            let answer = match &shown {
                // Nothing on the glass: no minimum to keep.
                None => Some("done -\n".to_string()),
                Some(on) => {
                    (now >= on.since + limits.min_ms).then(|| format!("done {}\n", on.step % 4))
                }
            };
            if let Some(a) = answer {
                // A shell that left already draws without us.
                let _ = s.write_all(a.as_bytes());
                return Ok(());
            }
        }
        if now >= end {
            if let Some(on) = &mut shown {
                still(&mut on.canvas, on.accent);
                on.display.flush(&on.canvas, on.canvas.bounds());
            }
            return Ok(());
        }
        let next = match &shown {
            None => now + LOOK_MS,
            Some(on) => {
                let turn = on.since + (on.step + 1) * STEP_MS;
                match ready {
                    Some(_) => turn.min(on.since + limits.min_ms),
                    None => turn,
                }
            }
        };
        let mut fds = vec![rt::pollfd(listener.as_raw_fd())];
        if let Some(c) = &caller {
            fds.push(rt::pollfd(c.stream.as_raw_fd()));
        }
        rt::wait(&mut fds, Some(next.min(end)))?;
        if rt::readable(&fds[0]) {
            if let Ok((stream, _)) = listener.accept() {
                stream.set_nonblocking(true)?;
                // A newer caller takes the place of one that said nothing.
                caller = Some(Caller {
                    stream,
                    line: Vec::new(),
                });
            }
        }
        if let Some(mut c) = caller.take() {
            match c.read() {
                Heard::Ready => ready = Some(c.stream),
                Heard::Wait => caller = Some(c),
                Heard::Drop => {}
            }
        }
    }
}

/// What stays if the boot never ends: the four, all dim, not moving.
fn still(c: &mut Canvas, accent: Color) {
    frame(c, gh0st_ui::color::mix(PANEL_OFF, accent, 96), 0);
}

/// The panel's framebuffer, once the kernel lists it. By name, as udev's
/// `/dev/fb_lcd` may not exist this early.
fn panel_path(fb_list: &str) -> Option<PathBuf> {
    let n = fb_list
        .lines()
        .find(|l| l.contains("mipi") || l.contains("st7789"))
        .and_then(|l| l.split_whitespace().next()?.parse::<u32>().ok())?;
    Some(format!("/dev/fb{n}").into())
}

fn open_panel() -> Option<(Box<dyn Display>, Canvas)> {
    let path = match std::env::var_os("LV_LINUX_FBDEV_DEVICE") {
        Some(p) => p.into(),
        None => panel_path(&std::fs::read_to_string("/proc/fb").ok()?)?,
    };
    let mut fb = Framebuffer::open(&path).ok()?;
    if let Err(e) = fb.activate() {
        eprintln!("gh0st splash: set the mode: {e}");
    }
    let canvas = Canvas::new(fb.width, fb.height);
    Some((Box::new(fb), canvas))
}

/// The home folder of the first user, from the password file.
fn first_home(passwd: &str) -> Option<PathBuf> {
    passwd.lines().find_map(|l| {
        let mut f = l.split(':');
        let uid = f.nth(2)?;
        let home = f.nth(2)?;
        (uid == "1000").then(|| home.into())
    })
}

/// The accent of the palette the user's config names. This runs as root and
/// the file is the user's: it is read only, only a plain small file, and
/// nothing leaves it but a name looked up among the built-in palettes.
fn accent_in(path: &Path) -> Color {
    const MAX: u64 = 64 * 1024;
    let name = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(path)
        .ok()
        .filter(|f| f.metadata().is_ok_and(|m| m.is_file() && m.len() <= MAX))
        .and_then(|f| {
            let mut text = String::new();
            f.take(MAX).read_to_string(&mut text).ok()?;
            match config::parse(&text)?.remove(config::key::PALETTE)? {
                config::Value::Str(s) => Some(s),
                _ => None,
            }
        });
    name.and_then(|n| theme::palette(&n))
        .unwrap_or(theme::MINT)
        .accent
}

fn user_accent() -> Color {
    std::fs::read_to_string("/etc/passwd")
        .ok()
        .and_then(|p| first_home(&p))
        .map_or(theme::MINT.accent, |h| {
            accent_in(&h.join(".config/cardputerzero/config.json"))
        })
}

/// Listens at `path`, which any user may connect to: all a caller can do is
/// end the animation. Only root makes sockets where the shell looks.
fn listen(path: &Path) -> std::io::Result<UnixListener> {
    let _ = std::fs::remove_file(path);
    let l = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o666))?;
    Ok(l)
}

pub fn main(args: &[String]) -> i32 {
    let sim = match args {
        [] => None,
        // How the boot's units ask whether this binary has the animation.
        [flag] if flag == "--probe" => return 0,
        [flag, dir] if flag == "--sim" => Some(PathBuf::from(dir)),
        _ => {
            eprintln!("usage: gh0st splash [--probe | --sim DIR]");
            return 2;
        }
    };
    let path = socket(sim.is_some()).unwrap_or_else(|| {
        let name = format!("gh0st-splash-{}.sock", std::process::id());
        std::env::temp_dir().join(name)
    });
    // The socket comes first: a shell ready before the panel is told so, and
    // nothing is drawn over it later.
    let listener = match listen(&path) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("gh0st splash: {}: {e}", path.display());
            return 1;
        }
    };
    let done = match sim {
        Some(dir) => serve(
            &listener,
            || {
                let frames = Frames::new(dir.clone(), 320, 170).ok()?;
                Some((Box::new(frames) as Box<dyn Display>, Canvas::new(320, 170)))
            },
            user_accent,
            LIMITS,
        ),
        None => serve(&listener, open_panel, user_accent, LIMITS),
    };
    let _ = std::fs::remove_file(&path);
    match done {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("gh0st splash: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("gh0st-splash-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// The program on its own thread, drawing into PNGs.
    fn run(d: &Path, panel: bool, limits: Limits) -> std::thread::JoinHandle<()> {
        let listener = listen(&d.join("sock")).unwrap();
        let frames = d.join("frames");
        std::thread::spawn(move || {
            let open = || {
                if !panel {
                    return None;
                }
                let f = Frames::new(frames.clone(), 320, 170).ok()?;
                Some((Box::new(f) as Box<dyn Display>, Canvas::new(320, 170)))
            };
            serve(&listener, open, || theme::MINT.accent, limits).unwrap();
        })
    }

    fn count(d: &Path) -> usize {
        std::fs::read_dir(d.join("frames")).map_or(0, |r| r.count())
    }

    #[test]
    fn a_ready_shell_waits_for_the_least_it_shows() {
        let d = dir("min");
        let limits = Limits {
            min_ms: 1_000,
            max_ms: 10_000,
        };
        let t = rt::now_ms();
        let program = run(&d, true, limits);
        let step = hand_over(&d.join("sock"));
        let took = rt::now_ms() - t;
        program.join().unwrap();
        assert!(took >= 1_000, "{took} ms");
        // Steps change every 450 ms: two or more by then.
        assert!(matches!(step, Some(2 | 3)), "{step:?}");
        assert!(count(&d) >= 3, "{} frames", count(&d));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn with_no_panel_yet_the_shell_is_not_held() {
        let d = dir("dark");
        let program = run(&d, false, LIMITS);
        let t = rt::now_ms();
        assert_eq!(hand_over(&d.join("sock")), None);
        assert!(rt::now_ms() - t < MIN_MS);
        program.join().unwrap();
        assert_eq!(count(&d), 0);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn with_no_word_it_stops_by_itself() {
        let d = dir("max");
        let limits = Limits {
            min_ms: 100,
            max_ms: 700,
        };
        // A caller that says something else changes nothing.
        let program = run(&d, true, limits);
        let mut other = UnixStream::connect(d.join("sock")).unwrap();
        other.write_all(b"stop\n").unwrap();
        program.join().unwrap();
        // The first step, the second, and the still picture.
        assert_eq!(count(&d), 3);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn with_no_program_there_is_nothing_to_wait_for() {
        assert_eq!(hand_over(Path::new("/nonexistent/sock")), None);
    }

    #[test]
    fn the_panel_is_found_by_its_name() {
        assert_eq!(
            panel_path("0 vc4drmfb\n1 panel-mipi-dbid\n"),
            Some("/dev/fb1".into())
        );
        assert_eq!(panel_path("0 vc4drmfb\n"), None);
    }

    #[test]
    fn the_accent_follows_the_users_palette_and_nothing_else() {
        assert_eq!(
            first_home("root:x:0:0:r:/root:/bin/sh\nu:x:1000:1000::/home/u:/bin/sh\n"),
            Some("/home/u".into())
        );
        let d = dir("accent");
        let config = d.join("config.json");
        std::fs::write(&config, r#"{"gh0st": {"palette": "Phantom"}}"#).unwrap();
        assert_eq!(accent_in(&config), theme::PHANTOM.accent);
        std::fs::write(&config, r#"{"gh0st": {"palette": "../x"}}"#).unwrap();
        assert_eq!(accent_in(&config), theme::MINT.accent);
        // A link is not followed.
        std::fs::write(&config, r#"{"gh0st": {"palette": "Nord"}}"#).unwrap();
        let link = d.join("link.json");
        std::os::unix::fs::symlink(&config, &link).unwrap();
        assert_eq!(accent_in(&config), theme::NORD.accent);
        assert_eq!(accent_in(&link), theme::MINT.accent);
        assert_eq!(accent_in(&d.join("missing")), theme::MINT.accent);
        std::fs::remove_dir_all(d).unwrap();
    }
}

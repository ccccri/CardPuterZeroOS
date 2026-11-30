//! [fork] New file. Linux's part of the boot screen, `gh0st splash`, and the
//! handover to the shell (docs/boot-splash.md).
//!
//! The program draws the picture the firmware showed as soon as the panel
//! exists, and runs a line under it. It does not guess how long the boot is:
//! the shell says when its first frame is ready, and plays the way out
//! itself, since it has that frame's pixels. Nothing holds the shell back.
//!
//! On the socket the shell writes `ready` and reads `done <ms>`, how long the
//! line had run, or `done -` if nothing was drawn. The program stops drawing
//! before it answers.
//!
//! `--firmware FILE` writes the still picture as the file the firmware shows.

use gh0st_core::{config, rt};
use gh0st_ui::display::{Display, Frames};
use gh0st_ui::fb::Framebuffer;
use gh0st_ui::splash::{Art, LINE, LINE_STEP_MS, OUT_MS, line, reveal, still};
use gh0st_ui::splash_file;
use gh0st_ui::theme;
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
/// How long the shell waits for the answer, which comes at once. Past this
/// it draws as if there were no boot screen.
const REPLY_MS: u64 = 1_000;
/// How long the panel is looked for again while it is missing. Only until it
/// appears, and only at boot.
const LOOK_MS: u64 = 50;
/// The longest line read from the socket.
const LINE_MAX: usize = 32;

/// With no word from a shell by then, the line stops and the picture stays,
/// so a boot that hangs does not hide behind a moving one.
pub const MAX_MS: u64 = 30_000;

/// When, after the first frame, to ask whether the panel answers. Seen once
/// on a device: after the firmware's picture, the panel stayed dark from the
/// first time Linux set it up, and its driver's reset brought it back. Why is
/// not known, so it is looked for and mended.
const LOOKS_AT_MS: [u64; 3] = [500, 1_300, 2_600];
/// Too soon after the first frame, a driver may not have timed the panel yet.
const TOO_SOON_MS: u64 = 300;

/// What can tell whether the panel answers, and reset it.
pub trait Glass {
    /// True only when it is known not to answer.
    fn silent(&self) -> bool;
    /// Resets and sets up the panel again. What it shows after is not known.
    fn reset(&self) -> std::io::Result<()>;
}

/// A display with nothing to ask: a sim, or another panel driver.
pub struct NoGlass;

impl Glass for NoGlass {
    fn silent(&self) -> bool {
        false
    }

    fn reset(&self) -> std::io::Result<()> {
        Ok(())
    }
}

/// gh0st's panel driver, through its files beside the framebuffer
/// (docs/panel-driver.md). It times the panel's TE pulses.
pub struct Driver {
    dir: PathBuf,
}

/// The driver sent frames and never saw the panel's pulse: no period timed,
/// and sends gone out blind. A driver without these counters says nothing.
fn never_pulsed(stats: &str) -> bool {
    let value = |key: &str| {
        stats.lines().find_map(|l| {
            let (k, v) = l.split_once(' ')?;
            (k == key).then(|| v.trim().parse::<i64>().ok())?
        })
    };
    value("te_on").is_some() && value("period_ns") == Some(0) && value("blind") > Some(0)
}

impl Driver {
    /// The driver's folder for the framebuffer at `path`, as `/dev/fb0`.
    fn of(path: &Path) -> Option<Driver> {
        let name = path.file_name()?.to_str()?;
        Some(Driver {
            dir: Path::new("/sys/class/graphics").join(name).join("device"),
        })
    }
}

impl Glass for Driver {
    fn silent(&self) -> bool {
        std::fs::read_to_string(self.dir.join("te_stats")).is_ok_and(|s| never_pulsed(&s))
    }

    fn reset(&self) -> std::io::Result<()> {
        std::fs::write(self.dir.join("reset"), "1")
    }
}

/// What happened to the panel this boot, for whoever looks afterwards. Any
/// user can read it; nothing in it is private.
pub struct Report(Option<PathBuf>);

impl Report {
    fn note(&self, text: &str) {
        eprintln!("gh0st splash: {text}");
        let Some(path) = &self.0 else {
            return;
        };
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o644)
            .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC)
            .open(path)
            .and_then(|mut f| writeln!(f, "{} ms: {text}", rt::now_ms()));
    }
}

/// Where the shell looks for the animation. A sim only when told.
pub fn socket(sim: bool) -> Option<PathBuf> {
    match std::env::var_os(SOCKET_ENV) {
        Some(p) => Some(p.into()),
        None if sim => None,
        None => Some(SOCKET.into()),
    }
}

/// The shell's end: says it is ready and waits for the program to stop. How
/// long the line it left on the glass had run, or None: no program, nothing
/// was drawn, or no answer in time.
pub fn hand_over(path: &Path) -> Option<u64> {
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

/// Plays the way out from the boot screen onto `next`, a frame as fast as
/// the panel takes them. `next` itself is not flushed: the caller's next
/// flush does that.
pub fn play_out(display: &mut dyn Display, next: &Canvas, accent: Color, line_ms: u64) {
    let art = Art::load();
    let mut c = Canvas::new(next.width(), next.height());
    let start = rt::now_ms();
    loop {
        let t = rt::now_ms().saturating_sub(start);
        if t >= OUT_MS {
            return;
        }
        reveal(&mut c, &art, next, accent, line_ms, t);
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

/// The boot screen on the glass.
struct Shown {
    display: Box<dyn Display>,
    glass: Box<dyn Glass>,
    /// Looks at the panel done.
    looked: usize,
    canvas: Canvas,
    accent: Color,
    /// When the first frame went out.
    since: u64,
    /// Moves of the line gone by since then.
    step: u64,
}

/// The first frame: the firmware's picture, and the line before it starts.
fn first_frame(c: &mut Canvas, art: &Art, accent: Color) {
    still(c, art);
    line(c, accent, 0, 255);
}

/// The panel and its first frame, once there is one.
pub type Panel = (Box<dyn Display>, Canvas, Box<dyn Glass>);

impl Shown {
    /// Resets a panel that does not answer, and draws all of it again.
    fn mend(&mut self, report: &Report) {
        if !self.glass.silent() {
            return;
        }
        match self.glass.reset() {
            Ok(()) => report.note("the panel did not answer: reset"),
            Err(e) => report.note(&format!("the panel did not answer, and reset: {e}")),
        }
        self.display.flush_all(&self.canvas);
    }
}

/// Draws the boot screen until a caller on `listener` is ready, or too long
/// has passed. `open` gives the panel once there is one.
pub fn serve(
    listener: &UnixListener,
    mut open: impl FnMut() -> Option<Panel>,
    accent: impl Fn() -> Color,
    max_ms: u64,
    report: Report,
) -> std::io::Result<()> {
    listener.set_nonblocking(true)?;
    let art = Art::load();
    let start = rt::now_ms();
    let end = start + max_ms;
    let mut shown: Option<Shown> = None;
    let mut caller: Option<Caller> = None;
    let mut ready: Option<UnixStream> = None;
    loop {
        let now = rt::now_ms();
        match &mut shown {
            // A shell that is ready first gets no picture drawn over it.
            None if ready.is_none() => {
                if let Some((mut display, mut canvas, glass)) = open() {
                    let accent = accent();
                    first_frame(&mut canvas, &art, accent);
                    // A real panel holds this already (`open_panel`), so
                    // nothing is sent twice.
                    display.flush(&canvas, canvas.bounds());
                    report.note("the boot screen is up");
                    shown = Some(Shown {
                        display,
                        glass,
                        looked: 0,
                        canvas,
                        accent,
                        since: now,
                        step: 0,
                    });
                }
            }
            None => {}
            Some(on) => {
                let due = now.saturating_sub(on.since) / LINE_STEP_MS;
                if due != on.step && ready.is_none() {
                    on.step = due;
                    line(&mut on.canvas, on.accent, due * LINE_STEP_MS, 255);
                    on.display.flush(&on.canvas, LINE);
                }
                if let Some(&at) = LOOKS_AT_MS.get(on.looked) {
                    if ready.is_none() && now >= on.since + at {
                        on.looked += 1;
                        on.mend(&report);
                    }
                }
            }
        }
        if let Some(s) = &mut ready {
            // The last chance: the shell can't tell a dark panel.
            if let Some(on) = &mut shown {
                if now >= on.since + TOO_SOON_MS {
                    on.mend(&report);
                }
                report.note(match on.glass.silent() {
                    true => "handing over: the panel does not answer",
                    false => "handing over",
                });
            }
            let answer = match &shown {
                None => "done -\n".to_string(),
                Some(on) => format!("done {}\n", on.step * LINE_STEP_MS),
            };
            // A shell that left already draws without us.
            let _ = s.write_all(answer.as_bytes());
            return Ok(());
        }
        if now >= end {
            if let Some(on) = &mut shown {
                still(&mut on.canvas, &art);
                on.display.flush(&on.canvas, on.canvas.bounds());
            }
            return Ok(());
        }
        let next = match &shown {
            None => now + LOOK_MS,
            Some(on) => on.since + (on.step + 1) * LINE_STEP_MS,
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

/// The panel's framebuffer, once the kernel lists it. By name, as udev's
/// `/dev/fb_lcd` may not exist this early.
fn panel_path(fb_list: &str) -> Option<PathBuf> {
    let n = fb_list
        .lines()
        .find(|l| l.contains("mipi") || l.contains("st7789"))
        .and_then(|l| l.split_whitespace().next()?.parse::<u32>().ok())?;
    Some(format!("/dev/fb{n}").into())
}

/// The real panel, already showing the first frame. The frame goes into the
/// framebuffer before the mode is set: setting it turns the panel on and
/// sends what the framebuffer holds, so the firmware's picture is followed by
/// the same picture, not by black.
fn open_panel() -> Option<Panel> {
    let path = match std::env::var_os("LV_LINUX_FBDEV_DEVICE") {
        Some(p) => p.into(),
        None => panel_path(&std::fs::read_to_string("/proc/fb").ok()?)?,
    };
    let mut fb = Framebuffer::open(&path).ok()?;
    let mut canvas = Canvas::new(fb.width, fb.height);
    first_frame(&mut canvas, &Art::load(), user_accent());
    fb.flush_all(&canvas);
    if let Err(e) = fb.activate() {
        eprintln!("gh0st splash: set the mode: {e}");
    }
    let glass: Box<dyn Glass> = match Driver::of(&path) {
        Some(d) => Box::new(d),
        None => Box::new(NoGlass),
    };
    Some((Box::new(fb), canvas, glass))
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

/// Writes the still picture for the firmware, as its file or, with
/// `source`, as the text the format's own assembler reads.
fn write_firmware(path: &Path, source: bool) -> std::io::Result<()> {
    let mut picture = Canvas::new(320, 170);
    still(&mut picture, &Art::load());
    let steps = splash_file::steps(&picture);
    let bytes = match source {
        true => splash_file::source(&steps).into_bytes(),
        false => splash_file::binary(&steps),
    };
    std::fs::write(path, bytes)
}

pub fn main(args: &[String]) -> i32 {
    if let [flag, path] = args {
        if flag == "--firmware" || flag == "--firmware-source" {
            return match write_firmware(Path::new(path), flag == "--firmware-source") {
                Ok(()) => 0,
                Err(e) => {
                    eprintln!("gh0st splash: {path}: {e}");
                    1
                }
            };
        }
    }
    let sim = match args {
        [] => None,
        // How the boot's units ask whether this binary has the animation.
        [flag] if flag == "--probe" => return 0,
        [flag, dir] if flag == "--sim" => Some(PathBuf::from(dir)),
        _ => {
            eprintln!(
                "usage: gh0st splash [--probe | --sim DIR | --firmware FILE | --firmware-source FILE]"
            );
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
    let report = Report(
        path.parent()
            .filter(|_| sim.is_none())
            .map(|d| d.join("report")),
    );
    let done = match sim {
        Some(dir) => serve(
            &listener,
            || {
                let frames = Frames::new(dir.clone(), 320, 170).ok()?;
                let display = Box::new(frames) as Box<dyn Display>;
                let glass = Box::new(NoGlass) as Box<dyn Glass>;
                Some((display, Canvas::new(320, 170), glass))
            },
            user_accent,
            MAX_MS,
            report,
        ),
        None => serve(&listener, open_panel, user_accent, MAX_MS, report),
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
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("gh0st-splash-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A panel that answers only after `needs` resets, and counts them.
    struct Stubborn {
        needs: usize,
        resets: Arc<AtomicUsize>,
    }

    impl Glass for Stubborn {
        fn silent(&self) -> bool {
            self.resets.load(Ordering::SeqCst) < self.needs
        }

        fn reset(&self) -> std::io::Result<()> {
            self.resets.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    /// The program on its own thread, drawing into PNGs.
    fn run(d: &Path, panel: bool, max_ms: u64) -> std::thread::JoinHandle<()> {
        run_on(d, panel, max_ms, 0, Arc::new(AtomicUsize::new(0)))
    }

    fn run_on(
        d: &Path,
        panel: bool,
        max_ms: u64,
        needs: usize,
        resets: Arc<AtomicUsize>,
    ) -> std::thread::JoinHandle<()> {
        let listener = listen(&d.join("sock")).unwrap();
        let frames = d.join("frames");
        let report = Report(Some(d.join("report")));
        std::thread::spawn(move || {
            let open = || {
                if !panel {
                    return None;
                }
                let f = Frames::new(frames.clone(), 320, 170).ok()?;
                let glass = Stubborn {
                    needs,
                    resets: resets.clone(),
                };
                Some((
                    Box::new(f) as Box<dyn Display>,
                    Canvas::new(320, 170),
                    Box::new(glass) as Box<dyn Glass>,
                ))
            };
            serve(&listener, open, || theme::MINT.accent, max_ms, report).unwrap();
        })
    }

    fn count(d: &Path) -> usize {
        std::fs::read_dir(d.join("frames")).map_or(0, |r| r.count())
    }

    #[test]
    fn a_ready_shell_is_answered_at_once() {
        let d = dir("ready");
        let program = run(&d, true, 10_000);
        std::thread::sleep(Duration::from_millis(500));
        let t = rt::now_ms();
        let line_ms = hand_over(&d.join("sock"));
        assert!(rt::now_ms() - t < 300);
        program.join().unwrap();
        // The line ran meanwhile, one frame a move.
        assert!(line_ms.is_some_and(|ms| ms >= 200), "{line_ms:?}");
        assert!(count(&d) >= 5, "{} frames", count(&d));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_panel_that_does_not_answer_is_reset_until_it_does() {
        let d = dir("silent");
        let resets = Arc::new(AtomicUsize::new(0));
        let program = run_on(&d, true, 10_000, 2, resets.clone());
        std::thread::sleep(Duration::from_millis(1_800));
        assert_eq!(resets.load(Ordering::SeqCst), 2, "one a look, then none");
        assert!(hand_over(&d.join("sock")).is_some());
        program.join().unwrap();
        assert_eq!(resets.load(Ordering::SeqCst), 2);
        let report = std::fs::read_to_string(d.join("report")).unwrap();
        assert_eq!(
            report.matches("did not answer: reset").count(),
            2,
            "{report}"
        );
        assert!(report.trim_end().ends_with("handing over"), "{report}");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_shell_ready_before_the_first_look_still_gets_a_lit_panel() {
        let d = dir("early");
        let resets = Arc::new(AtomicUsize::new(0));
        let program = run_on(&d, true, 10_000, 1, resets.clone());
        std::thread::sleep(Duration::from_millis(380));
        assert!(hand_over(&d.join("sock")).is_some());
        program.join().unwrap();
        assert_eq!(resets.load(Ordering::SeqCst), 1);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn only_a_panel_that_never_pulsed_is_silent() {
        // As read on a device, dark and then reset.
        assert!(never_pulsed("te_on 1\nperiod_ns 0\nfresh 1\nblind 90\n"));
        assert!(!never_pulsed(
            "te_on 1\nperiod_ns 19508988\nfresh 1\nblind 90\n"
        ));
        // Nothing sent yet, and other drivers.
        assert!(!never_pulsed("te_on 0\nperiod_ns 0\nfresh 0\nblind 0\n"));
        assert!(!never_pulsed(""));
    }

    #[test]
    fn with_no_panel_yet_the_shell_is_not_held() {
        let d = dir("dark");
        let program = run(&d, false, MAX_MS);
        let t = rt::now_ms();
        assert_eq!(hand_over(&d.join("sock")), None);
        assert!(rt::now_ms() - t < 300);
        program.join().unwrap();
        assert_eq!(count(&d), 0);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn with_no_word_it_stops_by_itself() {
        let d = dir("max");
        // A caller that says something else changes nothing.
        let program = run(&d, true, 400);
        let mut other = UnixStream::connect(d.join("sock")).unwrap();
        other.write_all(b"stop\n").unwrap();
        let t = rt::now_ms();
        program.join().unwrap();
        assert!(rt::now_ms() - t < 2_000);
        assert!(count(&d) >= 2);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn the_firmware_file_is_written_where_asked() {
        let d = dir("firmware");
        let file = d.join("splash.bin");
        let args = ["--firmware".to_string(), file.display().to_string()];
        assert_eq!(main(&args), 0);
        let bytes = std::fs::read(&file).unwrap();
        assert!(bytes.starts_with(b"SPLASH ASM"));
        // The picture, two bytes a pixel, and the commands around it.
        assert!(
            bytes.len() > 108_800 && bytes.len() < 111_000,
            "{}",
            bytes.len()
        );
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

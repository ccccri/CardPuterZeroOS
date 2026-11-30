//! [fork] New file. The boot animation and the real shell end to end, both
//! under `--sim` and joined by a socket as on a device.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn frames(dir: &Path) -> usize {
    std::fs::read_dir(dir).map_or(0, |r| r.count())
}

fn gh0st(dir: &Path, program: &str, out: &str) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_gh0st"));
    cmd.arg(program)
        .arg("--sim")
        .arg(dir.join(out))
        .env("HOME", dir.join("home"))
        .env("GH0ST_SPLASH_SOCK", dir.join("sock"))
        .env("GH0ST_APPS_OURS", dir.join("ours"))
        .env("GH0ST_APPS_STOCK", dir.join("stock"))
        .env("GH0ST_ICON_ROOT", dir.join("icons"))
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    cmd
}

#[test]
fn the_shells_first_frame_ends_the_animation_and_it_opens_onto_it() {
    let dir = std::env::temp_dir().join(format!("gh0st-splash-sim-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for d in ["home/.config/cardputerzero", "ours", "stock", "icons"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    std::fs::write(
        dir.join("home/.config/cardputerzero/config.json"),
        r#"{"gh0st": {"lock": {"password": false}}}"#,
    )
    .unwrap();

    let started = Instant::now();
    let splash = gh0st(&dir, "splash", "boot").spawn().unwrap();
    while !dir.join("sock").exists() {
        assert!(started.elapsed() < Duration::from_secs(10), "no socket");
        std::thread::sleep(Duration::from_millis(10));
    }
    let mut shell = gh0st(&dir, "shell", "frames")
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        let mut stdin = shell.stdin.take().unwrap();
        stdin.write_all(b"wait 300\n").unwrap();
    }
    let shell = shell.wait_with_output().unwrap();
    let splash = splash.wait_with_output().unwrap();
    let said = |o: &std::process::Output| String::from_utf8_lossy(&o.stderr).into_owned();
    assert!(splash.status.success(), "{}", said(&splash));
    assert!(shell.status.success(), "{}", said(&shell));
    // The animation showed for its least before it stopped.
    assert!(started.elapsed() >= Duration::from_millis(1_800));
    assert!(frames(&dir.join("boot")) >= 4);
    // The way out, then home: more than home's frame alone.
    assert!(frames(&dir.join("frames")) >= 4, "{}", said(&shell));
    // The socket goes with the program, so a restarted shell does not wait.
    assert!(!dir.join("sock").exists());
    std::fs::remove_dir_all(dir).unwrap();
}

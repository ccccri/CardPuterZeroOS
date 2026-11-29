// [fork begin] New file. Panel-size pictures of the new battery and Wi-Fi
// icons in each case, to judge them full screen on the device.
//! The top bar in each battery and Wi-Fi case, both fans, into
//! mockups/statusbar at 320x170 and 3x. Run from the workspace root:
//!
//!     cargo run -p gh0st-ui --example mockups

use gh0st_ui::snapshot::write_png;
use gh0st_ui::theme::{PALETTES, Theme};
use gh0st_ui::widgets::{self, Battery, Net, Status, WIFI_USE_WEDGE, text_in};
use gh0st_ui::{Canvas, Rect};
use std::path::PathBuf;
use std::sync::atomic::Ordering;

/// File name, palette, percent, charging, Wi-Fi level, two lines of text.
type Case = (&'static str, &'static str, u8, bool, u8, &'static str);

const CASES: &[Case] = &[
    ("01-normal", "Mint", 87, false, 4, "87%  Wi-Fi full"),
    ("02-full", "Mint", 100, false, 4, "100%  Wi-Fi full"),
    ("03-half", "Mint", 56, false, 3, "56%  Wi-Fi 3 of 4"),
    ("04-low", "Mint", 18, false, 2, "18% low  Wi-Fi 2 of 4"),
    ("05-critical", "Mint", 4, false, 1, "4% critical  Wi-Fi 1 of 4"),
    ("06-charging", "Mint", 56, true, 4, "56% charging"),
    ("07-charged", "Mint", 100, true, 4, "100% charging"),
    ("08-no-signal", "Mint", 87, false, 0, "87%  Wi-Fi 0 of 4"),
    ("09-light", "Paper", 56, false, 3, "56%  light palette"),
];

fn main() -> std::io::Result<()> {
    let out = PathBuf::from("mockups/statusbar");
    std::fs::create_dir_all(&out)?;
    for (wedge, fan) in [(false, "A-arcs"), (true, "B-wedge")] {
        WIFI_USE_WEDGE.store(wedge, Ordering::Relaxed);
        for &(name, palette, percent, charging, level, what) in CASES {
            let Some(p) = PALETTES.iter().find(|p| p.name == palette) else {
                return Err(std::io::Error::other(format!("no palette {palette}")));
            };
            let t = Theme::new(*p);
            let mut c = Canvas::new(t.m.width, t.m.height);
            c.clear(Rect::new(0, 0, t.m.width, t.m.height), t.c.bg);
            widgets::status_bar(
                &mut c,
                &t,
                &Status {
                    dock: &[],
                    front: None,
                    icon: "shopping-bag",
                    title: "Store",
                    context: "",
                    tabs: &[],
                    front_tab: 0,
                    item: None,
                    clock: "14:32",
                    battery: Some(Battery { percent, charging }),
                    net: Net::Wifi(level),
                    bluetooth: true,
                    notices: 0,
                },
            );
            let line = |y| Rect::new(t.m.pad, y, t.m.width - 2 * t.m.pad, 20);
            text_in(&mut c, t.f.body_bold, line(60), fan, t.c.fg);
            text_in(&mut c, t.f.small, line(86), what, t.c.muted);
            let stem = format!("{fan}-{name}");
            write_png(&c, &out.join(format!("{stem}.png")), 1)?;
            write_png(&c, &out.join(format!("{stem}@3x.png")), 3)?;
        }
    }
    Ok(())
}
// [fork end]

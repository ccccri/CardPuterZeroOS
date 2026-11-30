//! [fork] New file. The still boot picture as a file the Raspberry Pi
//! firmware shows before Linux starts: `splash_screen=<file>` in config.txt
//! (docs/boot-splash.md). The format is raspberrypi/utils' "splashasm",
//! version 1: set up a bus, send bytes, wait.

use crate::canvas::Canvas;

/// One step of the file.
pub enum Op {
    /// A panel command: the first byte goes with DC low, the rest high.
    Command(Vec<u8>),
    /// More pixels for the memory write under way.
    Data(Vec<u8>),
    /// A wait, in milliseconds. It holds the boot up, so there are few.
    Wait(u32),
}

/// SPI0 on its usual pins, data/command on GPIO25: `hardware-facts.md`.
const COPI: u8 = 10;
const CIPO: u8 = 9;
const SCLK: u8 = 11;
const CS: u8 = 8;
const DC: u8 = 25;
/// As the format's own ST7789 example. Linux uses 50 MHz; at 25 the picture
/// takes about 35 ms.
const HZ: u32 = 25_000_000;
/// The longest command: the format's own parser reads no more.
const CHUNK: usize = 1024;
/// How gh0st's driver has the panel take pixels: along its scan lines, its
/// `madctl_native` (docs/panel-driver.md). The file leaves the panel so.
const NATIVE: u8 = 0x90;
/// The visible 170 of the controller's 240 lines start here (M5's overlay).
const TOP: u16 = 35;

/// M5's init sequence for this panel, after sleep out and before display on:
/// `cardputerzero,st7789v_lcd.bin`, which Linux's driver sends too. 0x36 is
/// 0xA0: landscape, as the pictures here are.
const INIT: &[&[u8]] = &[
    &[0x3a, 0x55],
    &[0x36, 0xa0],
    &[0xb2, 0x05, 0x05, 0x00, 0x33, 0x33],
    &[0xb7, 0x75],
    &[0xc2, 0x01, 0xff],
    &[0xc3, 0x13],
    &[0xc4, 0x20],
    &[0xbb, 0x22],
    &[0xc5, 0x20],
    &[0xd0, 0xa4, 0xa1],
    &[
        0xe0, 0xd0, 0x05, 0x0a, 0x09, 0x08, 0x05, 0x2e, 0x44, 0x45, 0x0f, 0x17, 0x16, 0x2b, 0x33,
    ],
    &[
        0xe1, 0xd0, 0x05, 0x0a, 0x09, 0x08, 0x05, 0x2e, 0x43, 0x45, 0x0f, 0x16, 0x16, 0x2b, 0x33,
    ],
    &[0x21],
];

fn window(command: u8, from: u16, to: u16) -> Op {
    let (a, b) = (from.to_be_bytes(), to.to_be_bytes());
    Op::Command(vec![command, a[0], a[1], b[0], b[1]])
}

/// Everything the firmware does to show `picture`.
///
/// It ends by turning the panel's memory the way Linux's driver writes it.
/// The picture does not move: that setting only says where writes land. The
/// driver's first send comes before it sets the panel up again, so it must
/// find its own setting. Left in the picture's, that send drew the screen
/// turned a quarter, and the panel then stayed dark.
///
/// The glass is turned on
/// last, so what the panel's memory held at power on is never seen. M5's
/// file waits 120 ms after sleep out: the controller needs 5 before the next
/// command, and the rest has mostly passed once the picture is sent.
pub fn steps(picture: &Canvas) -> Vec<Op> {
    let mut ops = vec![Op::Command(vec![0x11]), Op::Wait(5)];
    ops.extend(INIT.iter().map(|c| Op::Command(c.to_vec())));
    let (w, h) = (picture.width() as u16, picture.height() as u16);
    ops.push(window(0x2a, 0, w - 1));
    ops.push(window(0x2b, TOP, TOP + h - 1));
    // The panel takes a pixel's high byte first.
    let pixels: Vec<u8> = picture
        .pixels()
        .iter()
        .flat_map(|p| p.to_be_bytes())
        .collect();
    let first = pixels.len().min(CHUNK - 1);
    let mut write = vec![0x2c];
    write.extend_from_slice(&pixels[..first]);
    ops.push(Op::Command(write));
    ops.extend(pixels[first..].chunks(CHUNK).map(|c| Op::Data(c.to_vec())));
    ops.push(Op::Wait(85));
    ops.push(Op::Command(vec![0x29]));
    ops.push(Op::Command(vec![0x36, NATIVE]));
    ops
}

/// The file the firmware reads.
pub fn binary(ops: &[Op]) -> Vec<u8> {
    let mut out = b"SPLASH ASM\0\0\0\0\0".to_vec();
    // Version 1, the first: what a firmware of any date reads.
    out.push(1);
    // One bus: "SPI ", 12 bytes of settings, three unused.
    out.push(0x01);
    out.extend_from_slice(b"SPI ");
    out.extend_from_slice(&[12, 0, 0, 0]);
    // The last three are clock polarity, phase and chip select level, which
    // version 1 counts from 1.
    out.extend_from_slice(&[COPI, CIPO, SCLK, CS, DC, 1, 1, 1]);
    out.extend_from_slice(&HZ.to_le_bytes());
    for op in ops {
        match op {
            Op::Wait(ms) => {
                out.push(0x00);
                out.extend_from_slice(&(ms * 1000).to_le_bytes());
            }
            Op::Command(bytes) | Op::Data(bytes) => {
                let data_only = matches!(op, Op::Data(_));
                // Bus 0, then the flags.
                out.extend_from_slice(&[0x10, 0, data_only as u8]);
                out.extend_from_slice(&(bytes.len() as u16).to_le_bytes());
                out.extend_from_slice(bytes);
            }
        }
    }
    out
}

/// The same steps as a `.splash` source, which the format's own assembler
/// turns into the same bytes: how the writer above is checked.
pub fn source(ops: &[Op]) -> String {
    use std::fmt::Write;
    let mut out = format!(
        "define panel spi [copi {COPI}] [cipo {CIPO}] [sclk {SCLK}] [cs {CS}] [dc {DC}] [freq {HZ}]\n"
    );
    for op in ops {
        match op {
            Op::Wait(ms) => {
                let _ = writeln!(out, "delay [ms] {ms}");
            }
            Op::Command(bytes) | Op::Data(bytes) => {
                out.push_str("panel");
                if matches!(op, Op::Data(_)) {
                    out.push_str(" [DATA_ONLY]");
                }
                for b in bytes {
                    let _ = write!(out, " 0x{b:02x}");
                }
                out.push('\n');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::splash::{Art, still};

    /// Reads a file back as a panel would: the picture its memory write
    /// leaves, the commands in order, and the waits between sleep out and
    /// display on.
    fn read(file: &[u8]) -> (Canvas, Vec<u8>, u32) {
        assert_eq!(&file[..16], b"SPLASH ASM\0\0\0\0\0\x01");
        assert_eq!(&file[16..25], b"\x01SPI \x0c\0\0\0");
        assert_eq!(&file[25..33], &[10, 9, 11, 8, 25, 1, 1, 1]);
        let mut rest = &file[37..];
        let (mut commands, mut pixels, mut waited) = (Vec::new(), Vec::new(), 0);
        while let Some((&op, after)) = rest.split_first() {
            if op == 0x00 {
                waited += u32::from_le_bytes(after[..4].try_into().unwrap()) / 1000;
                rest = &after[4..];
                continue;
            }
            assert_eq!((op, after[0]), (0x10, 0), "a command on the one bus");
            let n = u16::from_le_bytes([after[2], after[3]]) as usize;
            assert!(n <= CHUNK);
            let bytes = &after[4..4 + n];
            if after[1] == 1 {
                assert_eq!(commands.last(), Some(&0x2c), "pixels follow a write");
                pixels.extend_from_slice(bytes);
            } else {
                commands.push(bytes[0]);
                if bytes[0] == 0x2c {
                    pixels.extend_from_slice(&bytes[1..]);
                }
            }
            rest = &after[4 + n..];
        }
        let mut c = Canvas::new(320, 170);
        assert_eq!(pixels.len(), 320 * 170 * 2);
        for (i, p) in pixels.chunks_exact(2).enumerate() {
            c.set(
                (i % 320) as i32,
                (i / 320) as i32,
                u16::from_be_bytes([p[0], p[1]]),
            );
        }
        (c, commands, waited)
    }

    #[test]
    fn the_file_puts_the_still_picture_on_the_panel() {
        let mut picture = Canvas::new(320, 170);
        still(&mut picture, &Art::load());
        let (shown, commands, waited) = read(&binary(&steps(&picture)));
        assert!(shown.pixels() == picture.pixels());
        assert_eq!(commands.first(), Some(&0x11), "sleep out first");
        // The glass on, then only the way the driver writes.
        assert_eq!(&commands[commands.len() - 2..], &[0x29, 0x36]);
        assert!(binary(&steps(&picture)).ends_with(&[0x10, 0, 0, 2, 0, 0x36, 0x90]));
        // With the picture's 35 ms on the wire, past the panel's 120 ms.
        assert_eq!(waited, 90);
    }

    #[test]
    fn the_source_says_the_same_steps() {
        let picture = Canvas::new(320, 170);
        let ops = steps(&picture);
        let text = source(&ops);
        assert!(text.starts_with("define panel spi [copi 10]"));
        assert_eq!(text.lines().count(), ops.len() + 1);
    }
}

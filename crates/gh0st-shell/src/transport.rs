//! Playback keys reach Media through MPRIS, so they work with another app
//! in front and while the screen is locked. One session-bus connection,
//! opened when the first key needs it. Calls want no reply: nothing here
//! waits on the player.

use gh0st_dbus::message::NO_REPLY;
use gh0st_dbus::{Conn, Message};
use std::os::fd::RawFd;

const NAME: &str = "org.mpris.MediaPlayer2.gh0st_media";
const PATH: &str = "/org/mpris/MediaPlayer2";
const IFACE: &str = "org.mpris.MediaPlayer2.Player";

/// The MPRIS method a media key calls, if it is one.
pub fn member(code: u16) -> Option<&'static str> {
    match code {
        163 => Some("Next"),
        164 => Some("PlayPause"),
        165 => Some("Previous"),
        166 => Some("Stop"),
        _ => None,
    }
}

#[derive(Default)]
pub struct Transport {
    conn: Option<Conn>,
}

impl Transport {
    pub fn fd(&self) -> Option<RawFd> {
        self.conn.as_ref().map(Conn::fd)
    }

    /// Sends `member` to the player. No player, no bus, no error: the key
    /// simply does nothing.
    pub fn send(&mut self, member: &'static str) {
        let mut broken = false;
        if self.conn.is_none() {
            self.conn = Conn::session().ok();
        }
        if let Some(c) = self.conn.as_mut() {
            let m = Message::call(NAME, PATH, IFACE, member).flags(NO_REPLY);
            broken = c.send(m).is_err();
        }
        if broken {
            self.conn = None;
        }
    }

    /// Reads what the bus sent, mostly errors from a player that is not
    /// there, so its queue never fills. The fd joins the shell's poll.
    pub fn ready(&mut self) {
        let mut broken = false;
        let mut closed = false;
        if let Some(c) = self.conn.as_mut() {
            broken = c.flush().and_then(|()| c.fill()).is_err();
            if !broken {
                loop {
                    match c.recv() {
                        Ok(Some(_)) => {}
                        Ok(None) => break,
                        Err(_) => {
                            broken = true;
                            break;
                        }
                    }
                }
                broken = broken || c.flush().is_err();
                closed = c.closed();
            }
        }
        if broken || closed {
            self.conn = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_codes_name_their_mpris_methods() {
        assert_eq!(member(163), Some("Next"));
        assert_eq!(member(164), Some("PlayPause"));
        assert_eq!(member(165), Some("Previous"));
        assert_eq!(member(166), Some("Stop"));
        assert_eq!(member(115), None);
        assert_eq!(member(30), None);
    }
}

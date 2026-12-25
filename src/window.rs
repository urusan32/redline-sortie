//! Window requests that miniquad gets wrong on X11, sent straight to the window
//! manager instead. Other platforms use miniquad's own.
//!
//! - It opens the window without asking for focus, so some window managers
//!   (Cinnamon's, for one) leave the terminal in front.
//! - It enters fullscreen by hiding and reopening the window, which loses focus
//!   again, and it cannot leave fullscreen at all.

/// The X11 class of the game's window, which is how it is found.
pub const WM_CLASS: &str = "redline-sortie";

/// Asks for keyboard focus, once, at startup.
pub fn focus() {
    #[cfg(target_os = "linux")]
    x11::send("_NET_ACTIVE_WINDOW", |_| Ok([x11::FROM_USER, 0, 0, 0, 0]));
}

pub fn set_fullscreen(on: bool) {
    #[cfg(target_os = "linux")]
    x11::send("_NET_WM_STATE", move |x| {
        Ok([on as u32, x11::atom(x, "_NET_WM_STATE_FULLSCREEN")?, 0, x11::FROM_USER, 0])
    });
    #[cfg(not(target_os = "linux"))]
    macroquad::prelude::set_fullscreen(on);
}

#[cfg(target_os = "linux")]
mod x11 {
    use std::{error::Error, thread, time::Duration};
    use x11rb::{
        connection::Connection,
        protocol::xproto::{Atom, AtomEnum, ClientMessageEvent, ConnectionExt, EventMask, Window},
        rust_connection::RustConnection,
    };

    type Res<T> = Result<T, Box<dyn Error>>;

    /// Marks a request as the player's own doing, which window managers honour.
    pub const FROM_USER: u32 = 2;

    /// Sends one request about our window. It runs on a thread, since a new window
    /// can take the window manager a moment to notice.
    pub fn send(kind: &'static str, data: impl FnOnce(&RustConnection) -> Res<[u32; 5]> + Send + 'static) {
        thread::spawn(move || {
            if let Err(e) = try_send(kind, data) {
                eprintln!("{kind} request failed: {e}");
            }
        });
    }

    fn try_send(kind: &str, data: impl FnOnce(&RustConnection) -> Res<[u32; 5]>) -> Res<()> {
        let (x, screen) = x11rb::connect(None)?;
        let root = x.setup().roots[screen].root;
        let clients = atom(&x, "_NET_CLIENT_LIST")?;
        // Up to two seconds. Some sessions keep no list, and need none of this.
        for _ in 0..100 {
            if let Some(window) = find(&x, root, clients)? {
                let ask = ClientMessageEvent::new(32, window, atom(&x, kind)?, data(&x)?);
                let to = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
                x.send_event(false, root, to, ask)?.check()?;
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        Ok(())
    }

    pub fn atom(x: &RustConnection, name: &str) -> Res<Atom> {
        Ok(x.intern_atom(false, name.as_bytes())?.reply()?.atom)
    }

    /// The newest window of our class that the window manager knows about.
    fn find(x: &RustConnection, root: Window, clients: Atom) -> Res<Option<Window>> {
        let list = x.get_property(false, root, clients, AtomEnum::WINDOW, 0, 4096)?.reply()?;
        let windows: Vec<Window> = list.value32().into_iter().flatten().collect();
        // The list runs from oldest to newest.
        for &w in windows.iter().rev() {
            // Another program's window may close while we look.
            let class = x.get_property(false, w, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 64)?.reply();
            if class.is_ok_and(|c| c.value.split(|&b| b == 0).any(|s| s == super::WM_CLASS.as_bytes())) {
                return Ok(Some(w));
            }
        }
        Ok(None)
    }
}

//! Remote input injection through `SendInput`: absolute pointer moves over the
//! primary monitor, mouse buttons/wheel and hardware (set 1) keyboard scancodes.

use prost::Message;
use teasup_common::{Error, Result};
use teasup_protocol::{pb::input_event::Event, InputEvent};

pub fn decode(payload: &[u8]) -> Result<Event> {
    let event = InputEvent::decode(payload).map_err(|e| Error::InvalidInput(format!("input event: {e}")))?;
    event
        .event
        .ok_or_else(|| Error::InvalidInput("empty input event".into()))
}

pub fn inject(payload: &[u8]) -> Result<()> {
    let event = decode(payload)?;
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT};
        let input = to_input(event)?;
        let sent = unsafe { SendInput(&[input], std::mem::size_of::<INPUT>() as i32) };
        if sent != 1 {
            return Err(Error::Internal("SendInput failed".into()));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = event;
        Err(Error::Internal("input injection requires Windows".into()))
    }
}

#[cfg(windows)]
fn to_input(event: Event) -> Result<windows::Win32::UI::Input::KeyboardAndMouse::INPUT> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_EXTENDEDKEY,
        KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
        MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN,
        MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEINPUT, VIRTUAL_KEY,
    };
    let mouse = |flags, dx, dy, data| INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: data,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let input = match event {
        Event::MouseMove(m) => {
            if m.x > 0xFFFF || m.y > 0xFFFF {
                return Err(Error::InvalidInput("mouse coordinates out of range".into()));
            }
            mouse(MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE, m.x as i32, m.y as i32, 0)
        }
        Event::MouseButton(b) => {
            let flags = match (b.button, b.down) {
                (1, true) => MOUSEEVENTF_LEFTDOWN,
                (1, false) => MOUSEEVENTF_LEFTUP,
                (2, true) => MOUSEEVENTF_RIGHTDOWN,
                (2, false) => MOUSEEVENTF_RIGHTUP,
                (3, true) => MOUSEEVENTF_MIDDLEDOWN,
                (3, false) => MOUSEEVENTF_MIDDLEUP,
                _ => return Err(Error::InvalidInput("unknown mouse button".into())),
            };
            mouse(flags, 0, 0, 0)
        }
        Event::Wheel(w) => {
            if w.delta == 0 {
                return Err(Error::InvalidInput("empty wheel delta".into()));
            }
            mouse(MOUSEEVENTF_WHEEL, 0, 0, w.delta as u32)
        }
        Event::Key(k) => {
            if k.scancode == 0 || k.scancode > 0xFFFF {
                return Err(Error::InvalidInput("scancode out of range".into()));
            }
            let mut flags = KEYEVENTF_SCANCODE;
            if k.extended {
                flags |= KEYEVENTF_EXTENDEDKEY;
            }
            if !k.down {
                flags |= KEYEVENTF_KEYUP;
            }
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(0),
                        wScan: k.scancode as u16,
                        dwFlags: KEYBD_EVENT_FLAGS(flags.0),
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            }
        }
    };
    Ok(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use teasup_protocol::pb::{Key, MouseButton, MouseMove, Wheel};

    fn roundtrip(event: Event) -> Event {
        let bytes = InputEvent { event: Some(event) }.encode_to_vec();
        decode(&bytes).unwrap()
    }

    #[test]
    fn decodes_events_and_rejects_empty() {
        assert!(decode(&[]).is_err());
        assert!(decode(&InputEvent { event: None }.encode_to_vec()).is_err());
        let ev = roundtrip(Event::Key(Key {
            scancode: 0x1E,
            extended: false,
            down: true,
        }));
        assert!(matches!(ev, Event::Key(k) if k.scancode == 0x1E && k.down && !k.extended));
    }

    #[cfg(windows)]
    #[test]
    fn maps_events_to_send_input_flags() {
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            KEYBD_EVENT_FLAGS, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE,
            MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE,
            MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL,
        };
        let left_down = to_input(Event::MouseButton(MouseButton {
            button: 1,
            down: true,
        }))
        .unwrap();
        let left_up = to_input(Event::MouseButton(MouseButton {
            button: 1,
            down: false,
        }))
        .unwrap();
        let right_up = to_input(Event::MouseButton(MouseButton {
            button: 2,
            down: false,
        }))
        .unwrap();
        let move_ = to_input(Event::MouseMove(MouseMove { x: 65535, y: 0 })).unwrap();
        let wheel = to_input(Event::Wheel(Wheel { delta: -120 })).unwrap();
        let arrow_up = to_input(Event::Key(Key {
            scancode: 0x48,
            extended: true,
            down: false,
        }))
        .unwrap();
        unsafe {
            assert_eq!(left_down.Anonymous.mi.dwFlags, MOUSEEVENTF_LEFTDOWN);
            assert_eq!(left_up.Anonymous.mi.dwFlags, MOUSEEVENTF_LEFTUP);
            assert_eq!(right_up.Anonymous.mi.dwFlags, MOUSEEVENTF_RIGHTUP);
            assert_eq!(
                move_.Anonymous.mi.dwFlags,
                MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE
            );
            assert_eq!((move_.Anonymous.mi.dx, move_.Anonymous.mi.dy), (65535, 0));
            assert_eq!(wheel.Anonymous.mi.dwFlags, MOUSEEVENTF_WHEEL);
            assert_eq!(wheel.Anonymous.mi.mouseData, (-120i32) as u32);
            assert_eq!(arrow_up.Anonymous.ki.wScan, 0x48);
            assert_eq!(
                arrow_up.Anonymous.ki.dwFlags,
                KEYEVENTF_SCANCODE | KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP
            );
            assert_eq!(
                arrow_up.Anonymous.ki.dwFlags,
                KEYBD_EVENT_FLAGS(KEYEVENTF_SCANCODE.0 | KEYEVENTF_EXTENDEDKEY.0 | KEYEVENTF_KEYUP.0)
            );
        }
        assert!(to_input(Event::MouseButton(MouseButton {
            button: 9,
            down: true
        }))
        .is_err());
        assert!(to_input(Event::MouseMove(MouseMove { x: 70000, y: 0 })).is_err());
        assert!(to_input(Event::Wheel(Wheel { delta: 0 })).is_err());
        assert!(to_input(Event::Key(Key {
            scancode: 0,
            extended: false,
            down: true
        }))
        .is_err());
    }
}

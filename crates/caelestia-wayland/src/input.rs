//! Translates Wayland `sctk` pointer and keyboard events into `iced_core::Event`.

#![forbid(unsafe_code)]

use iced_core::keyboard::key::Named;
use iced_core::keyboard::{self, Key, Location, Modifiers, key::Physical};
use iced_core::mouse::{self, Button, ScrollDelta};
use iced_core::{Event, Point, SmolStr};
use smithay_client_toolkit::seat::keyboard::{KeyEvent, Keysym, Modifiers as SctkModifiers};
use smithay_client_toolkit::seat::pointer::{PointerEvent, PointerEventKind};

// Linux input event button codes (`linux/input-event-codes.h`).
const BTN_LEFT: u32 = 0x110;
const BTN_RIGHT: u32 = 0x111;
const BTN_MIDDLE: u32 = 0x112;
const BTN_SIDE: u32 = 0x113;
const BTN_EXTRA: u32 = 0x114;

/// Converts `sctk` modifier flags into `iced_core::keyboard::Modifiers`.
#[must_use]
pub fn translate_modifiers(mods: SctkModifiers) -> Modifiers {
    let mut out = Modifiers::empty();
    if mods.ctrl {
        out.insert(Modifiers::CTRL);
    }
    if mods.alt {
        out.insert(Modifiers::ALT);
    }
    if mods.shift {
        out.insert(Modifiers::SHIFT);
    }
    if mods.logo {
        out.insert(Modifiers::LOGO);
    }
    out
}

/// Translates a `PointerEvent` into zero or more `iced_core::Event`s.
pub fn translate_pointer_event(event: &PointerEvent, out: &mut Vec<Event>) {
    let pos = Point::new(event.position.0 as f32, event.position.1 as f32);
    match event.kind {
        PointerEventKind::Enter { .. } => {
            out.push(Event::Mouse(mouse::Event::CursorEntered));
            out.push(Event::Mouse(mouse::Event::CursorMoved { position: pos }));
        }
        PointerEventKind::Leave { .. } => {
            out.push(Event::Mouse(mouse::Event::CursorLeft));
        }
        PointerEventKind::Motion { .. } => {
            out.push(Event::Mouse(mouse::Event::CursorMoved { position: pos }));
        }
        PointerEventKind::Press { button, .. } => {
            out.push(Event::Mouse(mouse::Event::ButtonPressed(translate_button(
                button,
            ))));
        }
        PointerEventKind::Release { button, .. } => {
            out.push(Event::Mouse(mouse::Event::ButtonReleased(
                translate_button(button),
            )));
        }
        PointerEventKind::Axis {
            horizontal,
            vertical,
            ..
        } => {
            let delta = if horizontal.discrete != 0 || vertical.discrete != 0 {
                ScrollDelta::Lines {
                    x: -horizontal.discrete as f32,
                    y: -vertical.discrete as f32,
                }
            } else {
                ScrollDelta::Pixels {
                    x: -horizontal.absolute as f32,
                    y: -vertical.absolute as f32,
                }
            };
            out.push(Event::Mouse(mouse::Event::WheelScrolled { delta }));
        }
    }
}

/// Translates a `KeyEvent` into `iced_core::Event::Keyboard`.
#[must_use]
pub fn translate_key_event(event: &KeyEvent, pressed: bool, modifiers: Modifiers) -> Event {
    let key = translate_keysym(event.keysym, event.utf8.as_deref());
    let physical_key =
        Physical::Unidentified(iced_core::keyboard::key::NativeCode::Xkb(event.raw_code));
    let text = event.utf8.as_deref().map(SmolStr::new);

    let kb_event = if pressed {
        keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key,
            location: Location::Standard,
            modifiers,
            text,
            repeat: false,
        }
    } else {
        keyboard::Event::KeyReleased {
            key: key.clone(),
            modified_key: key,
            physical_key,
            location: Location::Standard,
            modifiers,
        }
    };

    Event::Keyboard(kb_event)
}

fn translate_button(button: u32) -> Button {
    match button {
        BTN_LEFT => Button::Left,
        BTN_RIGHT => Button::Right,
        BTN_MIDDLE => Button::Middle,
        BTN_SIDE => Button::Back,
        BTN_EXTRA => Button::Forward,
        other => Button::Other(other as u16),
    }
}

fn translate_keysym(keysym: Keysym, utf8: Option<&str>) -> Key {
    match keysym {
        Keysym::Return | Keysym::KP_Enter => Key::Named(Named::Enter),
        Keysym::Tab | Keysym::ISO_Left_Tab => Key::Named(Named::Tab),
        Keysym::space => Key::Named(Named::Space),
        Keysym::BackSpace => Key::Named(Named::Backspace),
        Keysym::Escape => Key::Named(Named::Escape),
        Keysym::Delete => Key::Named(Named::Delete),
        Keysym::Home => Key::Named(Named::Home),
        Keysym::End => Key::Named(Named::End),
        Keysym::Page_Up => Key::Named(Named::PageUp),
        Keysym::Page_Down => Key::Named(Named::PageDown),
        Keysym::Left => Key::Named(Named::ArrowLeft),
        Keysym::Right => Key::Named(Named::ArrowRight),
        Keysym::Up => Key::Named(Named::ArrowUp),
        Keysym::Down => Key::Named(Named::ArrowDown),
        Keysym::Shift_L | Keysym::Shift_R => Key::Named(Named::Shift),
        Keysym::Control_L | Keysym::Control_R => Key::Named(Named::Control),
        Keysym::Alt_L | Keysym::Alt_R => Key::Named(Named::Alt),
        Keysym::Super_L | Keysym::Super_R => Key::Named(Named::Super),
        _ => match utf8 {
            Some(s) if !s.is_empty() => Key::Character(SmolStr::new(s)),
            _ => Key::Unidentified,
        },
    }
}

//! Input bridge: Android touch/key/gamepad events → LWJGL callbacks.
//!
//! The engine owns one [`InputBridge`] queue. The Android shell pushes raw
//! platform events in; the bridge translates them per the instance's
//! [`ControlProfile`] (virtual buttons) into the mouse/keyboard events the
//! game's LWJGL natives expect. P4 implements the FFI half.

/// Raw platform event pushed by the Android shell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InputEvent {
    /// Touch at normalized (0..1, 0..1) screen coordinates.
    Touch { x: f32, y: f32 },
    /// Physical key press (`keycode`, `down`).
    Key { keycode: u32, down: bool },
    /// Mouse-style event from an attached peripheral.
    Mouse { x: f32, y: f32, button: u8, down: bool },
    /// Gamepad axis (`axis` index, `-1..1`).
    Axis { axis: u8, value: f32 },
}

/// Which translation path an event takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputKind {
    /// Routed into the virtual-control profile first.
    VirtualControl,
    /// Directly mapped to a game key/mouse event.
    Direct,
    /// Ignored by the profile (scroll gestures, system gestures).
    Passthrough,
}

/// One virtual button in a [`ControlProfile`] (P0 model; the control editor
/// UI in P6 serializes these to JSON).
#[derive(Clone, Debug, PartialEq)]
pub struct ControlButton {
    pub id: String,
    /// Symbolic game input when pressed (`key.forward`, `mouse.left`, …).
    pub action: String,
    /// Center position and size in normalized screen units.
    pub x: f32,
    pub y: f32,
    pub size: f32,
}

/// A named layout of virtual controls stored per instance.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ControlProfile {
    pub name: String,
    pub buttons: Vec<ControlButton>,
    /// Sensitivity for look axes (0..1+] and whether the on-screen mouse
    /// cursor auto-centers.
    pub look_sensitivity: f32,
    pub auto_center_cursor: bool,
}

/// Translation queue shared between the platform shell and the game.
pub trait InputBridge {
    /// Push a raw platform event.
    fn push(&mut self, event: InputEvent);

    /// Drain pending translated game events (mouse/keyboard tuples) for the
    /// current frame.
    fn drain(&mut self) -> Vec<(InputKind, InputEvent)>;
}

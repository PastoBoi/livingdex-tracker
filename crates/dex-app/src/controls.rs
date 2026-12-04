//! Controles del juego: teclado y mando, reasignables y guardados.
//!
//! Cada acción (botones de Game Boy + avance rápido) tiene una tecla y un
//! botón de mando. El mando se lee con `gilrs` (XInput / Windows.Gaming.Input);
//! la palanca izquierda también mueve la cruceta.

use eframe::egui::{self, Key};
use gbc::joypad::JoypadButtonState;
use gilrs::{Axis, Button, Gilrs};

/// Qué puede hacer el jugador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    Start,
    Select,
    FastForward,
}

impl Action {
    pub const ALL: [Action; 9] = [
        Action::Up,
        Action::Down,
        Action::Left,
        Action::Right,
        Action::A,
        Action::B,
        Action::Start,
        Action::Select,
        Action::FastForward,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Action::Up => "Arriba",
            Action::Down => "Abajo",
            Action::Left => "Izquierda",
            Action::Right => "Derecha",
            Action::A => "A",
            Action::B => "B",
            Action::Start => "Start",
            Action::Select => "Select",
            Action::FastForward => "Avance rápido (mantener)",
        }
    }

    fn key_name(self) -> &'static str {
        match self {
            Action::Up => "up",
            Action::Down => "down",
            Action::Left => "left",
            Action::Right => "right",
            Action::A => "a",
            Action::B => "b",
            Action::Start => "start",
            Action::Select => "select",
            Action::FastForward => "ff",
        }
    }

    fn index(self) -> usize {
        Action::ALL.iter().position(|&a| a == self).unwrap_or(0)
    }
}

/// Botones de mando que se pueden asignar (y cómo se guardan / muestran).
const PAD_BUTTONS: [(Button, &str, &str); 19] = [
    (Button::South, "South", "A / ✕ (abajo)"),
    (Button::East, "East", "B / ◯ (derecha)"),
    (Button::North, "North", "Y / △ (arriba)"),
    (Button::West, "West", "X / ▢ (izquierda)"),
    (Button::C, "C", "C"),
    (Button::Z, "Z", "Z"),
    (Button::LeftTrigger, "LeftTrigger", "LB / L1"),
    (Button::LeftTrigger2, "LeftTrigger2", "LT / L2"),
    (Button::RightTrigger, "RightTrigger", "RB / R1"),
    (Button::RightTrigger2, "RightTrigger2", "RT / R2"),
    (Button::Select, "Select", "Back / Select"),
    (Button::Start, "Start", "Start / Options"),
    (Button::Mode, "Mode", "Guía"),
    (Button::LeftThumb, "LeftThumb", "L3"),
    (Button::RightThumb, "RightThumb", "R3"),
    (Button::DPadUp, "DPadUp", "Cruceta ↑"),
    (Button::DPadDown, "DPadDown", "Cruceta ↓"),
    (Button::DPadLeft, "DPadLeft", "Cruceta ←"),
    (Button::DPadRight, "DPadRight", "Cruceta →"),
];

pub fn pad_button_label(b: Button) -> &'static str {
    PAD_BUTTONS
        .iter()
        .find(|(x, _, _)| *x == b)
        .map_or("?", |(_, _, l)| l)
}

fn pad_from_name(name: &str) -> Option<Button> {
    PAD_BUTTONS
        .iter()
        .find(|(_, n, _)| *n == name)
        .map(|(b, _, _)| *b)
}

fn pad_name(b: Button) -> Option<&'static str> {
    PAD_BUTTONS
        .iter()
        .find(|(x, _, _)| *x == b)
        .map(|(_, n, _)| *n)
}

/// Velocidades de avance rápido que se ofrecen.
pub const FF_SPEEDS: [u32; 4] = [2, 3, 4, 8];

/// Asignaciones de teclas y botones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bindings {
    keys: [Option<Key>; 9],
    pads: [Option<Button>; 9],
    /// Multiplicador del avance rápido.
    pub ff_speed: u32,
}

impl Default for Bindings {
    fn default() -> Self {
        // Teclado como el que ya tenía la app; mando por posición, como
        // RetroArch: el botón de la derecha es A y el de abajo es B, igual que
        // en la Game Boy.
        let keys = [
            Key::ArrowUp,
            Key::ArrowDown,
            Key::ArrowLeft,
            Key::ArrowRight,
            Key::X,
            Key::Z,
            Key::Enter,
            Key::Backspace,
            Key::Tab,
        ];
        let pads = [
            Button::DPadUp,
            Button::DPadDown,
            Button::DPadLeft,
            Button::DPadRight,
            Button::East,
            Button::South,
            Button::Start,
            Button::Select,
            Button::RightTrigger2,
        ];
        Self {
            keys: keys.map(Some),
            pads: pads.map(Some),
            ff_speed: 3,
        }
    }
}

impl Bindings {
    pub fn key(&self, a: Action) -> Option<Key> {
        self.keys[a.index()]
    }

    pub fn pad(&self, a: Action) -> Option<Button> {
        self.pads[a.index()]
    }

    /// Asigna `key` a `a`, quitándosela a cualquier otra acción que la tuviera.
    pub fn set_key(&mut self, a: Action, key: Option<Key>) {
        if key.is_some() {
            for k in &mut self.keys {
                if *k == key {
                    *k = None;
                }
            }
        }
        self.keys[a.index()] = key;
    }

    pub fn set_pad(&mut self, a: Action, b: Option<Button>) {
        if b.is_some() {
            for p in &mut self.pads {
                if *p == b {
                    *p = None;
                }
            }
        }
        self.pads[a.index()] = b;
    }

    /// Texto para guardar: `up=ArrowUp|DPadUp;…;speed=3`.
    pub fn to_config(&self) -> String {
        let mut parts: Vec<String> = Action::ALL
            .iter()
            .map(|&a| {
                format!(
                    "{}={}|{}",
                    a.key_name(),
                    self.key(a).map_or("", |k| k.name()),
                    self.pad(a).and_then(pad_name).unwrap_or("")
                )
            })
            .collect();
        parts.push(format!("speed={}", self.ff_speed));
        parts.join(";")
    }

    /// Lee lo guardado. Lo que falte o no se entienda queda como por defecto.
    pub fn from_config(s: &str) -> Self {
        let mut b = Self::default();
        for part in s.split(';') {
            let Some((name, value)) = part.split_once('=') else {
                continue;
            };
            if name == "speed" {
                if let Ok(v) = value.parse::<u32>() {
                    if FF_SPEEDS.contains(&v) {
                        b.ff_speed = v;
                    }
                }
                continue;
            }
            let Some(a) = Action::ALL.into_iter().find(|a| a.key_name() == name) else {
                continue;
            };
            let (k, p) = value.split_once('|').unwrap_or((value, ""));
            b.keys[a.index()] = Key::from_name(k);
            b.pads[a.index()] = pad_from_name(p);
        }
        b
    }
}

/// Qué está esperando la ventana de configuración.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capture {
    Key(Action),
    Pad(Action),
}

/// Entrada de este frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct Input {
    /// Botones mantenidos ahora.
    pub held: JoypadButtonState,
    /// Botones pulsados desde el frame anterior (aunque ya se hayan soltado).
    pub tapped: JoypadButtonState,
    pub fast_forward: bool,
}

/// Teclado + mando, con las asignaciones actuales.
pub struct Controls {
    pub bindings: Bindings,
    gilrs: Option<Gilrs>,
    /// Botones de mando pulsados en este frame (eventos).
    pad_pressed: Vec<Button>,
    pub capture: Option<Capture>,
}

const STICK_DEADZONE: f32 = 0.5;

impl Controls {
    pub fn new(bindings: Bindings) -> Self {
        Self {
            bindings,
            gilrs: Gilrs::new().ok(),
            pad_pressed: Vec::new(),
            capture: None,
        }
    }

    /// Nombre del primer mando conectado, si hay.
    pub fn gamepad_name(&self) -> Option<String> {
        let g = self.gilrs.as_ref()?;
        g.gamepads().next().map(|(_, p)| p.name().to_owned())
    }

    pub fn has_gamepad_support(&self) -> bool {
        self.gilrs.is_some()
    }

    /// Lee eventos del mando. Llamar una vez por frame, antes de `read`.
    /// Si se está configurando una tecla o botón, la primera pulsación se
    /// asigna aquí y no llega al juego.
    pub fn poll(&mut self, input: &egui::InputState) {
        self.pad_pressed.clear();
        if let Some(g) = &mut self.gilrs {
            while let Some(ev) = g.next_event() {
                if let gilrs::EventType::ButtonPressed(b, _) = ev.event {
                    if b != Button::Unknown {
                        self.pad_pressed.push(b);
                    }
                }
            }
        }
        match self.capture {
            Some(Capture::Key(a)) => {
                for e in &input.events {
                    if let egui::Event::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        ..
                    } = e
                    {
                        if *key != Key::Escape {
                            self.bindings.set_key(a, Some(*key));
                        }
                        self.capture = None;
                        break;
                    }
                }
            }
            Some(Capture::Pad(a)) => {
                if input.key_pressed(Key::Escape) {
                    self.capture = None;
                } else if let Some(&b) = self.pad_pressed.first() {
                    self.bindings.set_pad(a, Some(b));
                    self.capture = None;
                }
            }
            None => {}
        }
    }

    /// Estado de los controles para el juego.
    pub fn read(&self, input: &egui::InputState) -> Input {
        let pad = self
            .gilrs
            .as_ref()
            .and_then(|g| g.gamepads().next().map(|(_, p)| p));
        let held = |a: Action| -> bool {
            let key = self.bindings.key(a).is_some_and(|k| input.key_down(k));
            let button = match (pad, self.bindings.pad(a)) {
                (Some(p), Some(b)) => p.is_pressed(b),
                _ => false,
            };
            let stick = pad.is_some_and(|p| {
                let x = p.value(Axis::LeftStickX);
                let y = p.value(Axis::LeftStickY);
                match a {
                    Action::Up => y > STICK_DEADZONE,
                    Action::Down => y < -STICK_DEADZONE,
                    Action::Left => x < -STICK_DEADZONE,
                    Action::Right => x > STICK_DEADZONE,
                    _ => false,
                }
            });
            key || button || stick
        };
        let tapped = |a: Action| -> bool {
            self.bindings.key(a).is_some_and(|k| input.key_pressed(k))
                || self
                    .bindings
                    .pad(a)
                    .is_some_and(|b| self.pad_pressed.contains(&b))
        };
        let state = |f: &dyn Fn(Action) -> bool| JoypadButtonState {
            up: f(Action::Up),
            down: f(Action::Down),
            left: f(Action::Left),
            right: f(Action::Right),
            a: f(Action::A),
            b: f(Action::B),
            start: f(Action::Start),
            select: f(Action::Select),
        };
        Input {
            held: state(&held),
            tapped: state(&tapped),
            fast_forward: held(Action::FastForward),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrip() {
        let mut b = Bindings::default();
        b.set_key(Action::A, Some(Key::K));
        b.set_pad(Action::B, Some(Button::West));
        b.set_key(Action::Select, None);
        b.ff_speed = 8;
        assert_eq!(Bindings::from_config(&b.to_config()), b);
    }

    #[test]
    fn defaults_survive_garbage() {
        assert_eq!(
            Bindings::from_config("nonsense;;x=1|2"),
            Bindings::default()
        );
        assert_eq!(Bindings::from_config("speed=7").ff_speed, 3);
    }

    #[test]
    fn rebinding_steals_the_key() {
        let mut b = Bindings::default();
        b.set_key(Action::B, Some(Key::X)); // X era A
        assert_eq!(b.key(Action::B), Some(Key::X));
        assert_eq!(b.key(Action::A), None);
        b.set_pad(Action::A, Some(Button::South)); // South era B
        assert_eq!(b.pad(Action::B), None);
    }

    #[test]
    fn every_pad_button_has_a_name() {
        for (b, n, _) in PAD_BUTTONS {
            assert_eq!(pad_from_name(n), Some(b));
        }
    }
}

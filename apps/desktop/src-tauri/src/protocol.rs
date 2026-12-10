//! The text lines that the tray process and the window process send to each other on a pipe.

use std::fmt;

use serde::{Deserialize, Serialize};
use tauri::Theme;

/// The theme setting of the app. `System` follows the system theme, and changes when it changes.
#[rustfmt::skip]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode { Light, Dark, #[default] System }

impl ThemeMode {
    pub fn parse(text: &str) -> Option<Self> {
        [Self::Light, Self::Dark, Self::System].into_iter().find(|mode| mode.to_string() == text.trim())
    }

    /// `None` makes Tauri follow the system.
    pub fn theme(self) -> Option<Theme> {
        [Some(Theme::Light), Some(Theme::Dark), None][self as usize]
    }
}

impl fmt::Display for ThemeMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(["light", "dark", "system"][*self as usize])
    }
}

/// One line on the pipe. `Eval` (tray to window) runs a script in the page, only in automation mode.
/// `Vpn` is one line of JSON from `vpn.rs`: the view (tray to window) or a command (back).
#[rustfmt::skip]
#[derive(Debug, PartialEq)]
pub enum Message { Theme(ThemeMode), Focus, Close, Eval(String), Vpn(String) }

impl Message {
    pub fn parse(line: &str) -> Option<Self> {
        match line.trim() {
            "focus" => Some(Self::Focus),
            "close" => Some(Self::Close),
            line => match line.split_once(' ')? {
                ("eval", script) => Some(Self::Eval(script.to_owned())),
                ("vpn", json) => Some(Self::Vpn(json.to_owned())),
                ("theme", theme) => ThemeMode::parse(theme).map(Self::Theme),
                _ => None,
            },
        }
    }
}

impl fmt::Display for Message {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Theme(theme) => write!(formatter, "theme {theme}"),
            Self::Focus => formatter.write_str("focus"),
            Self::Close => formatter.write_str("close"),
            Self::Eval(script) => write!(formatter, "eval {script}"),
            Self::Vpn(json) => write!(formatter, "vpn {json}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_message_survives_a_trip_through_text() {
        let themes = [ThemeMode::Dark, ThemeMode::Light, ThemeMode::System].map(Message::Theme);
        let others = [Message::Focus, Message::Close, Message::Eval("document.title".to_owned())];
        let vpn = Message::Vpn(r#"{"cmd":"connect","profile":"Util-Server"}"#.to_owned());
        for message in themes.into_iter().chain(others).chain([vpn]) {
            assert_eq!(Message::parse(&message.to_string()), Some(message));
        }
        assert_eq!(Message::parse("theme purple"), None);
        assert_eq!(Message::parse(""), None);
    }
}

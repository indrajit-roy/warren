//! The text lines that the tray process and the window process send to each other on a pipe.

use std::fmt;

use serde::{Deserialize, Serialize};
use tauri::Theme;

/// The theme setting of the app. The user selects one of the three.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    Dark,
    /// The app has the theme of the system, and changes when the system changes.
    System,
}

impl ThemeMode {
    /// Reads a setting from its text name. Example: `ThemeMode::parse("dark")` gives
    /// `Some(ThemeMode::Dark)`.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim() {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            "system" => Some(Self::System),
            _ => None,
        }
    }

    /// Gives the theme to set in Tauri. `None` makes Tauri follow the system.
    pub fn theme(self) -> Option<Theme> {
        match self {
            Self::Light => Some(Theme::Light),
            Self::Dark => Some(Theme::Dark),
            Self::System => None,
        }
    }
}

impl fmt::Display for ThemeMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        })
    }
}

/// One message on the pipe. Each message is one line of text.
#[derive(Debug, PartialEq)]
pub enum Message {
    /// "The theme setting is now this." Each side sends it when its user changes the setting.
    Theme(ThemeMode),
    /// Tray to window: come to the front.
    Focus,
    /// Tray to window: close the window.
    Close,
    /// Tray to window: run this script in the web page. The window process obeys it only in
    /// automation mode, so tests can read and click the page with no screen.
    Eval(String),
    /// One line of JSON about the VPN. Tray to window: the VPN view. Window to tray: a command.
    /// `vpn.rs` defines both shapes.
    Vpn(String),
}

impl Message {
    /// Reads a message from one line. Example: `Message::parse("theme dark")`.
    pub fn parse(line: &str) -> Option<Self> {
        let line = line.trim();
        if let Some(script) = line.strip_prefix("eval ") {
            return Some(Self::Eval(script.to_owned()));
        }
        if let Some(json) = line.strip_prefix("vpn ") {
            return Some(Self::Vpn(json.to_owned()));
        }
        match line {
            "focus" => Some(Self::Focus),
            "close" => Some(Self::Close),
            other => other
                .strip_prefix("theme ")
                .and_then(ThemeMode::parse)
                .map(Self::Theme),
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
        for message in [
            Message::Theme(ThemeMode::Dark),
            Message::Theme(ThemeMode::Light),
            Message::Theme(ThemeMode::System),
            Message::Focus,
            Message::Close,
            Message::Eval("document.title".to_owned()),
            Message::Vpn(r#"{"cmd":"connect","profile":"Util-Server"}"#.to_owned()),
        ] {
            assert_eq!(Message::parse(&message.to_string()), Some(message));
        }
        assert_eq!(Message::parse("theme purple"), None);
        assert_eq!(Message::parse(""), None);
    }
}

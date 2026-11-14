//! The text lines that the tray process and the window process send to each other on a pipe.

use std::fmt;

use tauri::Theme;

/// Reads a theme from its text name. Example: `parse_theme("dark")` gives `Some(Theme::Dark)`.
pub fn parse_theme(text: &str) -> Option<Theme> {
    match text.trim() {
        "dark" => Some(Theme::Dark),
        "light" => Some(Theme::Light),
        _ => None,
    }
}

/// One message on the pipe. Each message is one line of text.
#[derive(Debug, PartialEq)]
pub enum Message {
    /// "The theme is now this." Each side sends it when its user changes the theme.
    Theme(Theme),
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
                .and_then(parse_theme)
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
            Message::Theme(Theme::Dark),
            Message::Theme(Theme::Light),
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

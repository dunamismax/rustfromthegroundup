//! Line-based chat protocol parsing and nickname validation.

/// A parsed command sent by a connected chat client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientCommand {
    /// `/nick <name>` -- change the caller's nickname.
    Nick(String),
    /// `/who` -- list all connected nicknames in sorted order.
    Who,
    /// `/quit` -- disconnect cleanly.
    Quit,
    /// Any non-command text line broadcast to the rest of the room.
    Say(String),
}

/// An event broadcast across all connected clients via `tokio::sync::broadcast`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatEvent {
    pub sender_id: u64,
    pub line: String,
}

/// Parses one newline-terminated line into a [`ClientCommand`].
///
/// Blank lines return `None` so accidental empty enters are ignored.
#[must_use]
pub fn parse_command(raw_line: &str) -> Option<ClientCommand> {
    let trimmed = raw_line.trim_end_matches(['\r', '\n']).trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some(rest) = trimmed.strip_prefix("/nick") {
        let candidate = rest.trim();
        return Some(ClientCommand::Nick(candidate.to_string()));
    }
    if trimmed == "/who" {
        return Some(ClientCommand::Who);
    }
    if trimmed == "/quit" {
        return Some(ClientCommand::Quit);
    }

    Some(ClientCommand::Say(trimmed.to_string()))
}

/// Validates a requested nickname: 1..=20 ASCII letters, digits, `_`, or `-`.
pub fn validate_nickname(raw: &str) -> Result<String, String> {
    let name = raw.trim();
    if name.is_empty() {
        return Err("nickname cannot be empty".to_string());
    }
    if name.len() > 20 {
        return Err("nickname must be at most 20 characters".to_string());
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err("nickname may only use ASCII letters, digits, '_' or '-'".to_string());
    }
    Ok(name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_commands_and_ignores_blank_lines() {
        assert_eq!(parse_command("   \r\n"), None);
        assert_eq!(
            parse_command("/nick ada\r\n"),
            Some(ClientCommand::Nick("ada".to_string()))
        );
        assert_eq!(parse_command("/who\n"), Some(ClientCommand::Who));
        assert_eq!(parse_command("/quit"), Some(ClientCommand::Quit));
        assert_eq!(
            parse_command("  hello room!\r\n"),
            Some(ClientCommand::Say("hello room!".to_string()))
        );
    }

    #[test]
    fn validates_nickname_rules() {
        assert_eq!(validate_nickname("ada_01"), Ok("ada_01".to_string()));
        assert!(validate_nickname("").is_err());
        assert!(validate_nickname("name with spaces").is_err());
        assert!(validate_nickname(&"a".repeat(21)).is_err());
    }
}

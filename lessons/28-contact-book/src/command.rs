//! Command enum and line parser (`src/command.rs`).

#[derive(Debug)]
pub enum Command {
    Add {
        name: String,
        phone: String,
        email: String,
    },
    Find(String),
    Edit {
        name: String,
        phone: String,
        email: String,
    },
    Delete(String),
    List,
    Help,
    Quit,
}

fn split_three_fields(rest: &str, usage: &str) -> Result<(String, String, String), String> {
    let mut parts = rest.split('|');
    let Some(first) = parts.next() else {
        return Err(String::from(usage));
    };
    let Some(second) = parts.next() else {
        return Err(String::from(usage));
    };
    let Some(third) = parts.next() else {
        return Err(String::from(usage));
    };
    if parts.next().is_some() {
        return Err(String::from(usage));
    }
    Ok((
        first.trim().to_string(),
        second.trim().to_string(),
        third.trim().to_string(),
    ))
}

pub fn parse_command(line: &str) -> Result<Command, String> {
    let trimmed = line.trim();
    let (verb, rest) = match trimmed.split_once(char::is_whitespace) {
        Some((v, r)) => (v.to_ascii_lowercase(), r.trim()),
        None => (trimmed.to_ascii_lowercase(), ""),
    };

    match verb.as_str() {
        "add" => {
            let (name, phone, email) =
                split_three_fields(rest, "add requires '<name> | <phone> | <email>'")?;
            Ok(Command::Add { name, phone, email })
        }
        "edit" => {
            let (name, phone, email) =
                split_three_fields(rest, "edit requires '<name> | <phone> | <email>'")?;
            Ok(Command::Edit { name, phone, email })
        }
        "find" => {
            if rest.is_empty() {
                return Err(String::from("find requires '<name>'"));
            }
            Ok(Command::Find(String::from(rest)))
        }
        "delete" => {
            if rest.is_empty() {
                return Err(String::from("delete requires '<name>'"));
            }
            Ok(Command::Delete(String::from(rest)))
        }
        "list" => Ok(Command::List),
        "help" => Ok(Command::Help),
        "quit" | "exit" => Ok(Command::Quit),
        other => Err(format!("unknown command '{other}' (type 'help')")),
    }
}

#[cfg(test)]
mod tests {
    use super::{Command, parse_command};

    #[test]
    fn parses_all_valid_commands() {
        assert!(matches!(
            parse_command("add Ada | 555-0101 | ada@example.com"),
            Ok(Command::Add { name, phone, email })
                if name == "Ada" && phone == "555-0101" && email == "ada@example.com"
        ));
        assert!(matches!(
            parse_command("FIND Ada"),
            Ok(Command::Find(name)) if name == "Ada"
        ));
        assert!(matches!(
            parse_command("edit Ada | 555-0199 | ada@new.org"),
            Ok(Command::Edit { .. })
        ));
        assert!(matches!(
            parse_command("delete Ada"),
            Ok(Command::Delete(name)) if name == "Ada"
        ));
        assert!(matches!(parse_command("list"), Ok(Command::List)));
        assert!(matches!(parse_command("help"), Ok(Command::Help)));
        assert!(matches!(parse_command("quit"), Ok(Command::Quit)));
    }

    #[test]
    fn rejects_malformed_or_unknown_commands() {
        assert!(parse_command("add only-one").is_err());
        assert!(parse_command("add a | b | c | extra").is_err());
        assert!(parse_command("find").is_err());
        assert!(parse_command("delete   ").is_err());
        assert!(parse_command("fly away").is_err());
    }
}

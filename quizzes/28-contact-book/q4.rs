enum Command {
    Find(String),
    Quit,
}

fn parse(line: &str) -> Result<Command, &str> {
    if line == "quit" {
        return Ok(Command::Quit);
    }
    let Some((verb, arg)) = line.split_once(' ') else {
        return Err("bad");
    };
    if verb == "find" {
        Ok(Command::Find(String::from(arg)))
    } else {
        Err("unknown")
    }
}

fn main() {
    match parse("find ada") {
        Ok(Command::Find(name)) => println!("find: {name}"),
        Ok(Command::Quit) => println!("quit"),
        Err(_) => println!("err"),
    }
}

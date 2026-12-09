mod state {
    pub enum State {
        Ready,
    }
}

use state::State;

fn main() {
    let s = State::Ready;
    match s {
        State::Ready => println!("ready"),
    }
}

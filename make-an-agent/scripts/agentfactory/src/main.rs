use std::{env, io};

fn main() -> io::Result<()> {
    agentfactory::run(env::args().skip(1))
}

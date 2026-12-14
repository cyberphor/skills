use std::{env, io};

fn main() -> io::Result<()> {
    adrfactory::run(env::args().skip(1))
}

use clap::Parser;

#[derive(Parser, Debug)]
struct Args {
    command: String,
}

fn main() {
    let args = Args::parse();
    println!("{:?}", args);
}

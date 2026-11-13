use clap::Command;

fn main() {
    let _matches = Command::new("echor")
        .version("0.1.0")
        .author("Hings Lim <mail@hingslim.com")
        .about("Rust version of echo")
        .get_matches();
}

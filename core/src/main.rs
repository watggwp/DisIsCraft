fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if !(2..=3).contains(&args.len()) || args[0] != "status" {
        eprintln!("disiscraft status HOST [PORT]");
        std::process::exit(2)
    }
    let port = args
        .get(2)
        .map(String::as_str)
        .unwrap_or("25565")
        .parse()
        .unwrap_or(0);
    match disiscraft::status(&args[1], port) {
        Ok(data) => println!("{data}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    }
}

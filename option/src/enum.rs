use std::io;

enum GovType {
    Democracy,
    Monarchy
}
fn main() {
    let mut var : Option<GovType> = None;
    let cond : Option<bool> = get_input("Type 1 or 0");

    if cond.expect("Failed to convert input to a true/false value") {
        var = Some(GovType::Democracy);
    } else if true {
        var = Some(GovType::Monarchy);
    }
    match var {
        Some(GovType::Democracy) => println!("Democracy"),
        Some(GovType::Monarchy) => println!("Monarchy"),
        _ => println!("Unknown case"),
    }
}

fn get_input(prompt : &str) -> Option<bool> {
    let mut buffer = String::new(); /* allocate memory for the string */
    let stdin = io::stdin();
    println!("{prompt}");
    stdin.read_line(&mut buffer).expect("failed to read from stdin");
    match buffer.as_str() {
        "1\n" | "yes\n" | "y\n" | "!\n" | "Y\n" => Some(true),  /* returns true */
        "0\n" | "no\n" | "n\n" | ")\n" | "N\n" => Some(false),  /* returns false */
        _ => None /* returns None if nothing matched */
    }
}

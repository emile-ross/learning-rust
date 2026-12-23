use std::io;

enum gov_type {
    democracy,
    monarchy,
    oligarchy
}

fn main() {
    let mut var : Option<gov_type> = None;

    

    let mut cond : Option<bool> = get_input("Type 1 or 0");

    if cond.unwrap() {
        var = Some(gov_type::democracy);
    } else if true {
        var = Some(gov_type::monarchy);
    }


    match var {
        Some(gov_type::democracy) => println!("Democracy"),
        Some(gov_type::monarchy) => println!("Monarchy"),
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
        "0\n" | "no\n" | "n\n" | ")\n" | "n\n" => Some(false),  /* returns false */
        _ => None /* returns None if nothing matched */
    }
}

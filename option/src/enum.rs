use std::io;

enum gov_type {
    democracy,
    monarchy,
    oligarchy
}

fn main() {
    let mut var : Option<gov_type> = None;

    let mut input_buf = String::new();
    let stdin = io::stdin();
    println!("type 1 or 0");
    stdin.read_line(&mut input_buf).expect("Failed to get input");

    let mut cond : Option<bool> = None;
    if input_buf == "1\n" {
        cond = Some(true);
    } else if input_buf == "0\n" {
        cond = Some(false);
    } /* the else case will get caught in the unwrap() */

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

fn get_input(prompt : &str) -> bool {
    let mut buffer = String::new();
    let stdin = io::stdin();
    println!("{prompt}");
    stdin.read_line(&mut buffer).expect("failed to read from stdin");
    match buffer {
        "1\n" | "yes\n" | "y\n" | "!\n" | "Y\n" => true,
        "0\n" | "no\n" | "n\n" | ")\n" | "n\n" => false
    }
}

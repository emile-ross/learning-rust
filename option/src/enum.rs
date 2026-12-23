use std::io;

enum gov_type {
    democracy,
    monarchy,
    oligarchy
}



fn main() {
    let var : Option<gov_type> = None;

    let mut input_buf = String::new();
    let stdin = io::stdin();
    println!("type 1 or 0");
    stdin.read_line(&mut input_buf).expect("Failed to get input");

    let cond : Option<bool> = None;
    if input_buf == "1\n" {
        cond = Some(true);
    } else {
        cond = Some(false);
    }


    if cond.unwrap() {
        var = Some(gov_type::democracy);
    } else if true {
        var = Some(gov_type::monarchy);
    }


    match var {
        Some(gov_type::democracy) => println!("Democracy"),
        Some(gov_type::monarchy) => println!("Monarchy"),
        _ => println!("Unknown case");
    }
}

use std::io;

fn main() {

    let mut a : Option<i32> = None;

    let mut buffer = String::new();
    let stdin = io::stdin();
    stdin.read_line(&mut buffer).expect("Failed to get input");

    let var : bool = buffer == "no\n" || buffer == "n\n";
    
    println!("{var}");

    if var {
        a = Some(10);
    }


    /* potentially prints uninitialised memory */
    match a {
        Some(value) => println!("{value}"),
        None => println!("No value assigned"),
    }

    if let Some(x) = a {
        println!("{x}");
    } else {
        println!("No value assigned");
    }

    /* crashes if it's uninitialised */
    println!("{}", a.unwrap());

}

use std::io;

fn main() {
    let a : i32;

    let mut buffer = String::new();
    let stdin = io::stdin();
    stdin.read_line(&mut buffer).expect("Failed to get input");

    let var : bool = buffer == "no" || buffer == "n";
    
    println!("{var}");

    if var {
        a = 10;
    }


    /* potentially prints uninitialised memory */
    println!("{a}");
}

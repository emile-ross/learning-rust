use std::io;

fn main() {

    let mut a : Option<i32> = None;

    let mut buffer = String::new();
    let stdin = io::stdin();
    println!("Type something (Y/n)");
    stdin.read_line(&mut buffer).expect("Failed to get input");

    let var : bool = buffer == "no\n" || buffer == "n\n";
    
    println!("your input: {var}");

    if var {
        println!("assigned 10 to a");
        a = Some(10);
    }

    /* potentially prints uninitialised memory */
    match a {
        Some(value) => println!("{value}"),
        None => {
            a = Some(12);
            println!("assigned a new value to a");
        }
    }

    if let Some(x) = a {
        println!("{x}");
    } else {
        println!("No value assigned");
    }

    /* unwrap_or()  returns the value passed into 
     * the function if the Option is None (NULL) */

    // println!("{}", a.unwrap_or(0));

    /* crashes if Option is None */
    println!("{}", a.unwrap());

}

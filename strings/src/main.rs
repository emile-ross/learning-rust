use std::process::exit;
fn main() {
    let read_only_str : &str = "Hello World";

    /* doing this: 
    let read_only_String : String = read_only_str;
    will produce this error:
  |
4 |     let read_only_String : String = read_only_str;
  |                            ------   ^^^^^^^^^^^^^ expected `String`, found `&str`
    because &str cannot be modified since it is immutable 
    we need to take ownership using to_owned() or to_string()
    */
    let mutable_str : String = read_only_str.to_owned();
    let borrowed_referenec : &str = mutable_str.as_str();

    println!("{borrowed_referenec}");

    /* part 2 : Immutability */


    let mut mutable_string = "text".to_owned(); /* or .to_string() */
    /*  ^^^ mut is essential for editing the string (with push) */

    mutable_string.push(' ');   /* append a single character (space) */
    mutable_string.push_str("modified!");    /* append a string */

    println!("{mutable_string}");

    /* part 3 : C style strings with O(1) bit operations */

    let bytes: &[u8] = b"Hello";

    /* convert to &str without memory allocation */
    let normal_string : &str = std::str::from_utf8(bytes)
         .expect("Invalid UTF-8 characters");
    println!("{normal_string}");

    /* compare the pointers for the 2 strings */
    if bytes.as_ptr() == normal_string.as_ptr() {
        println!("No additional memory was allocated for normal_string");
        println!("both slices are the same address");
        println!("normal_string is a reference to \"bytes\"");
    } else {
        println!("memory was allocated");
        exit(1);
    }


    /* print and format bytes slice */
    println!("{:?}", bytes);

    return;
}

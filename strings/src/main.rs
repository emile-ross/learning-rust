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
}

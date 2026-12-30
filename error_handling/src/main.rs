

fn main() {
    /* part 1 */
    let invalid_str : &[u8] = &[b'H', b'i', 0xFF, b'!'];
    let valid_str : &[u8] = b"Hi!";


    /* convert & handle errors */
    match std::str::from_utf8(invalid_str) {
        Ok(text) => println!("{text}"),
        Err(msg) => println!("Error: {msg}"),
    }

    std::str::from_utf8(invalid_str).unwrap();
    std::str::from_utf8(invalid_str).expect("error message");
}

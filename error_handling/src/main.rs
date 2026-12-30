fn main() {
    let invalid_str : &[u8] = &[b'H', b'i', 0xFF, b'!'];
    let valid_str : &[u8] = b"Hi!";


    /* convert */
    let text = std::str::from_utf8(invalid_str).unwrap();

    println!("{text}");
}

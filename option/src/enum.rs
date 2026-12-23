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
    if input_buf == "1\n"
    {
        cond = Some(true);
    }
    else
    {
        cond = Some(false);
    }


}

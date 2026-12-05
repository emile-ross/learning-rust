

fn main()
{
    let input : String  = "123".to_string();

    let result = input.parse::<i32>().unwrap();
    println!("str: {}\nint: {}", input, result);
}

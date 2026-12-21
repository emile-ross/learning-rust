
fn main()
{
    /* from https://stackoverflow.com/questions/30154541/how-do-i-concatenate-strings */
    let mut owned_string: String = "hello ".to_string();
    let another_owned_string: String = "world".to_string();
    
    owned_string.push_str(&another_owned_string);
    println!("{}", owned_string);
    println!("{}", another_owned_string);




    /* second part (String formatting) */
    let num : i8 = 10;
    let price : f32 = 44.10;

    let name : String = "Emile".to_string();
    let last_name : String = "Ross".to_string();
    let item : String = "apples".to_string();

    let new_string = format!("{name} {last_name} bought {num} {item} at {price:.2} dollars");
    print!("new formatted string : \'{}\'\n", new_string);
    
    /* third part integer formats */
    println!("part 3");

    let number : f64 = 3784.1728;
    let integer : i64 = number as i64;

    println!("default: {number}");
    println!("with hex {integer:.0x}");
    println!("with formatted hex {integer:06.0X}");
}

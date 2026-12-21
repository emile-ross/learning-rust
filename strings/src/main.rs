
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

    let new_string = format!("{name} {last_name} bought {num} {item} at {price} dollars\n");
    print!("{}", new_string);
}

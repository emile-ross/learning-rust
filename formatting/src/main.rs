
fn main()
{
    /* from https://stackoverflow.com/questions/30154541/how-do-i-concatenate-strings */
    let mut owned_string: String = "hello ".to_string();
    let another_owned_string: String = "world".to_string();
    
    owned_string.push_str(&another_owned_string);
    /* only owned_string got modified */
    println!("{}", owned_string);
    println!("{}", another_owned_string);


    /* second part (String formatting) */
    let num : i8 = 10;
    let price : f32 = 44.1; /* formated with 2 points of decimal precision */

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

    /* fourth part
     * based on 'https://doc.rust-lang.org/std/fmt/' */
    
    let currency = "dollars";
    /* access arguments passed to the format with an index */
    /* {1} accesses the second argument (last_name) in this particular case */
    println!("{0} {1} bought {4} {5} at {2:.2} {3}", name, last_name, price, currency, num , item);
    
    /* {} gets the next argument */
    /* NOTE: might be illegal with some compilers even 
     * though the documentation is still showing this 
     * replace {} with {2} to run */
    println!("{3} {1} {} {0}", 'd', 'b', 'c', 'a');

    /* final part (combine everything) */
    println!("difference in dollars {1:+.2} $\ninteger converted to memory address: {0:#05X}", (integer / 2), price);

}

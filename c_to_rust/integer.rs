use std::convert::TryInto;

fn main()
{
    let input : String  = "123".to_string();

    /* simply crash the program */
    let result = input.parse::<i32>().unwrap();


    /* altenative attempting to emulate C behaviour */

    let temp : i64 = input.parse::<i64>().expect("Invalid integer\n");

    let _result_b : i32 = temp.try_into().expect("Out of bounds integer value\n");

    println!("str: {}\nint: {}", input, result);
}

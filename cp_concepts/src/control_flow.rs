/*if Expressions

the condition in the code must be a bool.
If the condition isn’t a bool, we’ll get an error
*/
// pub fn basic_if_expression() {
//     let number: i32 = 3;
//     if number {
//         println!("basic_if_expression")
//     }
// }

/*Using if in a let Statement

Because if is an expression, we can use it on the right side of
a let statement to assign the outcome to a variable
*/
pub fn if_in_let_statement() {
    let condition: bool = true;
    // the values that have the potential to be
    // results from each arm of the if must be the same type
    let number = if condition { 5 } else { 6 };
    println!("the value of number is: {number}")

    // If the types are mismatched, as in the following line, we’ll get an error:
    // let number = if condition { 5 } else { "six" };
    //     >>> expected integer, found `&str`

    /*
    This won’t work, because variables must have a single type,
    and Rust needs to know definitively at compile time what
    type the number variable is. Knowing the type of number lets the
    compiler verify the type is valid everywhere we use number.
    Rust wouldn’t be able to do that if the type of number was only determined
    at runtime; the compiler would be more complex and would
    make fewer guarantees about the code if it had to keep track of multiple
    hypothetical types for any variable.
    */
}

/*Repeating Code with loop

The loop keyword tells Rust to execute a block of code over and over again either
forever or until you explicitly tell it to stop.
 */
pub fn loop_keyword() {
    loop {
        println!("again!")
    }
}

/*Returning Values from Loops

you can add the value you want returned after the break expression
you use to stop the loop; that value will
be returned out of the loop so that you can use it
*/
pub fn returnin_value_from_loop() {
    let mut counter: i32 = 0;
    let result: i32 = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        };
    };
    println!("The result is {result}");
}

/*Disambiguating with Loop Labels

If you have loops within loops, break and continue apply to the innermost loop at that point.
You can optionally specify a loop label on a loop that you can then use
with break or continue to specify that those keywords apply to the labeled loop
instead of the innermost loop. Loop labels must begin with a single quote
 */
pub fn loop_labels() {
    let mut count: i32 = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining: i32 = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1
        }
        count += 1
    }
    println!("End count = {count}");
}

/*Streamlining Conditional Loops with while */
pub fn conditional_loop() {
    let mut number: i32 = 3;
    while number != 0 {
        println!("{number}");
        number -= 1
    }
    println!("LIFTOFF!!!")
}

/* Looping Through a Collection with for */
pub fn for_loop() {
    let a: [i32; 5] = [1, 2, 3, 4, 5];
    for element in a {
        println!("the element value is {element}")
    }
}

// Here’s what the countdown would look like using a
// for loop and the method rev, to reverse the range
pub fn for_with_rev() {
    for number in (1..4).rev() {
        println!("{number}");
    }
    println!("LIFTOFF!!!")
}

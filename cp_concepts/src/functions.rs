/*
Parameters

In function signatures, you must declare the type of each parameter.
This is a deliberate decision in Rust’s design
*/
pub fn print_labeled_measurement(x: i32, unit_label: char) {
    println!("The measurement is: {x}{unit_label}");
}

/*
Statements and Expressions

Note the x + 1 line without a semicolon at the end,
which is unlike most of the lines you’ve seen so far.
Expressions do not include ending semicolons.
If you add a semicolon to the end of an expression,
you turn it into a statement, and it will then not return a value.
*/
pub fn expression() {
    let y = {
        let x = 3;
        x + 1
    };

    println!("The value of y is: {y}");
}

/*
Functions with Return Values

we must declare a function's return type after an arrow (->)
*/

fn five() -> i32 {
    5

    // There are no function calls, macros, or even let statements in the five
    // function—just the number 5 by itself. That’s a perfectly valid function in Rust.

    // You can return early from a function by using the "return" keyword and
    //  specifying a value, but most functions return the last expression implicitly
}
pub fn return_values() {
    let x = five();
    println!("The value of x is: {x}")
}

pub fn plus_one(x: i32) -> i32 {
    x + 1
}

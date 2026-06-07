// src/variables.rs

pub fn imut_variables() {
    // -> uncomment the lines below for an error
    // let x = 5;
    // println!("The value of x is: {x}");
    // x = 6;
    // println!("The value of x is: {x}");
}

pub fn mut_variables() {
    // you can turn a varible mutable by using the "mut" keyword
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");
}

pub fn constants() {
    // "const" keyword instead of the "let" keyword,
    // and the type of the value must be annotated
    const THRE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    println!("{THRE_HOURS_IN_SECONDS}");
}

pub fn shadowing() {
    // you can declare a new variable with
    // the same name as a previous variable
    // by using the "let" keyword

    // it takes any uses of the variable name to itself
    // until either it itself is shadowed or the scope ends

    // Shadowing is different from marking a variable as mut
    // because we’ll get a compile-time error if we accidentally
    // try to reassign to this variable without using the "let" keyword.
    // By using "let", we can perform a few transformations
    // on a value but have the variable be immutable after those
    // transformations have completed.

    let x = 5;
    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");
}

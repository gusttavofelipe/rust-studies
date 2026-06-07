// WHAT IS OWNERSHIP?

// Ownership Rules:
// - Each value in Rust has an owner.
// - There can only be one owner at a time.
// - When the owner goes out of scope, the value will be dropped.
//
// Variable Scope:
// - A scope is the range within a program for which an item is valid.

fn main() {
    /* Scope */

    // "s" is not valid here, since it's not yet declared
    let s: &str = "hello"; // "s" is valid from this point forward
    // do stuff with "s"


    /* The String Type */

    // String literals are convenient, but they aren’t suitable for every situation in
    // which we may want to use text. One reason is that they’re immutable.
    // Another is that not every string value can be known when we write our code:
    // For example, what if we want to take user input and store it?
    // It is for these situations that Rust has the String type.
    // This type manages data allocated on the heap and as such is able to store an amount
    // of text that is unknown to us at compile time.
    // You can create a String from a string literal using the from function, like so:

    let s: String = String::from("hello");

    // This kind of string "can" be muted
    let mut ss = String::from("hello");
    ss.push_str(", world!");
    println!("{ss}");

    /* >>>>> So, what’s the difference here? Why can String be mutated but literals cannot?
    The difference is in how these two types deal with memory. <<<<< */


    /* Memory and Allocation */

    // In the case of a string literal, we know the contents at compile time, so the
    // text is hardcoded directly into the final executable. This is why string
    // literals are fast and efficient. But these properties only come from the
    // string literal’s immutability. Unfortunately, we can’t put a blob of memory
    // into the binary for each piece of text whose size is unknown at compile
    // time and whose size might change while running the program.

    // With the String type, in order to support a mutable, growable piece of text,
    // we need to allocate an amount of memory on the heap, unknown at compile time,
    // to hold the contents

    // To ensure memory safety, after the line let s2 = s1;, Rust considers s1 as no longer valid.
    // Therefore, Rust doesn’t need to free anything when s1 goes out of scope.
    // Check out what happens when you try to use s1 after s2 is created; it won’t work:

    // Uncomment
    // let s1: String = String::from("hello");
    // let s2: String = s1;
    
    // println!("{s1}, world!");
    
    // If you’ve heard the terms shallow copy and deep copy while working with other
    // languages, the concept of copying the pointer, length, and capacity without
    // copying the data probably sounds like making a shallow copy. But because Rust
    // also invalidates the first variable, instead of being called a shallow copy,
    // it’s known as a move. In this example, we would say that s1 was moved into s2

    // That solves the problem! With only s2 valid, when it goes out of scope it
    // alone will free the memory, and we’re done.
    
    // In addition, there’s a design choice that’s implied by this: Rust will never
    // automatically create “deep” copies of your data. Therefore, any automatic
    // copying can be assumed to be inexpensive in terms of runtime performance

    
    /* Scope and Assignment */
    
    // When you assign a completely new value to an existing variable,
    // Rust will call drop and free the original value’s memory immediately.
    // Consider this code, for example:
    
    let mut s: String = String::from("hello");
    s = String::from("ahoy");
    println!("{s}, world");
    
    // We initially declare a variable s and bind it to a String with the value
    // "hello". Then, we immediately create a new String with the value "ahoy" and
    // assign it to s. At this point, nothing is referring to the original value on
    // the heap at all.
    // The original string thus immediately goes out of scope. Rust will run the
    // drop function on it and its memory will be freed right away. When we print
    // the value at the end, it will be "ahoy, world!"

    
    /* Variables and Data Interacting with Clone */
    
    // If we do want to deeply copy the heap data of the String,
    // not just the stack data, we can use a common method called clone:

    let s1: String = String::from("hello");
    let s2: String = s1.clone();
    
    println!("s1 = {s1}, s2 = {s2}");
    
    
    /* Stack-Only Data: Copy */
    
    let x = 5;
    let y = x;

    println!("x = {x}, y = {y}");
    
    // this code seems to contradict what we just learned:
    // We don’t have a call to clone, but x is still valid and wasn’t moved into y
    
    // The reason is that types such as integers that have a known size at compile
    // time are stored entirely on the stack, so copies of the actual values are
    // quick to make. That means there’s no reason we would want to prevent x from
    // being valid after we create the variable y

    // The reason is that types such as integers that have a known size at compile
    // time are stored entirely on the stack, so copies of the actual values are
    // quick to make. That means there’s no reason we would want to prevent x from
    // being valid after we create the variable y. In other words, there’s no
    // difference between deep and shallow copying here, so calling clone wouldn’t
    // do anything different from the usual shallow copying, and we can leave it
    // out.

    // Rust has a special annotation called the Copy trait that we can place on
    // types that are stored on the stack, as integers are.
    // If a type implements the Copy trait, variables that
    // use it do not move, but rather are trivially copied, making them still valid
    // after assignment to another variable.

    
    /* Ownership and Functions */
        
    // The mechanics of passing a value to a function are similar to those when
    // assigning a value to a variable. Passing a variable to a function will move
    // or copy, just as assignment does. Listing 4-3 has an example with some
    // annotations showing where variables go into and out of scope.

    let s = String::from("hello");  // s comes into scope

    takes_ownership(s);             // s's value moves into the function...
                                    // ... and so is no longer valid here

    let x = 5;                      // x comes into scope

    makes_copy(x);                  // Because i32 implements the Copy trait,
                                    // x does NOT move into the function,
                                    // so it's okay to use x afterward.

                                    
    /* Return Values and Scope */

    // Returning values can also transfer ownership
    let s1 = gives_ownership();        // gives_ownership moves its return
                                       // value into s1

    let s2 = String::from("hello");    // s2 comes into scope

    let s3 = takes_and_gives_back(s2); // s2 is moved into
                                       // takes_and_gives_back, which also
                                       // moves its return value into s3
} // Here, s3 goes out of scope and is dropped. s2 was moved, so nothing
  // happens. s1 goes out of scope and is dropped.



fn takes_ownership(some_string: String) { // some_string comes into scope
    println!("{some_string}");
} // Here, some_string goes out of scope and `drop` is called. The backing
  // memory is freed.

fn makes_copy(some_integer: i32) { // some_integer comes into scope
    println!("{some_integer}");
} // Here, some_integer goes out of scope. Nothing special happens.

fn gives_ownership() -> String {       // gives_ownership will move its
                                       // return value into the function
                                       // that calls it

    let some_string = String::from("yours"); // some_string comes into scope

    some_string                        // some_string is returned and
                                       // moves out to the calling
                                       // function
}

// This function takes a String and returns a String.
fn takes_and_gives_back(a_string: String) -> String {
    // a_string comes into
    // scope

    a_string  // a_string is returned and moves out to the calling function
}
    
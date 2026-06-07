

fn main() {
    /* References and Borrowing */

    // Instead have to return the String to the calling function so that we can still
    // use the String after the call to calculate_length,
    // because the String was moved into calculate_length,
    // we can provide a reference to the String value. A reference is like
    // a pointer in that it’s an address we can follow to access the data stored at
    // that address; that data is owned by some other variable. Unlike a pointer, a
    // reference is guaranteed to point to a valid value of a particular type for
    // the life of that reference.

    let s1: String = String::from("hello");
    let len = calculate_lenght(&s1);
    println!("The lenght of {s1} is {len}");

    // note that we pass &s1 into calculate_length and, in its definition, we take
    // &String rather than String. These ampersands represent references, and they
    // allow you to refer to some value without taking ownership of it.

    // We call the action of creating a reference borrowing. As in real life, if a
    // person owns something, you can borrow it from them. When you’re done, you
    // have to give it back. You don’t own it

    // change(&s); // ERROR

    // Just as variables are immutable by default, so are references.
    // We’re not allowed to modify something we have a reference to
    
    /* Mutable References */
    
    // We can fix the code to allow us to modify a borrowed
    // value with just a few small tweaks that use, instead, a mutable reference.
    
    let mut s = String::from("hello");
    change(&mut s);

    // First, we change "s" to be mut. Then, we create a mutable reference with
    // &mut s where we call the change function and update the function signature
    // to accept a mutable reference with some_string: &mut String. This makes it
    // very clear that the change function will mutate the value it borrows.

    /*  The Slice Type */
    let s = String::from("hello world");

    let hello = &s[0..5];
    let world = &s[6..11];
    
    // With Rust’s .. range syntax, if you want to start at index 0,
    // you can drop the value before the two periods. In other words, these are equal:
    let slice = &s[0..2];
    let slice = &s[..2];

    // By the same token, if your slice includes the last byte of the String,
    // you can drop the trailing number. That means these are equal:
    let len = s.len();
    let slice = &s[3..len];
    let slice = &s[3..];

    // You can also drop both values to take a slice of
    // the entire string. So, these are equal:
    let len = s.len();
    
    let slice = &s[0..len];
    let slice = &s[..]; 

    first_word(&s);

    /*  Other Slices */

    let a = [3, 34, 43, 43, 3];
    let slice = &a[0..3];

    // This slice has the type &[i32]. It works the same way as string slices do,
    // by storing a reference to the first element and a length
    // You’ll use this kind of slice for all sorts of other collections
    
}

fn calculate_lenght(s: &String) -> usize {
    // "s" is a reference to a String
    return s.len();
} // Here, "s" goes out of scope. But because "s" does not have ownership of what
// it refers to, the String is not dropped.

// fn change(some_string: &String) {
//     some_string.push_str(", world");
// }

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            println!("{}", &s[0..i]);
            return &s[0..i]
        }
    }
    println!("{}", &s[..]);
    &s[..]
}

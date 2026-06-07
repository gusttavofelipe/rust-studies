/* Defining and Instantiating Structs */

pub struct User {
    pub active: bool,
    pub username: String,
    pub email: String,
    pub sign_in_count: u64
}

// pub fn build_user(email: String, username: String) -> User {
//     User {
//         active: false,
//         username: username,
//         email: email,
//         sign_in_count: 1
//     }
// }

/* Using the Field Init Shorthand */

// Because the parameter names and the struct field names are exactly
// the same, we can use the field init shorthand syntax

// Here, we’re creating a new instance of the User struct, which has a field named email.
// We want to set the email field’s value to the value in the email parameter of
// the build_user function. Because the email field and the email parameter have the same name,
// we only need to write email rather than email: email.

pub fn build_user(email: String, username: String) -> User {
    User {
        active: false,
        username,
        email,
        sign_in_count: 1
    }
}


/* Creating Different Types with Tuple Structs */

// Rust also supports structs that look similar to tuples, called tuple
// structs. Tuple structs have the added meaning the struct name provides but
// don’t have names associated with their fields; rather, they just have the
// types of the fields. Tuple structs are useful when you want to give the
// whole tuple a name and make the tuple a different type from other tuples,
// and when naming each field as in a regular struct would be verbose or
// redundant.

// To define a tuple struct, start with the struct keyword and the struct name
// followed by the types in the tuple. For example, here we define and use two
// tuple structs named Color and Point:

pub struct Color(pub i32, pub i32, pub i32);
pub struct Point(pub i32, pub i32, pub i32);


/* Defining Unit-Like Structs */

// You can also define structs that don’t have any fields! These are called unit-like
// structs because they behave similarly to ().

// Unit-like structs can be useful when you need to implement a trait on some type
// but don’t have any data that you want to store in the type itself

// To define AlwaysEqual, we use the struct keyword, the name we want, and
// then a semicolon. No need for curly brackets or parentheses!

// Then, we can get an instance of AlwaysEqual in the subject variable in a
// similar way: using the name we defined, without any curly brackets or
// parentheses.

// Imagine that later we’ll implement behavior for this type such that every
// instance of AlwaysEqual is always equal to every instance of any other
// type, perhaps to have a known result for testing purposes. We wouldn’t
// need any data to implement that behavior.

pub struct AlwaysEqual;

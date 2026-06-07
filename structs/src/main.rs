mod example_program;
mod structs;
use crate::example_program::{Rectangle, area, area_w_struct, area_w_tuples};
use crate::structs::{AlwaysEqual, Color, Point, User, build_user};

fn main() {
    // Note that the entire instance must be mutable;
    // Rust doesn’t allow us to mark only certain fields as mutable
    let mut user1: User = User {
        active: true,
        username: String::from("Gustavo"),
        email: String::from("gustavo@gmail.com"),
        sign_in_count: 1,
    };

    println!("User 1 - {}", user1.email);
    user1.email = String::from("felipe@gmail.com");
    println!("User 1 - {}", user1.email);

    let user2: User = build_user(String::from("costa@gmail.com"), String::from("Costa"));
    println!("User 2 - {} {}", user2.email, user2.username);

    /* Creating Instances with Struct Update Syntax */
    // It’s often useful to create a new instance of a struct that includes most of the
    // values from another instance of the same type, but changes some of them.
    // You can do this using struct update syntax.

    // The syntax .. specifies that the remaining fields not explicitly set should have
    // the same value as the fields in the given instance
    let user3: User = User {
        email: String::from("silva@gmail.com"),
        ..user2
    };

    println!("User3 - {}", user3.username);
    println!("User2 - {} {}", user2.sign_in_count, user2.active);
    // we can still use user2.sign_in_count, user2.active because
    // they implement the copy trait. bool and u64 are fixed-size types known at
    // compile time and stored directly on the stack.

    /* Tuple Structs */

    let black: Color = Color(0, 0, 0);
    let origin: Point = Point(343, 0, -34);

    // A function that takes a parameter of type Color cannot take a Point as an
    // argument, even though both types are made up of three i32 values.
    // Otherwise, tuple struct instances are similar to tuples in that you can
    // destructure them into their individual pieces, and you can use a .
    // followed by the index to access an individual value.

    println!("Point - {}", black.1);
    println!("Origin - {}", origin.0);

    // Unlike tuples, tuple structs require you to name the type of the struct
    // when you destructure them. For example, we would write:

    // let Point(x, y, z) = origin;

    // to destructure the values in the origin point into variables named x, y,
    // and z.

    let Color(u, v, w) = black;
    let Point(x, y, z) = origin;
    println!("Destructured Color = {u}, {v}, {w}");
    println!("Destructured Point = {x}, {y}, {z}");

    /* Defining Unit-Like Structs */

    let _subject: AlwaysEqual = AlwaysEqual;

    /* An Example Program Using Structs */

    let rectangle_area: u32 = area(32, 32);
    println!("rectangle area = {rectangle_area}");

    /* Refactoring with Tuples */

    let rectangle_area: u32 = area_w_tuples((32, 32));
    println!("rectangle area = {rectangle_area}");

    /* Refactoring with Structs */

    let rectangle1: Rectangle = Rectangle {
        width: 32,
        height: 32,
    };

    let rectangle_area: u32 = area_w_struct(&rectangle1);
    println!("rectangle area = {rectangle_area}");

    /* Adding Functionality with Derived Traits */

    // ust does include functionality to print out debugging information,
    // but we have to explicitly opt in to make that
    // functionality available for our struct
    // To do that, we add the outer attribute #[derive(Debug)]
    // just before the struct definition

    // #[derive(Debug)]
    // pub struct Rectangle {
    //     pub width: u32,
    //     pub height: u32,
    // }
    println!("rectangle = {rectangle1:#?}");

    // Another way to print out a value using the Debug format is to use the dbg!
    // macro, which takes ownership of an expression (as opposed to println!,
    // which takes a reference), prints the file and line number of where that
    // dbg! macro call occurs in your code along with the resultant value of that
    // expression, and returns ownership of the value.

    dbg!(&rectangle1);

    /* Methods */

    println!(
        "The area of the rectangle is {} square pixels",
        rectangle1.area()
    );

    if rectangle1.width() {
        println!(
            "The rectangle has a nonzero width; it is {}",
            rectangle1.width
        );
    }

    /* Methods with More Parameters */

    let rectangle2: Rectangle = Rectangle {
        width: 31,
        height: 30,
    };

    rectangle1.can_hold(&rectangle2);
    println!("Can rect1 hold rect2? {}", rectangle1.can_hold(&rectangle2));

    dbg!(&Rectangle::square(32));
}

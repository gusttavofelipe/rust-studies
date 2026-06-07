
/* Integer Types

 Signed - it may represent negative and postive numbers.
 Unsigned - it doesn't accept negatives, only 0 and postives.
+------------------------+--------+----------+
| Length                 | Signed | Unsigned |
+------------------------+--------+----------+
| 8-bit                  | i8     | u8       |
| 16-bit                 | i16    | u16      |
| 32-bit                 | i32    | u32      |
| 64-bit                 | i64    | u64      |
| 128-bit                | i128   | u128     |
| Architecture-dependent | isize  | usize    |
+------------------------+--------+----------+
*/

// -------------------------------------------------------------------------------

/* Floating-Point Types

two primitive types for floating-point numbers,
which are numbers with decimal points. Rust’s floating-point types are
f32 and f64, which are 32 bits and 64 bits in size, respectively.
The default type is f64 because on modern CPUs.

if you wanna use 32 float you shoud notate it with f32
*/
pub fn floats() {
    let x = 2.0; // f64 - standard type
    let y: f32 = 3.0; // f32
    println!("f64: {x}, f32: {y}")
}

pub fn numeric_operations() {
    // addition
    let sum = 5 + 10;

    // subtraction
    let difference = 95.5 - 4.3;

    // multiplication
    let product = 4 * 30;

    // division
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3;

    // remainder
    let remainder = 43 % 5;

    println!("addition: 5 + 10 = {sum}");
    println!("subtraction: 95.5 + 4.3 = {difference}");
    println!("multiplication: 4 * 30 = {product}");
    println!("division-quotient: 56.7 / 32.2 = {quotient}");
    println!("division-truncated: -5 / 3 = {truncated}"); // Results in -1
    println!("remainder: 43 % 5 = {remainder}");
}

pub fn boolean_type() {
    let true_ = true;
    let false_: bool = false; // with explicit type annotation

    println!("true: {true_}");
    println!("false: {false_}");
}

/* The Character Type

we specify char literals with single quotation marks.
"char" type is 4 bytes in size and represents a Unicode scalar value.
*/
pub fn character_type() {
    let letter = 's';
    let character: char = 'ℤ'; // with explicit type annotation
    let heart_eyed_cat = '😻';
    letter.to_string();
    character.to_string();
    heart_eyed_cat.to_string();
}

/* The Tuple Type

The tuple without any values has a special name, unit
*/
pub fn tuple_type() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);

    // To get the individual values out of a tuple,
    // you can use pattern matching to destructure
    // a tuple value, like this:
    let (x, y, z) = tup; // destructuring

    println!("[destructuring] The value of y is {y}");
    println!("[destructuring] The value of z is {z}");
    println!("[destructuring] The value of x is {x}");

    // you can access a tuple element directly by using a period (.)
    // followed by the index of the value we want to access.
    let five_hundred: i32 = tup.0;
    println!("[get-by-index] First element of tup is {five_hundred}")
}

/* The Array Type

 Unlike a tuple, every element of an array must have the same type.
 Unlike arrays in some other languages,
 arrays in Rust have a fixed length.

*/
pub fn array_type() {
    let numbers: [i32; 4] = [1, 3, 4, 5];

    // You can also initialize an array to contain the same value
    // for each element by specifying the initial value,
    // followed by a semicolon, and then the length of the array
    // in square brackets
    let more_numbers = [3; 5]; //
    // The array named a will contain 5 elements that will all be set
    // to the value 3 initially. This is the same as writing
    // let a = [3, 3, 3, 3, 3]; but in a more concise way
    println!(
        "[array-tip] let more_numbers = [3; 5] = {:#?}",
        more_numbers
    );

    // use "[index]" for accessing a single element in certain position
    let first = numbers[0];
    println!("first element from an array: {first}");
}

/* An Example Program Using Structs */

pub fn area(width: u32, height: u32) -> u32 {
    width * height
}

/* Refactoring with Tuples */

pub fn area_w_tuples(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}

/* Refactoring with Structs */

pub fn area_w_struct(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}
#[derive(Debug)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

/* Methods */

// Methods are similar to functions: We declare them with the fn keyword and
// a name, they can have parameters and a return value, and they contain some
// code that’s run when the method is called from somewhere else.

// Unlike functions, methods are defined within the context of a struct (or
// an enum or a trait object, and their first parameter is always self, which represents
// the instance of the struct the method is being called on.

// To define the function within the context of Rectangle, we start an impl
// (implementation) block for Rectangle. Everything within this impl block
// will be associated with the Rectangle type.

impl Rectangle {
    pub fn area(&self) -> u32 {
        return self.width * self.height;
    }

    pub fn width(&self) -> bool {
        self.width > 0
    }

    /* Methods with More Parameters */

    pub fn can_hold(&self, rectangle: &Rectangle) -> bool {
        self.height > rectangle.height && self.width > rectangle.width
    }

    /* Associated Functions */

    // All functions defined within an impl block are called associated
    // functions because they’re associated with the type named after the impl.
    
    // We can define associated functions that don’t have self as their first
    // parameter (and thus are not methods) because they don’t need an instance
    // of the type to work with. We’ve already used one function like this: the
    // String::from function that’s defined on the String type.
    
    // Associated functions that aren’t methods are often used for constructors
    // that will return a new instance of the struct. These are often called new,
    // but new isn’t a special name and isn’t built into the language.
    
    // For example, we could choose to provide an associated function named
    // square that would have one dimension parameter and use that as both width
    // and height, thus making it easier to create a square Rectangle rather than
    // having to specify the same value twice:

    pub fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

/* Multiple impl Blocks */

// Each struct is allowed to have multiple impl blocks
// There’s no reason to separate these methods into multiple impl blocks here,
// but this is valid syntax.

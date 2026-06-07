# RUST COMMANDS GUIDE
`rustc file_path`:
	compiles the code file.

`./target/debug/binary_name`:
	runs the binary compiled.

## USING CARGO
`cargo new`:
    creates a project.

`cargo init`:
    initialize a project in an existing codebase
    (you must move all your code to a /src dir
    to have all cargo's powers).

`cargo build`:
	compiles the code file.

`cargo run`:
	compiles the code file and runs the binary compiled.

`cargo check`:
    quickly checks the code to make sure it compiles
    but doesn’t produce an executable.
    
    much faster than `cargo build` because it skips
    the step of producing an executable.

`cargo build --release`:
    when the project is ready for release
    use this command to compile it with optimizations.
    
    it will create an executable in target/release
    instead of target/debug.
    
    the optimizations make the Rust code run faster, 
    but turning them on lengthens the time it takes
    for the program to compile.

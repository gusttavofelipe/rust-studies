#![allow(dead_code)]

mod _practice_3_cpc;
use _practice_3_cpc::{generate_fibo_number, temperature_converter};
mod variables;
use variables::{constants, imut_variables, mut_variables, shadowing};
mod data_types;
use data_types::{
    array_type, boolean_type, character_type, floats, numeric_operations, tuple_type,
};
mod functions;
use functions::{expression, plus_one, print_labeled_measurement, return_values};
mod control_flow;
use control_flow::{
    conditional_loop, for_loop, for_with_rev, if_in_let_statement, loop_labels,
    returnin_value_from_loop,
};

fn main() {
    // VARIABLES
    imut_variables();
    mut_variables();
    constants();
    shadowing();

    // DATA TYPES
    floats();
    numeric_operations();
    character_type();
    boolean_type();
    tuple_type();
    array_type();

    // FUNCTIONS
    print_labeled_measurement(234, 'h');
    return_values();
    expression();
    let x = plus_one(5);
    println!("the value of x is: {x}");

    // CONTROL FLOW
    // basic_if_expression();
    // loop_keyword();
    if_in_let_statement();
    returnin_value_from_loop();
    loop_labels();
    conditional_loop();
    for_loop();
    for_with_rev();

    // PRACTICE
    temperature_converter(123323.0, 'C');
    temperature_converter(68495.0, 'f');
    generate_fibo_number(67);
}

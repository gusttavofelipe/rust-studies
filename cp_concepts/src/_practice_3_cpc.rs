/*
try building programs to do the following:

Convert temperatures between Fahrenheit and Celsius.: C=(F-32)*5/9, F=C*9/5+32
Generate the nth Fibonacci number.
Print the lyrics to the Christmas carol “The Twelve Days of Christmas,” taking advantage of the repetition in the song.
*/

// TEMPERATURE CONVERTER
pub fn temperature_converter_(temperature: f64, to: char) -> f64 {
    let mut converted_temperature: f64 = 0.0;
    if to.to_ascii_lowercase() == 'c' {
        converted_temperature = (temperature - 32.0) * (5.0 / 9.0)
    } else if to.to_ascii_lowercase() == 'f' {
        converted_temperature = temperature * 9.0 / 5.0 + 32.0
    } else {
        println!("Unsupported conversion")
    }
    println!("{converted_temperature}");
    return converted_temperature;
}

pub fn temperature_converter(temperature: f64, to: char) -> f64 {
    let converted_temperature = if to.to_ascii_lowercase() == 'c' {
        (temperature - 32.0) * 5.0 / 9.0
    } else if to.to_ascii_lowercase() == 'f' {
        temperature * 9.0 / 5.0 + 32.0
    } else {
        panic!("Unsupported conversion");
    };
    println!("{converted_temperature}");
    return converted_temperature;
}

// FIBO NTH NUMBER GENERATOR
pub fn generate_fibo_number(position: u64) -> u64 {
    if position == 0 {
        return 0;
    };
    if position == 1 {
        return 1;
    };

    let mut previous_value: u64 = 0;
    let mut current_value: u64 = 1;

    for _ in 2..=position {
        let next_value: u64 = previous_value + current_value;
        previous_value = current_value;
        current_value = next_value
    }
    println!("{current_value}");
    return current_value;
}


// 
fn main() {
    let x = 5;
    println!("Value of x is: {}", x);

    let x = 6;
    println!("Value of x is: {}", x);

    const _SUBSCRIBER_COUNT: u32 = 100_000;

    // Integers
    let _a = 98_222; // Decimal
    let _b = 0xff; // Hex
    let _c = 0o77; // Octal
    let _d = 0b1111_0000; // Binary
    let _e = b'A'; // u8

    // Floating point numbers
    let _f = 2.0;
    let _g: f32 = 3.0;

    let _sum = 5 + 10;
    let _difference = 95.5 - 4.3;
    let _product = 4 * 30;
    let _quotient = 56.7 / 32.2;
    let _remainder = 43 % 5;

    // Booleans
    let _t = true;
    let _f: bool = false;

    // Characters
    let _c = 'z';
    let _z: char = 'ℤ';
    let _heart_eyed_cat = '😻';

    // Compound types
    let tup: (&str, i32) = ("Let's Get Rusty", 100_000);
    let (_channel, _sub_count) = tup;
    let _sub_count = tup.1;

    let error_codes = [200, 404, 500];
    let _not_found = error_codes[1];
    // let x = error_codes[3];

    let _byte = [0, 8];

    let sum = my_function(2, 3);
    println!("The sum is: {}", sum);

    // Control flow
    let number = 5;

    if number < 10 {
        println!("Condition was true");
    } else if number < 22 {
        println!("Condition was true");
    } else {
        println!("Condition was false");
    }

    let condition = true;
    let _number = if condition { 5 } else { 6 };

    let mut counter = 0;

    // Infinite loop with break value
    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter;
        }
    };

    println!("The result is {}", result);

    // While loop
    let mut number = 3;

    while number != 0 {
        println!("{}!", number);

        number -= 1;
    }

    println!("LIFTOFF!!!");

    // For loop
    let a = [10, 20, 30, 40, 50];

    for element in a.iter() {
        println!("The value is: {}", element);
    }

    for number in 1..4 {
        println!("{}!", number);
    }
}

fn my_function(x: i32, y: i32) -> i32 {
    println!("The value of x is: {}", x);
    println!("The value of y is: {}", y);

    x + y
}

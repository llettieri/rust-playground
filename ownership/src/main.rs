fn main() {
    /*
    --- Ownership rules ---

    1. Each value in Rust has a variable that's called its owner.
    2. There can only be one owner at a time.
    3. When the owner goes out of scope, the value will be dropped.
    */

    {
        let _s: &str = "hello"; // value is on the stack
        let _s: String = String::from("hello"); // value is on the heap
    }

    let x = 5;
    let _y = x; // copy

    let s1 = String::from("hello");
    let _s2 = s1.clone();

    println!("{}, world!", s1);

    // let s = String::from("hello");
    // takes_ownership(s);
    // println!("{}", s);

    let x = 5;
    makes_copy(x);
    println!("{}", x);

    let s1 = gives_ownership();
    let s2 = String::from("hello");
    let s3 = takes_and_gives_back(s2);
    println!("s1 = {}, s3 = {}", s1, s3);

    let s1 = String::from("hello");
    let len = calculate_length(&s1);
    println!("The length of '{}' is {}.", s1, len);
}

fn _takes_ownership(some_string: String) {
    println!("{}", some_string);
}

fn makes_copy(some_integer: i32) {
    println!("{}", some_integer);
}

fn gives_ownership() -> String {
    let some_string = String::from("hello");

    some_string
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string
}

fn calculate_length(some_string: &String) -> usize {
    let length = some_string.len();

    length
}

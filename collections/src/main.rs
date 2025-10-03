use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;

fn define_elements() {
    let _a = [1, 2, 3];

    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    {
        let _v2 = vec![1, 2, 3];
    }
}

fn access_elements() {
    let mut v = vec![1, 2, 3, 4, 5];

    for i in &mut v {
        println!("{}", i);

        *i += 50;
    }

    let third = &v[2];
    println!("The third element is {}", third);

    match v.get(20) {
        Some(third) => println!("The third element is {}", third),
        None => println!("There is no third element."),
    }

    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];

    match &row[1] {
        SpreadsheetCell::Int(i) => println!("{}", i),
        _ => println!("Not an int!"),
    }
}

fn string_elements() {
    let s1 = String::new();
    let s2 = "initial value";
    let s3 = s2.to_string();
    let s4 = String::from("initial value");

    println!("{} {} {} {}", s1, s2, s3, s4);

    let mut s = String::from("foo");
    s.push_str("bar");
    s.push_str("!");

    let s3 = s1 + &s2;

    println!("{}", s3);

    let hello = String::from("hello");

    // Bytes method
    for byte in hello.bytes() {
        println!("{}", byte)
    }

    // Scalar method
    for char in hello.chars() {
        println!("{}", char)
    }

    // Grapheme method
    for graph in hello.graphemes(true) {
        println!("{}", graph)
    }
}

fn hashmap_elements() {
    let blue = String::from("Blue");
    let yellow = String::from("Yellow");

    let mut scores = HashMap::new();
    scores.insert(&blue, 10);
    scores.insert(&blue, 20);

    scores.entry(&yellow).or_insert(30);
    scores.entry(&yellow).or_insert(40);

    let blue_score = scores.get(&blue);
    println!("The score for team {} is: {:?}", &blue, blue_score);
    let yellow_score = scores.get(&yellow);
    println!("The score for team {} is: {:?}", &yellow, yellow_score);

    let text = "hello world wonderful world";
    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{:?}", map);
}

fn main() {
    define_elements();
    access_elements();
    string_elements();
    hashmap_elements();
}

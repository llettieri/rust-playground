use std::fmt::Debug;
use std::fs::File;
use std::io::Read;
use std::{fs, io};

const FILE_NAME: &str = "hello.txt";

fn main() {
    let f = File::open(FILE_NAME).expect(format!("Failed to open {}", FILE_NAME).as_str());

    // let f = match f {
    //     Ok(file) => file,
    //     Err(error) => match error.kind() {
    //         ErrorKind::NotFound => match File::create(file_name) {
    //             Ok(file) => file,
    //             Err(error) => panic!("Problem creating the file: {:?}", error),
    //         },
    //         _ => {
    //             panic!("Problem opening the file: {:?}", error)
    //         }
    //     },
    // };
    //
    // let f = File::open(file_name).unwrap_or_else(|error| {
    //     if error.kind() == ErrorKind::NotFound {
    //         File::create(file_name)
    //             .unwrap_or_else(|error| panic!("Problem creating the file: {:?}", error))
    //     } else {
    //         panic!("Problem opening the file: {:?}", error)
    //     }
    // });
}

fn a() {
    b();
}

fn b() {
    c(21);
}

fn c(num: i32) {
    if num == 22 {
        panic!("Don't pass the number 22!")
    }
}

fn read_username_from_file() -> Result<String, io::Error> {
    fs::read_to_string(FILE_NAME)
}

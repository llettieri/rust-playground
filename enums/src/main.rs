use std::collections::hash_map::Keys;

enum IPAddressKind {
    V4(u8, u8, u8, u8),
    V6(String),
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn some_function() {
        println!("Some function");
    }
}

struct IPAddress {
    kind: IPAddressKind,
    address: String,
}

fn main() {
    let four = IPAddressKind::V4;
    let six = IPAddressKind::V6;

    let localhost = IPAddressKind::V4(127, 0, 0, 1);

    let num = Some(3);
}

fn route(kind: IPAddressKind) {}

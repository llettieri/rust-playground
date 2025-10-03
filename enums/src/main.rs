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
    fn _some_function() {
        println!("Some function");
    }
}

struct _IPAddress {
    kind: IPAddressKind,
    address: String,
}

fn main() {
    let _four = IPAddressKind::V4;
    let _six = IPAddressKind::V6;

    let _localhost = IPAddressKind::V4(127, 0, 0, 1);

    let _num = Some(3);
}

fn _route(_kind: IPAddressKind) {}

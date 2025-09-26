use std::fmt::{Display, Formatter};

struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

impl Rectangle {
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

fn main() {
    let mut user1 = build_user(
        String::from("llettieri@lore-le.ch"),
        String::from("llettieri"),
    );

    let name = user1.username;
    println!("The user's name is {}", name);
    user1.username = String::from("lore-le");
    println!("The user's name is {}", user1.username);

    let user3 = User {
        email: String::from("test@mail.ch"),
        username: String::from("test3"),
        ..user1
    };

    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!("{:#?}", rect1);

    println!(
        "The area of the rectangle is {} square pixels.",
        rect1.area()
    );

    let rect2 = Rectangle {
        width: 10,
        height: 5,
    };
    let rect3 = Rectangle {
        width: 100,
        height: 50,
    };

    println!("rect1 can hold rect2: {}", rect1.can_hold(&rect2));
    println!("rect1 can hold rect3: {}", rect1.can_hold(&rect3));

    let sq = Rectangle::square(3);
    println!("{:#?}", sq)
}

fn build_user(email: String, username: String) -> User {
    User {
        email,
        username,
        active: true,
        sign_in_count: 1,
    }
}

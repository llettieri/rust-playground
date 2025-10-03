fn main() {
    let numbers = vec![34, 50, 25, 100, 65];
    let largest = get_largest_value(numbers);
    println!("The largest number is {}!", largest);

    let chars = vec!['y', 'm', 'a', 'q'];
    let largest = get_largest_value(chars);
    println!("The largest number is {}!", largest);

    let p1 = Point { x: 5, y: 10 };
    let p2 = Point { x: 5.0, y: 10.0 };
    let p3 = Point { x: 5, y: 10.0 };

    println!(
        "The p1 has {:?}, the p2 has {:?} and the p3 has {:?}.",
        p1, p2, p3
    );

    let p4 = Point { x: 5, y: 10 };
    p1.x();
    let p5 = Point { x: 5, y: 1.0 };
    p5.y();

    let p6 = Point { x: 5, y: 10.4 };
    let p7 = Point { x: "hello", y: 'c' };
    let p8 = p6.mix_up(p7);

    println!("p8.x = {}, p8.y = {}", p8.x, p8.y);
}

// Important to restrict T to be a copyable and orderable type
fn get_largest_value<T: PartialOrd + Copy>(numbers: Vec<T>) -> T {
    let mut largest = numbers[0];

    for number in numbers {
        if number > largest {
            largest = number;
        }
    }

    largest
}

#[derive(Debug)]
struct Point<T, U> {
    x: T,
    y: U,
}

impl<T, U> Point<T, U> {
    fn x(&self) -> &T {
        &self.x
    }
}

impl<T> Point<T, f64> {
    fn y(&self) -> f64 {
        self.y
    }
}

impl<T, U> Point<T, U> {
    fn mix_up<V, W>(self, other: Point<V, W>) -> Point<T, W> {
        Point {
            x: self.x,
            y: other.y,
        }
    }
}

enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}

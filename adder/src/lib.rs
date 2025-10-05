mod calculations;
mod guess;
mod shapes;

#[cfg(test)]
mod tests {
    use crate::calculations::add_two;
    use crate::guess::Guess;
    use crate::shapes::Rectangle;

    fn get_larger_and_smaller_rectangle() -> (Rectangle, Rectangle) {
        let larger = Rectangle {
            width: 8,
            height: 7,
        };
        let smaller = Rectangle {
            width: 5,
            height: 1,
        };

        (larger, smaller)
    }
    #[test]
    fn larger_can_hold_smaller() {
        let (larger, smaller) = get_larger_and_smaller_rectangle();

        assert!(larger.can_hold(&smaller));
    }

    #[test]
    fn smaller_cannot_hold_larger() {
        let (larger, smaller) = get_larger_and_smaller_rectangle();

        assert!(!smaller.can_hold(&larger));
    }

    #[test]
    fn should_add_two() {
        assert_eq!(4, add_two(2));
        assert_eq!(6, add_two(4));
        assert_eq!(22, add_two(20));
    }

    #[test]
    #[should_panic(expected = "Guess value must be between 1 and 100, got")]
    fn greater_than_100() {
        Guess::new(200);
    }
}

mod back_of_house;
mod front_of_house;
pub use self::front_of_house::hosting;
use rand::Rng;

fn _serve_order() {}

pub fn eat_at_restaurant() {
    let mut meal = back_of_house::models::Breakfast::summer("Rye");
    meal.toast = String::from("Wheat");

    let _secret_number = rand::rng().random_range(1..101);

    hosting::add_to_waitlist();

    let order1 = back_of_house::enums::Appetizer::Soup;
    let order2 = back_of_house::enums::Appetizer::Salad;
    println!("{:?}", order1);
    println!("{:?}", order2);

    hosting::add_to_waitlist();
    hosting::add_to_waitlist();
    hosting::add_to_waitlist();
}

pub struct Article {
    pub author: String,
    pub headline: String,
    pub content: String,
}

pub struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

pub trait Summary {
    fn summarize_author(&self) -> String;
    fn summarize(&self) -> String {
        String::from("(Read more...)")
    }
}

impl Summary for Article {
    // fn summarize(&self) -> String {
    //     format!("{}, by {}", self.headline, self.author)
    // }

    fn summarize_author(&self) -> String {
        format!("{}", self.author)
    }
}

impl Summary for Tweet {
    fn summarize_author(&self) -> String {
        format!("@{} - {}", self.username, self.content)
    }

    fn summarize(&self) -> String {
        format!("{}" ,self.content)
    }
}

pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

fn main() {
    let tweet = Tweet {
        username: String::from("llettieri"),
        content: String::from("I'm learning Rust!"),
        reply: false,
        retweet: false,
    };

    let article = Article {
        author: String::from("Lorenzo Lettieri"),
        headline: String::from("Getting Rusty!"),
        content: String::from("I'm learning Rust! And I think it's the best thing to do!"),
    };
    notify(&tweet);

    println!("Tweet summary:\n{}", tweet.summarize_author());
    println!();
    println!("Article summary:\n{}", article.summarize());
}

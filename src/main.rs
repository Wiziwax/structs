struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

fn main() {
    println!("Welcome to Structs");

    let mut user1 = User {
        email: String::from("bogdan@gmail.com"),
        username: String::from("bogdan123"),
        active: true,
        sign_in_count: 1,
    };

    let name = user1.username;
    user1.username = String::from("wallace123");

    let user2 = build_user(String::from("kyle@gmail.com"), String::from("Kyle123"));

    let user3 = User{
        email: String::from("james@gmail.com"),
        username: String::from("james123"),
        ..user2
    };





    struct Color(i32, i32, i32);
    struct Point(i32, i32, i32);
}

fn build_user(email: String, username: String) -> User {
    User {
        email,
        username,
        active: true,
        sign_in_count: 1,
    }
}

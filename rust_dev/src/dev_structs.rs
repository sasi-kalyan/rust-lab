
struct User {
    name: String,
    age: u8,
    email: String,
}

pub fn usage_structs(){

  let user_1 = User {
        name: String::from("isagi yoichi"),
        age: 17,
        email: String::from("isagi11@bluelock.com"),
      };

  let user_2 = User {
        name: String::from("nagi sheisiro"),
        email: String::from("nagi@bluelock.com"),
        ..user_1
      };


  // print two users

  println!("user_1 data: {} -> {} -> {}", user_1.name, user_1.age, user_1.email);
  println!("user_1 data: {} -> {} -> {}", user_2.name, user_2.age, user_2.email);
}
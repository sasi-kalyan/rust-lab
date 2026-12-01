
impl User {
    fn display(&self){
        println!("name is -> {} ", self.name);
    }
}

struct User {
    name: String,
    age: u8,
    email: String,
}

pub fn usage_impl(){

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

  user_1.display();
  user_2.display();
}
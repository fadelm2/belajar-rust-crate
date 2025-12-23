use fadelave_say_hello::{say_goodbye, say_hello};
fn main() {
    let response = say_hello("Fadel");
    println!("{:?}", response);
    
    let response = say_goodbye("Fadel");
    println!("{:?}", response);
}

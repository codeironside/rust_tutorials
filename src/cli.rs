use std::env;

pub fn run() {
    let args: Vec<String> = env::args().collect();
    let command = args[1].clone();
    // println!("command: {:?}", command)
    let name = "tobi";
    let status = "100%";
    if command == "hello" {
        println!(" hi {}, how are you?", name)
    } else if command == "status" {
        println!(" status is {}", status)
    } else {
        println!(" that is now a valid command")
    }
}

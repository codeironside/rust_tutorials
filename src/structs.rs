// traditional sruct

// struct Colour {
//     red: u8,
//     green: u8,
//     blue: u8,
// }

//tuple struct
// struct Color(u8, u8, u8);
struct Person {
    first_name: String,
    last_name: String,
}
impl Person {
    fn new(first: &str, last: &str) -> Person {
        Person {
            first_name: first.to_string(),
            last_name: last.to_string(),
        }
    }
    fn full_name(&self)->String{
        format!("{} {}", self.first_name, self.last_name)
    }
    //Set last name 
    fn set_last_name(&mut self, last:&str){
        self.last_name= last.to_string();
    }
    //Namr to tuple

    fn to_tuple(self)-> (String, String){
        (self.first_name, self.last_name)
    }
}
pub fn run() {
    // let mut c: Colour = Colour {
    //     red: 255,
    //     green: 0,
    //     blue: 0,
    // };
    // c.red = 200;
    // println!("Colour: {} {} {}", c.red, c.green, c.blue)'
    // let mut c = Color(255, 0, 0);
    // c.2 = 123;
    // println!("Color: {} {} {}", c.0, c.1, c.2)

    let mut p = Person::new("Mary", "Doe");
    println!("Person : {}", p.full_name());
    p.set_last_name("williams");
    println!("Person : {}", p.full_name());
    println!("Person Tuple : {:?}", p.to_tuple());
}

pub fn run() {
    let name: &str = "brad";
    let mut age: i8 = 37;
    println!("My nma e is {} i am {}", name, age); 
    age = 38;
    println!("My nma e is {} i am {}", name, age);

    //define constants
    const ID: i8=001;
    println!("ID; {}", ID);

    // asign variables 
    let (my_name,my_age)=("brad", 37);
    println!(" My nma e is {} i am {}", my_name, my_age)
}

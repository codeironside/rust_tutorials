pub fn run(){
    //print to console
    println!("hello from the print rs file");

        //basic formatiing
    println!("{} is from {}","brad", "mars");

    //positional arguemt
    println!("{0} is from {1} and {0} likes to {2}", "brad", "mars","code");

    //Named arguement
     println!("{name} likes to play {activity}", name ="john", activity = "baseball");

     //Placeholholder traits
     println!("Binart: {:b} hex {:x}, Octal {:o}", 10,10,10);

    //  place{holder for debug traits
    println!("{:?}", ( 12, true, "hello"));

    //basic maths 
    println!("10 + 10={}", 10 +10);
}
pub fn run(){
 let mut hello = String::from("Hello");

 //get length
 println!("Length: {}", hello.len());
 hello.push('W');
hello.push_str( "orld!"); 
}
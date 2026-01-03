pub fn run(){
    //Primitive array
    let arr1= [1,2,4];
    let arr2 = arr1;

    println!("values: {:?}",(arr1, arr2));

    //using vectors
      let vec1= vec![1,2,4];
    let vec2 = &vec1;

      println!("values: {:?}",(&vec1, vec2))
    

}
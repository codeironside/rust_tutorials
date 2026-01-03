enum Movement {
    //varianrs
    Up,
    Down,
    Left,
    Right,
}

fn move_avatar(m: Movement) {
    match m {
        Movement::Up => println!("Avatar moving UP"),
        Movement::Down => println!("Avatar moving down"),
        Movement::Left => println!("Avatar moving Left"),
        Movement::Right => println!("Avatar moving Right"),
    }
}
pub fn run() {
    let avata1 = Movement::Left;
    let avata2 = Movement::Up;
    let avata3 = Movement::Right;
    let avata4 = Movement::Down;

    move_avatar(avata1);
    move_avatar(avata2);
    move_avatar(avata3);
    move_avatar(avata4);
}

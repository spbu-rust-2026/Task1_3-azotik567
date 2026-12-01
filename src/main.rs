use std::{fs, io};

fn main() {
    let mut theway: String = String::new();
    if io::stdin().read_line(&mut theway).is_err() {
        println!("failure");
        return;
    }
    let path = theway.trim();

    match fs::read(path) {
        Ok(_) => println!("success"),
        Err(_) => println!("failure"),
    }
}

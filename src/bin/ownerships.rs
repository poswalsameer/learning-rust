// cargo build --bin ownerships
// cargo run --bin ownerships
fn main() {
    let first_number: u8 = 5;
    let second_number: u8 = first_number;

    println!("First number: {}", first_number);
    println!("Second number: {}", second_number);
}

/**
 * The below function does not work because of how ownership works.
 * String is heap-allocated and because of this a copy is not created
 * instead its just a pointer pointing to the same memory (first_string)
 * Acc to the concept of ownership, only one owner of one memory
 * right now, both variables point at that memory
 */

// fn ownership_string() {
//     let first_string = String::from("test string");
//     let second_string = first_string;

//     println!("First string: {}", first_string);
//     println!("Second string: {}", second_string);
// }

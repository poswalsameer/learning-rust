// The below code will give error because of ownership
// at line 10, we created the str variable
// at line 11, we called a function print_string where the str is transferred to str of that function
// so ownership changes
// line 12 will throw error
// if we comment this line, everything will be fine

fn main() {
    let str: String = String::from("sample string");
    print_string(str);
    println!("value of string: {}", str);
}

fn print_string(str: String) {
    println!("value of string in second function: {}", str);
}

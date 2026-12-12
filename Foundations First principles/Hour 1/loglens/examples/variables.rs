fn main() {
    let language = "Rust";

    let year: u32 = 2026;

    let mut error_count: u32 = 0;

    error_count += 1;
    error_count += 1;

    println!("Language: {}", language);
    println!("Year: {}", year);
    println!("Errors: {}", error_count);
}

// Why are varables immutable by default?

// fn main(){
//     let x = 10;
//     x = 20;
//     println!("{}",x);
// }
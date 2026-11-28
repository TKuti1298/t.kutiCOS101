use std::fs::File;
use std::io::{self, Read};

fn admin(){
let mut file = File::open("globacom_dbase.sql").unwrap();
let mut contents = String::new();
file.read_to_string(&mut contents).unwrap();
print!("{}", contents);
}

fn project_manager(){
let mut file = File::open("project_tb.sql").unwrap();
let mut contents = String::new();
file.read_to_string(&mut contents).unwrap();
println!("\n----PROJECT TABLE (PROJECT MANAGER)---");
print!("{}", contents);
}

fn employee(){
let mut file = File::open("staff_tb.sql").unwrap();
let mut contents = String::new();
file.read_to_string(&mut contents).unwrap();
println!("\n----STAFF TABLE (EMPLOYEE)---");
print!("{}", contents);
}

fn customer(){
let mut file = File::open("customer_tb.sql").unwrap();
let mut contents = String::new();
file.read_to_string(&mut contents).unwrap();
println!("\n----CUSTOMER TABLE (CUSTOMER)---");
print!("{}", contents);
}

fn vendor(){
let mut file = File::open("dataplan_tb.sql").unwrap();
let mut contents = String::new();
file.read_to_string(&mut contents).unwrap();
println!("\n----DATAPLAN TABLE (VENDOR)---");
print!("{}", contents);
}

fn main() {
    println!("== [GLOBACOM MANAGEMENT DATABASE SYSTEM] ==");
    println!("Please Authorization Level:");
    println!("1. Administrator");
    println!("2. PROJECT MANAGER");
    println!("3. EMPLOYEE");
    println!("4. CUSTOMER");
    println!("5. VENDOR");
    println!("Enter choice (1-5): ");
   
   let mut input = String::new();
   io::stdin().read_line(&mut input).expect("Failed To Read User Authorization level");

   let choice: i32 = match input.trim().parse() {
       Ok(num) => num,
       Err(_) => {
           println!("Invalid input. Please enter a number between 1 and 5.");
           return;
       }

   };

match choice {

    1 => admin(),
    2 => project_manager(),
    3 => employee(),
    4 => customer(),
    5 => vendor(),
    _ => println!("Invalid choice. Please enter a number between 1 and 5."),
}
}
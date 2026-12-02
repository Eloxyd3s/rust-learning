n main(){
    //This code is designed to help me learn and understand Rust
    let name = "Eloise";
    let age 20;
    println!("Hello world!\nMy name is {}", name);
    println!("I am {}", age); 


    print!("{} is {} years old", age, name); //This will display "20 is Eloise years old" order of variable declaration is important

    let mut x = 5; //mut allows me to later on change the variable
    println!("Before {}", x);
    x = 10;                     // changes the value of x that was once 5 but now is equal to 10
    println!("After: {}", x);
    /* The result of those print will be:
        Before:5 
        After:10*/
    let my_num = 5;  //integer
    let my_double = 5.99;  //float
    let my_letter = 'D';  //character
    let my_bool = true;    //boolean
    let my_text = "hello";    //string

    /*The way a variable's result is written makes the type of it so for example, a leter is in between '' a chain of character is in between ""  */

    
    //tho we also can tell explicitlly what type a value should be
    let my_num: i32 = 5;   //integer
    let my_double: f64 = 5.99;  //float
    let my_letter: char = 'D';     //character
    let my_bool: bool = true;      //boolean
    let my_text: &str = "Hello";     //string

    //i32 is for integer and f64 is for float number  and  char is for a character bool for a boolean &str for chain of characters
    //u32 can also be used for numbers

    //i32 is for whole positive and negative numbers

    //u32 is for whole numbers positive or 0


    let temperature: i32 = -5;
    let age: u32 = 25;

    println!("Temperature {}", temperature);
    println!("Age {}", age);


    //f64 is for number containe one or more decimals

    let price: f64 = 19.99;
    println!("Price is {}€", price);


    let myGrade: char = 'B';
    printlm!("Hello, {}!", name);


    let is_logged_in: bool = true;
    println!("User logged in? {}", is_logged_in);


    let name = "John";
    let age = 28;
    let is_admin: = false;
    println!("Name: {}", name);
    println!("Age: {}", age);
    println!("Admin: {}", is_admin);


    const BIRTHYEAR: i32 = 1980;
    const MINUTE_PER_HOUR: i32 = 60;

    //on the countrary of a variable a constant must be declared 

    const BIRTHYEAR: i32 = 1980; //ok
    const BIRTHYEAR = 1980;  //Error: is missing type


    //When creating a constants it is good to writte it fully in uppercase it is not obligatory but good practice

 /* Arithmetic Operators:
    + Addition
    - Subtraction
    * Multiplication
    / Division
    % Modulus (remainder)
    */

    //Example:

fn main(){
    let add = 5 + 3; //Addition
    let sub = 10 - 4; //Subtraction
    let mul = 6 * 2; //Multiplication
    let div = 12 / 3; //Division
    let rem = 10 % 3; //Modulus

    println!("Addition: {}", add);
    println!("Subtraction: {}", sub);
    println!("Multiplication: {}", mul);
    println!("Division: {}", div);
    println!("Modulus: {}", rem);
    }



    /* operators:
    = Assignment
   += Addition Assignment
   -= Subtraction Assignment
   *= Multiplication Assignment
   /= Division Assignment
   %= Modulus Assignment
    
    EXAMPLES:

    X = 5; //Assignment
    X += 3; //Addition Assignment (X = X + 3)
    X -= 2; //Subtraction Assignment (X = X - 2)
    X *= 4; //Multiplication Assignment (X = X * 4)
    X /= 2; //Division Assignment (X = X / 2)
    X %= 3; //Modulus Assignment (X = X % 3)
    */

    fn main() {
        let mut x = 10; //Assignment
        println!("Initial value of x: {}", x);

        x += 3; //Addition Assignment
        println!("After addition assignment (x += 3): {}", x);

        x -= 2; //Subtraction Assignment
        println!("After subtraction assignment (x -= 2): {}", x);

        x *= 4; //Multiplication Assignment
        println!("After multiplication assignment (x *= 4): {}", x);

        x /= 2; //Division Assignment
        println!("After division assignment (x /= 2): {}", x);

        x %= 3; //Modulus Assignment
        println!("After modulus assignment (x %= 3): {}", x);
    }

}

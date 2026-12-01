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
}

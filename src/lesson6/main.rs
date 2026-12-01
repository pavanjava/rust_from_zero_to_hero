// ownership: this feature makes the language safe without making the language needing garbage collector
fn main() {
    let s1 = String::from("hello"); // allocates the space in heap
    let s2 = s1;
    println!("{}, world!", s2);
    // print s1
    // println!("{}, world!", s1); // to fix the issue use = s1.copy() in line 4

    { // s is not valid here, it's not yet declared
        let s = "hello"; // s is valid from this point forward
        // do stuff with s
    } // this scope is now over, and s is no longer valid

    let x : i32 =  5;
    let y: i32 =  x; // Copy of the values from x to y
    println!("{}", x);
    println!("{}", y); // works because the integers are on stack and stack values are easily copied.


}

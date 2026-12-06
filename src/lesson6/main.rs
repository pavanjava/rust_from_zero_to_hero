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

    // function calling logic
    let s: String = String::from("hello");
    let y = append(s);
    // println!("{}, world!", s); // error: s is moved to y (function calling by passing params also treated as moving)
    println!("{}", y);

    // function calling logic corrected
    let mut s1: String = String::from("hello");
    println!("{}", s1);
    append_corrected(&mut s1);
    println!("{}", s1);

    let r1 = &mut s1;
    // let r2 = &mut s1; // error: can not have 2 mutable refs in the same scope.
    // println!("{}, {}", r1, r2);
}

fn append(x: String) -> String {
    x + ", Some Data"
}

fn append_corrected(x: &mut String) {
    x.push_str(" Some Data")
}

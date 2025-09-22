fn main() {
    // A reference is guaranteed to point to a valid value
    let s1 = String::from("hello");
    let len = calculate_length(&s1);
    println!("The length of '{s1}' is {len}.");
    // A reference points to a value, but does not own it

    // Referenced values are immutable by default
    //let s = String::from("hello");
    //change(&s);

    // A mutable reference is mutable
    // The variable, reference and fn parameter must
    // all be mutable
    let mut s = String::from("hello");
    change(&mut s);
    println!("{s}");

    // A value can only have one simultaneous reference
    let mut s = String::from("hello");
    let r1 = &mut s;
    // let r2 = &mut s; This is invalid
    println!("{}", r1);

    // However, multiple references can be achieved in different scopes
    let mut s = String::from("hello");
    {
        let r1 = &mut s;
    } // r1 goes out of scope, so a new reference can be made
    let r2 = &mut s;

    // Immutable variables can borrow many immut references
    // However, there cannot be a mutable reference when
    // there is an immutable one of the same value
    let mut s = String::from("hello");
    s.push_str(", mate");
    let r1 = 1; //use &s to see the error
    let r2 = 2; //use &s to see the error
    let r3 = &mut s;
    println!("{}, {}, and {}", r1, r2, r3);

    // However, a reference's scope _ends_ the last time it is used.
    let mut s = String::from("hello");
    let r1 = &s;
    let r2 = &s;
    println!("{r1} and {r2}");

    let r3 = &mut s;
    println!("{r3}");
}

// The & denotes a String reference
// s borrows the value of s1
fn calculate_length(s: &String) -> usize {
    s.len()
    // the value of s is not dropped as
    // s does not have ownership of the data
}

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}

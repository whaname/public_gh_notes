// All function should pub, if you want it to be imported.
pub mut_shadowing(void) {
    let mutornot: &str = "immutable";
    println!("The mutornot is {mutornot}");
    let mut mutornot = "mutable";
    println!("The mutornot is {mutornot}");
    mutornot = "final";
    println!("The mutornot is {mutornot}");
}
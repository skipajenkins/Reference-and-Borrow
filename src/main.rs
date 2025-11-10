
fn main() {
    let mut s1 = String::from("hello"); //String created from a String literal
                                    //Can be made mutuable unlike String literal which aren't

    //let mut s2 = String::from("Try");

    //s2.push_str(",Again");

    //println!("{s2}");

    let len = calculate_length(&s1);

    println!("The lenght of '{s1}` is {len}");

    change(&mut s1);

    //let r1 = &mut s1;

    //r1.push_str(",world");

    //println!("{}",r1);

    //let r2 = &mut s1;

    //r2.push_str(",This is Leroy.");

    //println!("{}",r2);
}

fn calculate_length(s: &String) -> usize { // s is a reference to a String
    s.len()
} //Here , s goes out of scope. But because s does not have ownership of what
 //it refers to, the String is not droppped.

 fn change(some_string: &mut String){
    some_string.push_str(", world");
 }

 //Dangling Pointer

// fn dangle () -> &String{
    
//    let s = String::from("hello");

//  &s //we retutn a reference to the String, s
 //} //Here, s goes out of scope and is dropped , so it's memory goes away.

 fn no_dangle () -> String{

    let s = String::from("Hello");

    s
 }
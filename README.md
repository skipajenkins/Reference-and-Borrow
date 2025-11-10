
# 🦀 References and Borrowing in Rust

---

This Rust project demonstrates how **references** and **borrowing** work in Rust — two critical concepts that let you access data without taking ownership.  
It also illustrates **mutable vs immutable references**, and shows why **dangling references** are prevented by Rust’s ownership system.

---

## ⚙️ Setting Up the Environment

Before running the code, ensure that both **Rust** and **Cargo** are installed on your machine.

### 🦀 Step 1: Verify Installation

```bash
rustc --version
cargo --version
```
If you don’t have them yet, install Rust using the official installer:

```bash
curl https://sh.rustup.rs -sSf | sh
```
Then verify the installation again to make sure it’s working.

### 📁 Step 2: Create the Project Folder
Use Cargo to create a new Rust project:

```
cargo new Reference-and-Borrow
```
Navigate into the project folder:

```bash
cd Reference-and-Borrow
```
Replace the contents of src/main.rs with the following:

### 📜 Rust Code
rust
```
fn main() {
    let mut s1 = String::from("hello"); // String created from a String literal
                                        // Mutable unlike string literals

    let len = calculate_length(&s1);

    println!("The length of '{s1}' is {len}");

    change(&mut s1);
}

fn calculate_length(s: &String) -> usize { // s is an immutable reference
    s.len()
} // s goes out of scope, but does NOT drop the value since it doesn't own it

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}

// Example of a dangling pointer (invalid in Rust)
// fn dangle() -> &String {
//     let s = String::from("hello");
//     &s // Returning a reference to a dropped value — not allowed
// }

fn no_dangle() -> String {
    let s = String::from("Hello");
    s // Ownership is transferred safely
}
```

### ▶️ Step 3: Build and Run
🧱 Build
```
cargo build
```
🎬 Run
```bash
cargo run
```

---

## 🧠 Key Concepts Explained
Concept	Description
Reference (&T)	Allows you to refer to a value without taking ownership.
Borrowing	The act of passing a reference to a function instead of transferring ownership.
Immutable Reference	You can have multiple immutable references at the same time.
Mutable Reference (&mut T)	You can only have one mutable reference in a scope to prevent data races.
Dangling Reference	Rust prevents returning a reference to data that’s been dropped (ensuring memory safety).
No Garbage Collector Needed	Rust’s ownership and borrowing rules enforce memory safety at compile time.

---

## 📊 Example Output
```
The length of 'hello' is 5
```
After the call to change():

bash
```
The length of 'hello' is 5
```
And then internally, the string s1 becomes:

bash
```
"hello, world"
```

---

## 🧩 Detailed Explanation
Immutable Borrowing

rust
```
let len = calculate_length(&s1);
```
Here, &s1 passes an immutable reference of s1 to the function, meaning the function can read it but not modify it.

Mutable Borrowing

rust
```
change(&mut s1);
```
This allows the function to mutate the original data — but only if there are no other active references.

No Dangling Pointers
The commented-out dangle() function illustrates what not to do — returning a reference to data that no longer exists.
Rust prevents this at compile-time, ensuring you can’t have invalid memory references.

---

##🧾 Summary
This example demonstrates how Rust manages safe data access through:

Shared, read-only references

Exclusive, mutable references

Compiler-enforced lifetimes preventing invalid memory use

Together, these principles ensure memory safety without garbage collection.

---

## 🚀 Future Enhancements
Add examples demonstrating multiple immutable references.

Include lifetime annotations ('a) for advanced borrowing rules.

Visualize stack and heap ownership transitions.

---

## 🦀 Built With
Rust

Cargo

---

## 📄 License
This project is open-source and available under the MIT License.

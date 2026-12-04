fn main() {
    // COM exports are found by GetProcAddress; LNK4104 only asks for PRIVATE in import libraries.
    println!("cargo:rustc-cdylib-link-arg=/IGNORE:4104");
}

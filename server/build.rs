fn main() {
    // Recompile when a migration is added.
    println!("cargo:rerun-if-changed=migrations");
}

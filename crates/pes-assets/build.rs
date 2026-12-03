fn main() {
    for dir in ["standards", "profiles", "plugins", "skills", "instructions", "evals"] {
        println!("cargo:rerun-if-changed=../../{dir}");
    }
}

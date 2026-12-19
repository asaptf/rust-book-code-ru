fn main() {
    println!("cargo:rerun-if-changed=csrc/seatbits.c");
    println!("cargo:rerun-if-changed=csrc/seatbits.h");
    cc::Build::new().file("csrc/seatbits.c").warnings(true).compile("seatbits");
}

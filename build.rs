fn main() {
    println!("cargo:rustc-link-lib=dylib=MoltenVK");
    println!("cargo:rustc-link-lib=dylib=vulkan");
}

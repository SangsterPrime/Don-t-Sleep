fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=assets/beca.ico");
    println!("cargo:rerun-if-changed=Cargo.toml");
    winresource::WindowsResource::new()
        .set_icon("assets/beca.ico")
        .set("ProductName", "Don’t Sleep")
        .set("FileDescription", "Beca · Don’t Sleep")
        .set("OriginalFilename", "beca.exe")
        .compile()
}

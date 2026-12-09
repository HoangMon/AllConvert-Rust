fn main() {
    println!("cargo:rerun-if-changed=assets/AppIcon.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/AppIcon.ico");
        res.set("ProductName", "AllConvert Rust");
        res.set("FileDescription", "AllConvert Rust — Native File Converter");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Failed to embed Windows icon resource: {e}");
        }
    }
}

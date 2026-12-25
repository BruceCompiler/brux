fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/icons/brux.ico");

        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icons/brux.ico");
        res.compile().expect("Failed to compile Windows resources");
    }
}

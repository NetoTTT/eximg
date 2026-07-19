fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("FileDescription", "ExImg - Reference image viewer for artists");
        res.set("ProductName", "ExImg");
        res.set("FileVersion", "0.2.0.0");
        res.set("ProductVersion", "0.2.0.0");
        res.set("LegalCopyright", "");
        if let Err(e) = res.compile() {
            eprintln!("warning: failed to embed Windows resources: {e}");
        }
    }
}

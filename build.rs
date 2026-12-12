fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/eximg.exe.manifest");
    #[cfg(windows)]
    {
        // Full VERSIONINFO + an explicit asInvoker manifest: unsigned,
        // unmanifested executables with empty metadata are a common
        // antivirus heuristic trigger. See docs/FALSE_POSITIVES.md.
        let pkg = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".into());
        let mut parts: Vec<u64> = pkg
            .split(['.', '-', '+'])
            .take(3)
            .map(|p| p.parse().unwrap_or(0))
            .collect();
        parts.resize(3, 0);
        let win_version = format!("{}.{}.{}.0", parts[0], parts[1], parts[2]);
        let packed = (parts[0] << 48) | (parts[1] << 32) | (parts[2] << 16);

        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set_manifest_file("assets/eximg.exe.manifest");
        res.set_version_info(winres::VersionInfo::FILEVERSION, packed);
        res.set_version_info(winres::VersionInfo::PRODUCTVERSION, packed);
        res.set("CompanyName", "NetoTTT");
        res.set("ProductName", "ExImg");
        res.set("FileDescription", "ExImg - Reference image viewer for artists");
        res.set("InternalName", "eximg");
        res.set("OriginalFilename", "eximg.exe");
        res.set("FileVersion", &win_version);
        res.set("ProductVersion", &win_version);
        res.set(
            "LegalCopyright",
            "Copyright (C) 2025-2026 NetoTTT. Licensed under GPL-3.0-or-later.",
        );
        res.set("Comments", "Open source: https://github.com/NetoTTT/eximg");
        if let Err(e) = res.compile() {
            eprintln!("warning: failed to embed Windows resources: {e}");
        }
    }
}

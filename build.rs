fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=app.manifest");
        println!("cargo:rerun-if-changed=easy-installation.ico");

        let mut res = winres::WindowsResource::new();
        res.set_icon("easy-installation.ico");
        res.set_manifest_file("app.manifest");
        if let Err(err) = res.compile() {
            println!("cargo:warning=winres failed: {err}");
        }
    }
}

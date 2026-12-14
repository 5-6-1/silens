//! Windows executable resources: the application icon and its file properties.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("assets/icon.ico");
    resource.set("FileDescription", "Silens");
    resource.set("ProductName", "Silens");
    resource.set("OriginalFilename", "silens.exe");
    resource.compile().expect("Windows resource compilation failed");
}

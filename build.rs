fn main() {
    println!("cargo:rerun-if-changed=assets/redpulse.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut resources = winresource::WindowsResource::new();
    resources.set_icon("assets/redpulse.ico");
    resources.set(
        "FileDescription",
        "RedPulse HTTP Performance and Resilience Workbench",
    );
    resources.set("ProductName", "RedPulse");
    resources.set("OriginalFilename", "RedPulse.exe");
    resources
        .compile()
        .expect("failed to embed the RedPulse Windows application icon");
}

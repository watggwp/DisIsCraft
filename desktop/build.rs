fn main() {
    println!("cargo:rerun-if-changed=../src-tauri/icons/icon.ico");
    #[cfg(windows)]
    tauri_winres::WindowsResource::new()
        .set_icon("../src-tauri/icons/icon.ico")
        .compile()
        .expect("Failed to embed DisIsCraft icon");
}

fn main() {
    println!("cargo:rerun-if-changed=../src-tauri/icons/icon.ico");
    println!("cargo:rerun-if-changed=build_font.ps1");
    println!("cargo:rerun-if-env-changed=DISISCRAFT_THAI_FONT");
    if let Ok(path) = std::env::var("DISISCRAFT_THAI_FONT") {
        println!("cargo:rerun-if-changed={path}");
    }
    let system = std::env::var_os("SystemRoot").expect("Windows SystemRoot");
    let status = std::process::Command::new(
        std::path::PathBuf::from(system).join("System32/WindowsPowerShell/v1.0/powershell.exe"),
    )
    .args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
        "build_font.ps1",
    ])
    .status()
    .expect("prepare Noto Sans Thai");
    assert!(
        status.success(),
        "Use DISISCRAFT_THAI_FONT for a verified offline font"
    );
    #[cfg(windows)]
    tauri_winres::WindowsResource::new()
        .set_icon("../src-tauri/icons/icon.ico")
        .compile()
        .expect("Failed to embed DisIsCraft icon");
}

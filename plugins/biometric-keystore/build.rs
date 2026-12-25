fn main() {
    #[cfg(target_os = "macos")]
    {
        println!("cargo:rerun-if-changed=macos/touchid.m");
        cc::Build::new()
            .file("macos/touchid.m")
            .flag("-fobjc-arc")
            .compile("macos_touchid");
        println!("cargo:rustc-link-lib=framework=LocalAuthentication");
        println!("cargo:rustc-link-lib=framework=Foundation");
    }

    tauri_plugin::Builder::new(&["biometric_status", "biometric_store", "biometric_get"])
        .android_path("android")
        .ios_path("ios")
        .build();
}

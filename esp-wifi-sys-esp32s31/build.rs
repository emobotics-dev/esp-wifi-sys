use std::{env, path::PathBuf};

fn main() {
    // Put the linker script somewhere the linker can find it
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());

    // Espressif ships only 7 archives for the ESP32-S31 where the older chips
    // get 14. `printf`, `regulatory` and `wpa_supplicant` are built from
    // ESP-IDF v6.1 for this target instead - see this crate's README for how.
    // `coexist` and `btdm_app` are still absent, so Wi-Fi STA is the supported
    // configuration and Bluetooth/coexistence are out of scope.
    let libs = [
        "btbb",
        "core",
        "printf",
        "regulatory",
        "wpa_supplicant",
        "espnow",
        "mesh",
        "net80211",
        "phy",
        "pp",
        "smartconfig",
        "wapi",
    ];

    for lib in libs {
        std::fs::copy(
            format!("libs/lib{}.a", lib),
            out.join(format!("lib{}.a", lib)),
        )
        .unwrap_or_else(|e| panic!("Failed to copy the {lib} library: {e}"));
        println!("cargo:rustc-link-lib={lib}");
    }

    println!("cargo:rustc-link-search={}", out.display());
}

use std::{env, path::PathBuf};

fn main() {
    // Put the linker script somewhere the linker can find it
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());

    // The ESP32-S31 blob set is smaller than the older chips'. Espressif ships
    // `esp32-wifi-lib/esp32s31` (Wi-Fi) and `esp-phy-lib/esp32s31` (PHY/BT-BB)
    // only; there is as yet no `coexist`, `regulatory`, `printf` or
    // `btdm_app` for this chip, and `wpa_supplicant` is built from ESP-IDF
    // source rather than shipped as a blob. Wi-Fi STA is the supported
    // configuration here - see this crate's README.
    let libs = [
        "btbb",
        "core",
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

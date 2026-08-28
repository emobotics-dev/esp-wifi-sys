use std::{
    fs::File,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{anyhow, Result};
use bindgen::{
    callbacks::{DeriveInfo, ParseCallbacks},
    Builder,
};
use directories::UserDirs;
use log::LevelFilter;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Arch {
    RiscV,
    Xtensa,
}

fn main() -> Result<()> {
    env_logger::Builder::new()
        .filter_module("xtask", LevelFilter::Info)
        .init();

    // The directory containing the cargo manifest for the 'xtask' package is a
    // subdirectory within the cargo workspace:
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace = workspace.parent().unwrap().canonicalize()?;

    // Determine the $HOME directory, and subsequently the Espressif tools
    // directory:
    let home = UserDirs::new().unwrap().home_dir().to_path_buf();
    let mut tools = home.join(".espressif").join("tools");

    if !tools.join("xtensa-esp-elf").exists() {
        println!("Tools not found in home - using ESP_TOOLS_DIR env variable");
        tools = PathBuf::from(std::env::var("ESP_TOOLS_DIR")?);
    }

    // `headers`: the header root this chip's blobs were built against, relative
    // to `c/`. The ESP32-S31 is only supported from ESP-IDF v6.1 on, and v6.1
    // changed the Wi-Fi type surface (`wifi_osi_funcs_t` went v8 -> v9, and
    // `esp_wifi_types_generic.h` / `esp_private/wifi.h` changed substantially).
    // Giving it its own root keeps every v5.x chip byte-identical instead of
    // migrating all of them at once - which is what upstream is still deciding
    // (esp-rs/esp-hal#5961).
    let chips = [
        ("esp32", "xtensa-esp-elf", Arch::Xtensa, "."),
        ("esp32s2", "xtensa-esp-elf", Arch::Xtensa, "."),
        ("esp32s3", "xtensa-esp-elf", Arch::Xtensa, "."),
        ("esp32c2", "riscv32-esp-elf", Arch::RiscV, "."),
        ("esp32c3", "riscv32-esp-elf", Arch::RiscV, "."),
        ("esp32h2", "riscv32-esp-elf", Arch::RiscV, "."),
        ("esp32c6", "riscv32-esp-elf", Arch::RiscV, "."),
        ("esp32c5", "riscv32-esp-elf", Arch::RiscV, "."),
        ("esp32c61", "riscv32-esp-elf", Arch::RiscV, "."),
        ("esp32s31", "riscv32-esp-elf", Arch::RiscV, "v6.1"),
    ];

    // Regenerate only the chips named on the command line, all of them when
    // none are. Bindings pick up the sysroot's libc headers, so regenerating a
    // chip against a different GCC release rewrites hundreds of incidental
    // newlib lines in its `include.rs`. Touching one chip must not churn the
    // other nine.
    let only = std::env::args().skip(1).collect::<Vec<_>>();
    let selected = chips
        .iter()
        .filter(|(chip, ..)| only.is_empty() || only.iter().any(|c| c == chip))
        .collect::<Vec<_>>();
    if selected.is_empty() {
        return Err(anyhow!("no chip matched {only:?}"));
    }
    for (chip, tool, arch, headers) in selected {
        generate_bindings_for_chip(chip, *arch, &workspace, &tools, tool, headers)?;
    }

    Ok(())
}

/// The installed GCC release under `~/.espressif/tools/<tool>/`. This used to
/// be pinned to `esp-13.2.0_20230928`, which no longer matches what `espup`
/// installs; the bindings only need the sysroot's C headers, so any release
/// serves.
fn toolchain_version(tool_dir: &Path) -> Result<String> {
    let mut versions = std::fs::read_dir(tool_dir)
        .map_err(|e| anyhow!("cannot read {}: {e}", tool_dir.display()))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    versions.sort();
    versions
        .pop()
        .ok_or_else(|| anyhow!("no toolchain release found in {}", tool_dir.display()))
}

fn generate_bindings_for_chip(
    chip: &str,
    arch: Arch,
    workspace: &Path,
    tools: &Path,
    tool: &str,
    headers: &str,
) -> Result<()> {
    let sysroot_path = tools.join(tool).join(toolchain_version(&tools.join(tool))?).join(tool);
    let include_path = sysroot_path.join(format!("{tool}/include"));
    let c_path = workspace.join("c").join(headers);
    let crate_path = workspace.join(format!("esp-wifi-sys-{chip}"));

    println!(
        "{}",
        c_path
            .join("include")
            .join(chip)
            .join("soc")
            .display()
            .to_string()
            .replace("/", "\\")
    );

    // Generate the bindings using `bindgen`:
    log::info!("Generating bindings for: {chip}");
    let bindings = Builder::default()
        .clang_args([
            &format!("-DCONFIG_IDF_TARGET_{}", chip.to_uppercase()),
            &format!(
                "-I{}",
                c_path
                    .join("headers")
                    .display()
                    .to_string()
                    .replace("\\", "/")
                    .replace("//?/C:", "")
            ),
            &format!(
                "-I{}",
                c_path
                    .join("headers")
                    .join(chip)
                    .display()
                    .to_string()
                    .replace("\\", "/")
                    .replace("//?/C:", "")
            ),
            &format!(
                "-I{}",
                c_path
                    .join("headers")
                    .join("local")
                    .display()
                    .to_string()
                    .replace("\\", "/")
                    .replace("//?/C:", "")
            ),
            &format!(
                "-I{}",
                c_path
                    .join("include")
                    .display()
                    .to_string()
                    .replace("\\", "/")
                    .replace("//?/C:", "")
            ),
            &format!(
                "-I{}",
                include_path
                    .display()
                    .to_string()
                    .replace("\\", "/")
                    .replace("//?/C:", "")
            ),
            &format!(
                "-I{}",
                c_path
                    .join("include")
                    .join(chip)
                    .display()
                    .to_string()
                    .replace("\\", "/")
                    .replace("//?/C:", "")
            ),
            &format!(
                "--sysroot={}",
                sysroot_path
                    .display()
                    .to_string()
                    .replace("\\", "/")
                    .replace("//?/C:", "")
            ),
            &format!(
                "--target={}",
                if arch == Arch::Xtensa {
                    "xtensa"
                } else {
                    "riscv32"
                }
            ),
        ])
        .ctypes_prefix("crate::c_types")
        .derive_debug(false)
        .parse_callbacks(Box::new(AddPartialEq))
        .header(c_path.join("include/include.h").to_string_lossy())
        .layout_tests(false)
        .raw_line("#![allow(non_camel_case_types,non_snake_case,non_upper_case_globals,dead_code,improper_ctypes)]")
        .use_core()
        .generate()
        .map_err(|_| anyhow!("Failed to generate bindings"))?;

    // Write out the bindings to the appropriate path:
    let path = crate_path.join("src").join("include.rs");
    log::info!("Writing out bindings to: {}", path.display());
    bindings.write_to_file(&path)?;

    // We additionally need to implement a `Send` for a couple types:
    let mut file = File::options().append(true).open(&path)?;
    writeln!(
        file,
        "\n{}\n{}",
        "unsafe impl Sync for wifi_init_config_t {}", "unsafe impl Sync for wifi_osi_funcs_t {}"
    )?;

    // Format the bindings:
    Command::new("rustfmt")
        .arg(path.to_string_lossy().to_string())
        .output()?;

    Ok(())
}

// Types for which we want derive PartialEq added
const PARTIALEQ_TYPES: &[&str] = &[
    "wifi_ap_config_t",
    "wifi_sta_config_t",
    "wifi_scan_threshold_t",
    "wifi_pmf_config_t",
    "wifi_bss_max_idle_config_t",
];

#[derive(Debug)]
struct AddPartialEq;

impl ParseCallbacks for AddPartialEq {
    fn add_derives(&self, info: &DeriveInfo<'_>) -> Vec<String> {
        if PARTIALEQ_TYPES.contains(&info.name) {
            vec!["PartialEq".to_string()]
        } else {
            vec![]
        }
    }
}

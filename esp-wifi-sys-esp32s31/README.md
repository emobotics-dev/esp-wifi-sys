# esp-wifi-sys-esp32s31

Bindings to Espressif's Wi-Fi low-level driver blobs for the **ESP32-S31**.

## Why this crate is built differently

The ESP32-S31 is supported from **ESP-IDF v6.1** on; v6.0 does not know the
chip at all. v6.1 also changed the Wi-Fi type surface that these bindings
describe — `wifi_osi_funcs_t` went from ABI version `0x8` to `0x9`, and
`esp_wifi_types_generic.h` and `esp_private/wifi.h` changed substantially.

Rather than migrate every chip's bindings to v6.1 in one step, this crate gets
its own header root at `c/v6.1/`, selected per-chip in `xtask`. Every v5.x chip
keeps generating from `c/` byte-for-byte as before. Upstream is still deciding
whether to move the other chips (esp-rs/esp-hal#5961); this arrangement does not
depend on that decision.

## `wifi_osi_funcs_t`, v8 -> v9

Relative to the v5.x chips, the ESP32-S31 table:

- renames `_wifi_apb80m_request` / `_wifi_apb80m_release` to
  `_wifi_pm_sleep_lock_acquire` / `_wifi_pm_sleep_lock_release`;
- joins the existing `C6 || C5 || C61` gate on
  `_regdma_link_set_write_wait_content` and `_sleep_retention_find_link_by_id`;
- adds `_coex_configure_preemption_end_cb` (ESP32-S31 only);
- adds `_wifi_disable_ac_ax`, because the S31 sets `SOC_WIFI_HE_SUPPORT`
  (Wi-Fi 6);
- adds `_wifi_bb_sleep_retention_attach` / `_detach` and
  `_wifi_mac_sleep_retention_attach` / `_detach`.

## Blob provenance

| library | source |
|---|---|
| `libcore.a`, `libespnow.a`, `libmesh.a`, `libnet80211.a`, `libpp.a`, `libsmartconfig.a`, `libwapi.a` | `espressif/esp32-wifi-lib`, `master`, `esp32s31/` |
| `libphy.a`, `libbtbb.a` | `espressif/esp-phy-lib`, `master`, `esp32s31/` |

`master` rather than a release branch: `release/v6.0` has no `esp32s31`
directory. The blobs are `ELF 32-bit LSB relocatable, UCB RISC-V, RVC,
single-float ABI`, matching `riscv32imafc-unknown-none-elf`.

## Known gaps

The S31 blob set is smaller than the older chips'. Espressif does not (yet)
ship `libcoexist.a`, `libregulatory.a`, `libprintf.a` or `libbtdm_app.a` for
this chip, and `libwpa_supplicant.a` is built from ESP-IDF source rather than
shipped as a blob.

**Wi-Fi STA is the supported configuration.** Bluetooth and Wi-Fi/BT
coexistence are out of scope until the corresponding blobs exist. WPA2 needs
`wpa_supplicant`, which has to be compiled from ESP-IDF v6.1 sources for
`riscv32imafc`; that is not part of this crate yet.

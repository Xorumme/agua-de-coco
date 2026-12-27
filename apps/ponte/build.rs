//! `COCO_TOOLS`: the folder of the converter (scarlett-gut, larp-convert, the HAL and their manifests).
//! `COCO_ENGINE`: the engine to carry (larp_runtime.dll). `COCO_SETTINGS`: the settings of a first start.
const TOOLS: [&str; 10] = [
    "larp-convert.exe", "scarlett-gut.exe", "larp_hal.dll", "cut10_runtime_entry_detours.json", "cut10c_calls.json",
    "cut10c_fixed.json", "m6_1_ring_rmw_detours.json", "m6_1b_escaped_rmw_detours.json", "m6_2_readbacks_detours.json",
    "sga_157_detours.json",
];

fn main() {
    for (var, name) in [("COCO_ENGINE", "engine"), ("COCO_SETTINGS", "settings")] {
        println!("cargo:rerun-if-env-changed={var}");
        let from = std::env::var(var).unwrap_or_else(|_| panic!("set {var}"));
        println!("cargo:rerun-if-changed={from}");
        let to = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join(name);
        std::fs::copy(&from, to).unwrap_or_else(|e| panic!("{from}: {e}"));
    }
    println!("cargo:rerun-if-env-changed=COCO_TOOLS");
    let tools = std::path::PathBuf::from(std::env::var("COCO_TOOLS").expect("set COCO_TOOLS"));
    let mut list = String::from("static TOOLS: &[(&str, &[u8])] = &[\n");
    for name in TOOLS {
        let from = tools.join(name);
        assert!(from.is_file(), "{} is not there", from.display());
        println!("cargo:rerun-if-changed={}", from.display());
        list += &format!("    ({name:?}, include_bytes!({:?})),\n", from.to_str().unwrap());
    }
    list += "];\n";
    std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("tools.rs"), list).unwrap();
    println!("cargo:rerun-if-env-changed=VODKA_BUILD_ID");
    println!("cargo:rustc-env=VODKA_BUILD_ID={}", std::env::var("VODKA_BUILD_ID").unwrap_or_else(|_| "dev".into()));
}

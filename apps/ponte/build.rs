//! `COCO_ENGINE`: the engine to carry (larp_runtime.dll). `COCO_SETTINGS`: the settings of a first start.
fn main() {
    for (var, name) in [("COCO_ENGINE", "engine"), ("COCO_SETTINGS", "settings")] {
        println!("cargo:rerun-if-env-changed={var}");
        let from = std::env::var(var).unwrap_or_else(|_| panic!("set {var}"));
        println!("cargo:rerun-if-changed={from}");
        let to = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join(name);
        std::fs::copy(&from, to).unwrap_or_else(|e| panic!("{from}: {e}"));
    }
    println!("cargo:rerun-if-env-changed=VODKA_BUILD_ID");
    println!("cargo:rustc-env=VODKA_BUILD_ID={}", std::env::var("VODKA_BUILD_ID").unwrap_or_else(|_| "dev".into()));
}

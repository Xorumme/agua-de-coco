//! `COCO_TOOLS`: the folder of the converter (scarlett-gut, larp-convert, the HAL and their manifests).
//! `COCO_ENGINE`: the engine to carry (larp_runtime.dll). `COCO_SETTINGS`: the settings of a first start.
//! `COCO_BAKER`: what makes the texture packs (larp-baker.exe, from `tools/larp-baker`).
//! `COCO_ICON`: the icon of the program (.ico), the launcher's.
const TOOLS: [&str; 10] = [
    "larp-convert.exe", "scarlett-gut.exe", "larp_hal.dll", "cut10_runtime_entry_detours.json", "cut10c_calls.json",
    "cut10c_fixed.json", "m6_1_ring_rmw_detours.json", "m6_1b_escaped_rmw_detours.json", "m6_2_readbacks_detours.json",
    "sga_157_detours.json",
];

fn main() {
    for (var, name) in [("COCO_ENGINE", "engine"), ("COCO_SETTINGS", "settings"), ("COCO_BAKER", "baker")] {
        println!("cargo:rerun-if-env-changed={var}");
        let from = std::env::var(var).unwrap_or_else(|_| panic!("set {var}"));
        println!("cargo:rerun-if-changed={from}");
        let to = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join(name);
        std::fs::copy(&from, to).unwrap_or_else(|e| panic!("{from}: {e}"));
    }
    println!("cargo:rerun-if-env-changed=COCO_ICON");
    let icon = std::env::var("COCO_ICON").expect("set COCO_ICON");
    println!("cargo:rerun-if-changed={icon}");
    let res = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("icon.res");
    std::fs::write(&res, icon_res(&std::fs::read(&icon).unwrap_or_else(|e| panic!("{icon}: {e}")))).unwrap();
    println!("cargo:rustc-link-arg-bins={}", res.display());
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

/// The images of an .ico as the compiled resources (.res) the linker takes: one RT_ICON each, and the group naming them.
fn icon_res(ico: &[u8]) -> Vec<u8> {
    const ICON: u16 = 3;
    const GROUP: u16 = 14;
    fn put(res: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
        res.extend((data.len() as u32).to_le_bytes());
        res.extend(32u32.to_le_bytes());
        for word in [0xFFFF, kind, 0xFFFF, id, 0, 0, 0, 0, 0, 0, 0, 0] {
            res.extend(u16::to_le_bytes(word));
        }
        res.extend(data);
        res.resize(res.len().next_multiple_of(4), 0);
    }
    assert_eq!(ico[..4], [0, 0, 1, 0], "not an .ico");
    let count = u16::from_le_bytes([ico[4], ico[5]]);
    let mut res = Vec::new();
    // What tells a 32-bit .res: an empty resource first.
    put(&mut res, 0, 0, &[]);
    let mut group = ico[..6].to_vec();
    for (id, entry) in (1..=count).zip(ico[6..].chunks_exact(16)) {
        let at = |n: usize| u32::from_le_bytes(entry[n..n + 4].try_into().unwrap()) as usize;
        put(&mut res, ICON, id, &ico[at(12)..at(12) + at(8)]);
        group.extend(&entry[..12]);
        group.extend(id.to_le_bytes());
    }
    put(&mut res, GROUP, 1, &group);
    res
}

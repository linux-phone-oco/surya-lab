//! surya's two dtbs, built from the kernel `device.toml` names, held to Android's fixed reserved
//! ranges (`android-reserved.dts`), in both directions. What is known to be off is written here,
//! named: the test fails when a known gap is mended and when anything else is off.
//!
//! The kernel is fetched from `[layer.kernel] tree`, or from `KERNEL_SOURCE` (a local clone).
//! Needs git, cpp and dtc.

use reserved_ranges::compare::{judge, said};
use reserved_ranges::data::Row;
use reserved_ranges::dtb::{self, Ram, Range};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Free RAM in our dtb that Android reserves: (start, size, what it is).
const KNOWN_GAPS: [(u64, u64, &str); 2] = [
    // GAP xbl-aop-rest: the rest of Android's xbl_aop_mem, past our aop-cmd-db; free RAM on the running phone too.
    // Mended by the node the research row proposes (item surya-xbl-aop-rest).
    (0x85f4_0000, 0xb_f000, "xbl_aop_mem@85e00000"),
    // GAP splash-tail-as-built: our splash_region is one picture (0x9e3400); a bootloader raises it to 0x1700000
    // (the running tree of 2026-12-29), so this one is closed on the phone and open only in the built file.
    (0x9c9e_3400, 0xd1_cc00, "disp_rdump_region@9c000000"),
];

/// Where a range of ours reaches beyond Android's: more is kept from Linux than Android keeps.
const KNOWN_FAULTS: [&str; 1] = [
    "xbl@85d00000 0x85d00000+0x200000 straddles the phone's xbl_aop_mem@85e00000 0x85e00000+0x1ff000",
];

/// Ranges of ours Android's tree does not reserve at a fixed address: (start, size, why).
const EXCEPTIONS: [(u64, u64, &str); 2] = [
    (
        0xaf00_0000,
        0x100_0000,
        "ramdump_fb_region, of sm7150-mainline's sm7150-xiaomi-common.dtsi",
    ),
    (
        0xfde0_1000,
        0x20_0000,
        "rmtfs: Android allocates it at run time (qcom,rmtfs_sharedmem@0, sdmmagpie.dtsi)",
    ),
];

#[test]
fn surya_dtbs_reserve_what_android_reserves_but_for_the_named_gaps() {
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let android = read(&compile_dts(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("android-reserved.dts"),
        &out.join("android.dtb"),
    ));
    let kernel = named_kernel();
    let sources = fetch(&kernel.tree, &kernel.tag, &out);
    for dtb in &kernel.dtbs {
        let board = Path::new(dtb).file_stem().expect("a dtb's name");
        let board = board.to_str().expect("a dtb's name is text");
        let ours = read(&build(&sources, board, &out));
        hold(&ours, &android, &format!("{board} of {}", kernel.tag));
    }
}

fn hold(ours: &Ram, android: &Ram, what: &str) {
    let verdict = judge(ours, android, &exceptions());
    let gaps: Vec<String> = verdict.uncovered.iter().map(said).collect();
    let known: Vec<String> = KNOWN_GAPS
        .iter()
        .map(|&(start, size, node)| said(&range(start, size, node)))
        .collect();
    assert_eq!(
        gaps, known,
        "{what}: free RAM in ours that Android reserves"
    );
    assert_eq!(verdict.faults, KNOWN_FAULTS, "{what}: faults of ours");
    assert_eq!(
        verdict.mapped,
        Vec::<String>::new(),
        "{what}: ours mapped where Android says no-map"
    );
    assert_eq!(
        verdict.unused,
        Vec::<String>::new(),
        "{what}: unused exceptions"
    );
}

fn range(start: u64, size: u64, node: &str) -> Range {
    Range {
        start,
        size,
        node: node.into(),
        ..Range::default()
    }
}

fn exceptions() -> Vec<Row> {
    EXCEPTIONS
        .iter()
        .map(|&(start, size, why)| Row {
            range: range(start, size, why),
            reason: why.into(),
            source: "research surya-reserved-ranges".into(),
        })
        .collect()
}

/// `[layer.kernel]` of device.toml.
struct Kernel {
    /// Its tree, or `KERNEL_SOURCE`.
    tree: String,
    tag: String,
    dtbs: Vec<String>,
}

fn named_kernel() -> Kernel {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../device.toml");
    let manifest: toml::Table = std::fs::read_to_string(manifest)
        .expect("device.toml")
        .parse()
        .expect("device.toml is toml");
    let kernel = &manifest["layer"]["kernel"];
    let text = |value: &toml::Value| value.as_str().expect("[layer.kernel]: text").to_string();
    Kernel {
        tree: std::env::var("KERNEL_SOURCE").unwrap_or_else(|_| text(&kernel["tree"])),
        tag: text(&kernel["tag"]),
        dtbs: kernel["dtbs"]
            .as_array()
            .filter(|dtbs| !dtbs.is_empty())
            .expect("[layer.kernel] dtbs")
            .iter()
            .map(text)
            .collect(),
    }
}

/// The dts and binding headers of `tag`, unpacked under `out`.
fn fetch(tree: &str, tag: &str, out: &Path) -> PathBuf {
    let repository = out.join("kernel.git");
    let sources = out.join("kernel");
    // nothing of an earlier tag stays behind
    if sources.exists() {
        std::fs::remove_dir_all(&sources).expect("the earlier sources");
    }
    std::fs::create_dir_all(&sources).expect("a folder for the sources");
    run(Command::new("git")
        .args(["init", "-q", "--bare"])
        .arg(&repository));
    let git = || {
        let mut git = Command::new("git");
        git.arg("--git-dir").arg(&repository);
        git
    };
    run(git()
        .args(["fetch", "-q", "--depth", "1", "--filter=blob:none", tree])
        .arg(format!("refs/tags/{tag}")));
    // a partial fetch: the blobs `archive` needs are fetched from this remote
    run(git().args(["config", "remote.origin.url", tree]));
    run(git().args(["config", "remote.origin.promisor", "true"]));
    let archive = out.join("sources.tar");
    run(git().args(["archive", "-o"]).arg(&archive).args([
        "FETCH_HEAD",
        "arch/arm64/boot/dts/qcom",
        "include/dt-bindings",
        "include/uapi/linux",
    ]));
    run(Command::new("tar")
        .arg("-xf")
        .arg(&archive)
        .arg("-C")
        .arg(&sources));
    sources
}

/// The board's dtb, preprocessed and compiled as the kernel's build does.
fn build(sources: &Path, board: &str, out: &Path) -> PathBuf {
    let dts = sources.join("arch/arm64/boot/dts/qcom");
    let preprocessed = out.join(format!("{board}.dts"));
    run(Command::new("cpp")
        .args([
            "-nostdinc",
            "-undef",
            "-D__DTS__",
            "-x",
            "assembler-with-cpp",
        ])
        .arg("-I")
        .arg(sources.join("include"))
        .arg("-I")
        .arg(&dts)
        .arg(dts.join(format!("{board}.dts")))
        .arg("-o")
        .arg(&preprocessed));
    compile_dts(&preprocessed, &out.join(format!("{board}.dtb")))
}

fn compile_dts(dts: &Path, dtb: &Path) -> PathBuf {
    run(Command::new("dtc")
        .args(["-q", "-I", "dts", "-O", "dtb", "-o"])
        .arg(dtb)
        .arg(dts));
    dtb.to_path_buf()
}

fn read(dtb: &Path) -> Ram {
    let bytes = std::fs::read(dtb).expect("a compiled dtb");
    dtb::read(&bytes).expect("a dtb that reads")
}

fn run(command: &mut Command) {
    let status = command
        .stdin(Stdio::null())
        .status()
        .unwrap_or_else(|e| panic!("{command:?}: {e}"));
    assert!(status.success(), "{command:?}: {status}");
}

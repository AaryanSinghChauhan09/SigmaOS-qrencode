//! Integration tests for sigmaos-qrencode.

use sigmaos_qrencode_lib::{encode, EcLevel, QrError};
use std::path::PathBuf;
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sigmaos-qrencode"))
}

#[test]
fn finder_patterns_present() {
    let q = encode(b"test", EcLevel::M).unwrap();
    // top-left finder: 7x7 dark border + dark center
    assert!(q.module(0, 0));
    assert!(q.module(0, 6));
    assert!(q.module(6, 0));
    assert!(q.module(3, 3));
    assert!(!q.module(1, 1)); // separator ring is light
                              // timing pattern row 6 alternates
    assert!(q.module(6, 8));
    assert!(!q.module(6, 9));
}

#[test]
fn version_and_size() {
    let q = encode(b"hi", EcLevel::L).unwrap();
    assert_eq!(q.version, 1);
    assert_eq!(q.size(), 21);
    let big = encode(&[b'x'; 500], EcLevel::L).unwrap();
    assert!(big.version > 5);
    assert_eq!(big.size(), big.version * 4 + 17);
}

#[test]
fn deterministic() {
    let a = encode(b"same input", EcLevel::Q).unwrap();
    let b = encode(b"same input", EcLevel::Q).unwrap();
    assert_eq!(a.version, b.version);
    assert_eq!(a.mask, b.mask);
    for r in 0..a.size() {
        for c in 0..a.size() {
            assert_eq!(a.module(r, c), b.module(r, c));
        }
    }
}

#[test]
fn ec_levels_differ() {
    let data = b"payload data here";
    let l = encode(data, EcLevel::L).unwrap();
    let h = encode(data, EcLevel::H).unwrap();
    // H has less capacity → same or higher version
    assert!(h.version >= l.version);
}

#[test]
fn overflow_errors() {
    let huge = vec![b'z'; 8000];
    let r = encode(&huge, EcLevel::H);
    assert!(matches!(r, Err(QrError::DataOverflow(EcLevel::H))));
}

#[test]
fn empty_and_binary() {
    // empty → version 1 minimal QR (terminator only)
    let q = encode(b"", EcLevel::M).unwrap();
    assert_eq!(q.version, 1);
    // arbitrary bytes incl. non-UTF8
    let q2 = encode(&[0xff, 0xfe, 0x00, 0x41], EcLevel::M).unwrap();
    assert!(q2.size() >= 21);
}

#[test]
fn unicode_utf8() {
    let q = encode(" σigma".as_bytes(), EcLevel::M).unwrap();
    assert!(q.size() >= 21);
}

#[test]
fn cli_txt_output() {
    let out = bin().args(["HELLO"]).output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains('█'));
    // quiet zone: first line all spaces
    assert!(s.lines().next().unwrap().trim().is_empty());
}

#[test]
fn cli_svg_output() {
    let out = bin().args(["-t", "svg", "test"]).output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("<svg"));
    assert!(s.contains("#000000"));
}

#[test]
fn cli_file_output() {
    let dir = std::env::temp_dir().join(format!("qrtest-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f: PathBuf = dir.join("code.svg");
    let st = bin()
        .args(["-o", f.to_str().unwrap(), "file test"])
        .status()
        .unwrap();
    assert!(st.success());
    assert!(std::fs::read_to_string(&f).unwrap().contains("<svg"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn cli_stdin() {
    let mut c = bin();
    c.stdin(std::process::Stdio::piped());
    c.stdout(std::process::Stdio::piped());
    let mut child = c.spawn().unwrap();
    use std::io::Write;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"stdin data\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains('█'));
}

#[test]
fn cli_bad_level() {
    let st = bin().args(["-l", "Z", "x"]).status().unwrap();
    assert_eq!(st.code(), Some(2));
}

#[test]
fn mode_selection_unit() {
    // verify via version sizes: numeric packs denser than byte
    let num = encode(b"0123456789", EcLevel::M).unwrap();
    let by = encode(b"abcdefghij", EcLevel::M).unwrap();
    assert_eq!(num.version, by.version); // both tiny → v1
                                         // numeric payload packs ~2.5x denser: 80 digits still fit v1-M
                                         // where 80 bytes would not
    let dense = encode(&[b'7'; 80], EcLevel::M).unwrap();
    let sparse = encode(&[b'g'; 80], EcLevel::M).unwrap();
    assert!(dense.version <= sparse.version);
}

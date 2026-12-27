//! Oracle comparison tests against python-qrcode matrices.
//!
//! These tests are #[ignore]d by default — they require pre-generated
//! oracle files at /tmp/qr_<tag>.txt (version line + 0/1 matrix rows),
//! produced by:
//!
//!   python3 - <<'PY'
//!   import sys; sys.path.insert(0,'/usr/lib/python3/dist-packages')
//!   import qrcode
//!   qr=qrcode.QRCode(version=None,error_correction=qrcode.constants.ERROR_CORRECT_M)
//!   qr.add_data(TEXT, optimize=0); qr.make(fit=True)
//!   print(qr.version); [print(''.join('1' if c else '0' for c in r)) for r in qr.modules]
//!   PY
//!
//! Run: cargo test -- --ignored oracle

use sigmaos_qrencode_lib::{encode, EcLevel};
use std::fs;

fn check(tag: &str, data: &[u8], ec: EcLevel) {
    let path = format!("/tmp/qr_{tag}.txt");
    let Ok(content) = fs::read_to_string(&path) else {
        eprintln!("skip {tag}: no oracle file");
        return;
    };
    let mut lines = content.lines();
    let expected_version: usize = lines.next().unwrap().trim().parse().unwrap();
    let qr = encode(data, ec).unwrap();
    assert_eq!(qr.version, expected_version, "{tag}: version mismatch");
    let mut row = 0;
    for line in lines {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        for (col, ch) in line.chars().enumerate() {
            let expected = ch == '1';
            assert_eq!(
                qr.module(row, col),
                expected,
                "{tag}: module({row},{col}) differs"
            );
        }
        row += 1;
    }
    assert_eq!(row, qr.size(), "{tag}: row count");
}

#[test]
#[ignore]
fn oracle_hello() {
    check("hello", b"HELLO WORLD", EcLevel::M);
}

#[test]
#[ignore]
fn oracle_url() {
    check("url", b"https://sigmaos.dev", EcLevel::L);
}

#[test]
#[ignore]
fn oracle_num() {
    check("num", b"12345678901234567890", EcLevel::Q);
}

#[test]
#[ignore]
fn oracle_fox() {
    check(
        "fox",
        b"The quick brown fox jumps over the lazy dog!",
        EcLevel::H,
    );
}

#[test]
#[ignore]
fn oracle_mixed() {
    check("mixed", b"Mixed CASE 123 !@#", EcLevel::M);
}

#[test]
#[ignore]
fn oracle_long() {
    check("long", &[b'A'; 300], EcLevel::M);
}

#![forbid(unsafe_code)]
//! SigmaOS-qrencode — QR code generator CLI.
//!
//! Commands:
//!   encode <text> [--ec L|M|Q|H] [--version N] [--out ascii|uni|matrix]
//!   wifi <ssid> <password> [--enc WPA|WEP|nopass]
//!   contact <name> <phone> <email>
//!   url <url>
//!   estimate <len-bytes> [--ec L|M|Q|H]
//!   validate <text>

use std::process::ExitCode;

use qrencode::{self as qr, ErrorCorrection, QrCode, QrVersion};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("qrencode: {msg}");
    ExitCode::FAILURE
}

fn usage() -> ! {
    eprintln!(
        "usage: sigmaos-qrencode <command> [args]\n\
         commands:\n\
         \x20 encode <text> [--ec L|M|Q|H] [--version N] [--out ascii|uni|matrix]\n\
         \x20 wifi <ssid> <password> [--enc WPA|WEP|nopass]\n\
         \x20 contact <name> <phone> <email>\n\
         \x20 url <url>\n\
         \x20 estimate <len> [--ec L|M|Q|H]\n\
         \x20 validate <text>"
    );
    std::process::exit(2);
}

fn parse_ec(s: &str) -> Result<ErrorCorrection, ExitCode> {
    match s.to_ascii_uppercase().as_str() {
        "L" => Ok(ErrorCorrection::Low),
        "M" => Ok(ErrorCorrection::Medium),
        "Q" => Ok(ErrorCorrection::Quartile),
        "H" => Ok(ErrorCorrection::High),
        _ => Err(fail("--ec must be L, M, Q, or H")),
    }
}

fn print_code(code: &QrCode, out: &str) {
    match out {
        "uni" => println!("{}", code.to_unicode()),
        "matrix" => println!("{}", code.to_matrix()),
        _ => println!("{}", code.to_ascii()),
    }
}

fn encode(data: &str, ec: ErrorCorrection, version: Option<u8>, out: &str) -> ExitCode {
    if let Err(e) = qr::validate_data(data) {
        return fail(e);
    }
    let code = match version {
        Some(v) => match QrCode::with_options(data, ec, QrVersion(v)) {
            Ok(c) => c,
            Err(e) => return fail(e),
        },
        None => match QrCode::with_ec(data, ec) {
            Ok(c) => c,
            Err(e) => return fail(e),
        },
    };
    println!(
        "# version={} ec={} size={}",
        code.version.0,
        code.error_correction.as_str(),
        code.module_count()
    );
    print_code(&code, out);
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else { usage() };
    let rest = &args[1..];

    // Shared flag parsing for encode-ish commands.
    let mut ec = ErrorCorrection::Quartile;
    let mut version = None;
    let mut out = "ascii".to_string();
    let mut positional: Vec<String> = Vec::new();
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--ec" => {
                i += 1;
                let Some(v) = rest.get(i) else { usage() };
                match parse_ec(v) {
                    Ok(e) => ec = e,
                    Err(c) => return c,
                }
            }
            "--version" => {
                i += 1;
                let Some(v) = rest.get(i) else { usage() };
                match v.parse::<u8>() {
                    Ok(n @ 1..=40) => version = Some(n),
                    _ => return fail("--version must be 1..=40"),
                }
            }
            "--out" => {
                i += 1;
                let Some(v) = rest.get(i) else { usage() };
                if !matches!(v.as_str(), "ascii" | "uni" | "matrix") {
                    return fail("--out must be ascii, uni, or matrix");
                }
                out = v.clone();
            }
            "--enc" => {
                i += 1;
                let Some(v) = rest.get(i) else { usage() };
                if !matches!(v.to_ascii_uppercase().as_str(), "WPA" | "WEP" | "NOPASS") {
                    return fail("--enc must be WPA, WEP, or nopass");
                }
                // stash into positional slot handled below for wifi
                positional.push(format!("__enc={}", v.to_ascii_uppercase()));
            }
            s => positional.push(s.to_string()),
        }
        i += 1;
    }

    match cmd.as_str() {
        "encode" => {
            let Some(text) = positional.first() else {
                usage()
            };
            encode(text, ec, version, &out)
        }
        "wifi" => {
            let enc = positional
                .iter()
                .find_map(|p| p.strip_prefix("__enc="))
                .unwrap_or("WPA");
            let plain: Vec<&String> = positional
                .iter()
                .filter(|p| !p.starts_with("__enc="))
                .collect();
            let (Some(ssid), Some(pass)) = (plain.first(), plain.get(1)) else {
                usage()
            };
            let enc_val = if enc == "NOPASS" { "nopass" } else { enc };
            encode(&qr::wifi_qr(ssid, pass, enc_val), ec, version, &out)
        }
        "contact" => {
            let (Some(name), Some(phone), Some(email)) =
                (positional.first(), positional.get(1), positional.get(2))
            else {
                usage()
            };
            encode(&qr::contact_qr(name, phone, email), ec, version, &out)
        }
        "url" => {
            let Some(url) = positional.first() else {
                usage()
            };
            encode(url, ec, version, &out)
        }
        "estimate" => {
            let Some(len) = positional.first() else {
                usage()
            };
            let Ok(n) = len.parse::<usize>() else {
                return fail("length must be an integer");
            };
            let v = qr::estimate_version(n, ec);
            println!("bytes={n} ec={} -> version {}", ec.as_str(), v.0);
            ExitCode::SUCCESS
        }
        "validate" => {
            let Some(text) = positional.first() else {
                usage()
            };
            match qr::validate_data(text) {
                Ok(()) => {
                    println!("valid ({} bytes)", text.len());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        _ => usage(),
    }
}

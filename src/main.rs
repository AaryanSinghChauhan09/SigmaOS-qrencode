#![forbid(unsafe_code)]

//! sigmaos-qrencode — QR Code generator CLI.
//!
//! Usage:
//!   sigmaos-qrencode [-o FILE] [-l LEVEL] [-t svg|pbm|txt|ansi] [TEXT]
//!   echo TEXT | sigmaos-qrencode
//!
//! Options:
//!   -l, --level L|M|Q|H   error-correction level (default M)
//!   -o, --output FILE     write to file (default stdout)
//!   -t, --type FMT        svg | pbm | txt | ansi (default: svg if -o .svg,
//!                         else txt)
//!   -s, --scale N         PBM/SVG module scale (default 8 for pbm/svg)
//!   -q, --quiet N         quiet-zone modules (default 4)

use sigmaos_qrencode_lib::{self as qr, EcLevel, Qr, QrError};
use std::io::{self, Read, Write};
use std::process::ExitCode;

fn usage() -> ! {
    eprintln!(
        "usage: sigmaos-qrencode [-l L|M|Q|H] [-o FILE] [-t svg|pbm|txt|ansi] [-s N] [-q N] [TEXT]"
    );
    std::process::exit(2);
}

fn svg(q: &Qr, scale: usize, quiet: usize) -> String {
    let n = q.size();
    let dim = (n + quiet * 2) * scale;
    let mut s = String::with_capacity(n * n * 8 + 256);
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {dim} {dim}\" shape-rendering=\"crispEdges\">\n<rect width=\"{dim}\" height=\"{dim}\" fill=\"#ffffff\"/>\n<path fill=\"#000000\" d=\""
    ));
    for r in 0..n {
        for c in 0..n {
            if q.module(r, c) {
                s.push_str(&format!(
                    "M{} {}h{scale}v{scale}h-{scale}z",
                    (c + quiet) * scale,
                    (r + quiet) * scale
                ));
            }
        }
    }
    s.push_str("\"/>\n</svg>\n");
    s
}

fn pbm(q: &Qr, scale: usize, quiet: usize) -> String {
    let n = q.size() + quiet * 2;
    let dim = n * scale;
    let mut s = format!("P1\n{dim} {dim}\n");
    for r in 0..dim {
        for c in 0..dim {
            let qr = if r >= quiet * scale
                && r < (quiet + q.size()) * scale
                && c >= quiet * scale
                && c < (quiet + q.size()) * scale
            {
                q.module((r - quiet * scale) / scale, (c - quiet * scale) / scale)
            } else {
                false
            };
            s.push(if qr { '1' } else { '0' });
            s.push(if c % 70 == 69 { '\n' } else { ' ' });
        }
        s.push('\n');
    }
    s
}

fn txt(q: &Qr, quiet: usize) -> String {
    let n = q.size();
    let mut s = String::new();
    for _ in 0..quiet {
        s.push_str(&" ".repeat(n + quiet * 2));
        s.push('\n');
    }
    for r in 0..n {
        s.push_str(&" ".repeat(quiet));
        for c in 0..n {
            s.push(if q.module(r, c) { '█' } else { ' ' });
        }
        s.push_str(&" ".repeat(quiet));
        s.push('\n');
    }
    for _ in 0..quiet {
        s.push_str(&" ".repeat(n + quiet * 2));
        s.push('\n');
    }
    s
}

fn ansi(q: &Qr, quiet: usize) -> String {
    // Two vertical modules per terminal row via upper/lower half blocks.
    let n = q.size();
    let mut s = String::new();
    for _ in 0..quiet {
        s.push_str(&" ".repeat(n + quiet * 2));
        s.push('\n');
    }
    let mut r = 0;
    while r < n {
        s.push_str(&" ".repeat(quiet));
        for c in 0..n {
            let top = q.module(r, c);
            let bot = r + 1 < n && q.module(r + 1, c);
            let ch = match (top, bot) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            };
            s.push(ch);
        }
        s.push_str(&" ".repeat(quiet));
        s.push('\n');
        r += 2;
    }
    if n % 2 == 1 {
        // odd row count handled naturally (last row pairs with blank)
    }
    for _ in 0..quiet / 2 + 1 {
        s.push_str(&" ".repeat(n + quiet * 2));
        s.push('\n');
    }
    s
}

fn run() -> Result<(), QrError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // text may come from args or stdin
    let mut level = EcLevel::M;
    let mut output: Option<String> = None;
    let mut fmt = "auto".to_string();
    let mut scale = 8usize;
    let mut quiet = 4usize;
    let mut text_parts: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-l" | "--level" => {
                i += 1;
                if i >= args.len() {
                    usage();
                }
                level =
                    EcLevel::parse(&args[i]).ok_or_else(|| QrError::BadLevel(args[i].clone()))?;
            }
            "-o" | "--output" => {
                i += 1;
                if i >= args.len() {
                    usage();
                }
                output = Some(args[i].clone());
            }
            "-t" | "--type" => {
                i += 1;
                if i >= args.len() {
                    usage();
                }
                fmt = args[i].clone();
            }
            "-s" | "--scale" => {
                i += 1;
                if i >= args.len() {
                    usage();
                }
                scale = args[i].parse().unwrap_or(8).max(1);
            }
            "-q" | "--quiet" => {
                i += 1;
                if i >= args.len() {
                    usage();
                }
                quiet = args[i].parse().unwrap_or(4);
            }
            "-h" | "--help" => usage(),
            other => text_parts.push(other.to_string()),
        }
        i += 1;
    }

    let data = if !text_parts.is_empty() {
        text_parts.join(" ").into_bytes()
    } else {
        let mut buf = Vec::new();
        io::stdin()
            .read_to_end(&mut buf)
            .map_err(|_| QrError::BadLevel("stdin".into()))?;
        while buf.last() == Some(&b'\n') || buf.last() == Some(&b'\r') {
            buf.pop();
        }
        buf
    };
    if data.is_empty() {
        usage();
    }

    let q = qr::encode(&data, level)?;

    let format = if fmt == "auto" {
        match &output {
            Some(o) if o.ends_with(".svg") => "svg",
            Some(o) if o.ends_with(".pbm") => "pbm",
            _ => "txt",
        }
    } else {
        fmt.as_str()
    };

    let rendered = match format {
        "svg" => svg(&q, scale, quiet),
        "pbm" => pbm(&q, scale, quiet),
        "txt" => txt(&q, quiet),
        "ansi" => ansi(&q, quiet),
        other => {
            eprintln!("unknown format: {other}");
            std::process::exit(2);
        }
    };

    match output {
        Some(path) => {
            std::fs::write(&path, rendered)
                .map_err(|e| QrError::BadLevel(format!("write {path}: {e}")))?;
            eprintln!("wrote {} (version {}, EC {})", path, q.version, level);
        }
        None => {
            print!("{rendered}");
            io::stdout().flush().ok();
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(QrError::DataOverflow(ec)) => {
            eprintln!("qrencode: data too long for EC level {ec} (max version 40)");
            ExitCode::from(1)
        }
        Err(QrError::BadLevel(s)) => {
            eprintln!("qrencode: {s}");
            ExitCode::from(2)
        }
    }
}

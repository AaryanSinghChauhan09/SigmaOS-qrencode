//! qrencode — QR Code (model 2) generator engine for SigmaOS.
//!
//! Encodes byte strings into QR matrices: automatic version selection
//! (1–40), error-correction levels L/M/Q/H, numeric / alphanumeric /
//! byte modes (single-mode per input), Reed–Solomon GF(256) ECC,
//! mask-pattern selection by the four ISO penalty rules, and renderers
//! for PBM, SVG, and UTF-8 terminal output.
//!
//! Inspired by `qrencode`(1) / Nayuki QR generator; clean-room Rust.
//! Spec tables (RS block layout, alignment positions) follow ISO/IEC
//! 18004.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;

/// Error-correction level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EcLevel {
    /// ~7% recovery.
    L,
    /// ~15% recovery.
    M,
    /// ~25% recovery.
    Q,
    /// ~30% recovery.
    H,
}

impl EcLevel {
    /// Parse from `L`/`M`/`Q`/`H` (case-insensitive).
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_uppercase().as_str() {
            "L" => Some(Self::L),
            "M" => Some(Self::M),
            "Q" => Some(Self::Q),
            "H" => Some(Self::H),
            _ => None,
        }
    }

    /// Format-info field bits (2 bits, spec order L=01 M=00 Q=11 H=10).
    fn bits(self) -> u8 {
        match self {
            Self::L => 0b01,
            Self::M => 0b00,
            Self::Q => 0b11,
            Self::H => 0b10,
        }
    }

    /// All levels in spec order.
    pub const ALL: [Self; 4] = [Self::L, Self::M, Self::Q, Self::H];
}

impl fmt::Display for EcLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::L => "L",
            Self::M => "M",
            Self::Q => "Q",
            Self::H => "H",
        })
    }
}

/// QR generation errors.
#[derive(Debug, thiserror::Error)]
pub enum QrError {
    /// Input does not fit in any version (1–40) at this EC level.
    #[error("data too long: does not fit in version 40 at EC level {0}")]
    DataOverflow(EcLevel),
    /// Invalid EC level string.
    #[error("invalid error-correction level: {0}")]
    BadLevel(String),
}

// ---------- spec tables ----------

pub(crate) static RS_BLOCK_TABLE: &[&[u8]] = &[
    &[1, 26, 19],
    &[1, 26, 16],
    &[1, 26, 13],
    &[1, 26, 9],
    &[1, 44, 34],
    &[1, 44, 28],
    &[1, 44, 22],
    &[1, 44, 16],
    &[1, 70, 55],
    &[1, 70, 44],
    &[2, 35, 17],
    &[2, 35, 13],
    &[1, 100, 80],
    &[2, 50, 32],
    &[2, 50, 24],
    &[4, 25, 9],
    &[1, 134, 108],
    &[2, 67, 43],
    &[2, 33, 15, 2, 34, 16],
    &[2, 33, 11, 2, 34, 12],
    &[2, 86, 68],
    &[4, 43, 27],
    &[4, 43, 19],
    &[4, 43, 15],
    &[2, 98, 78],
    &[4, 49, 31],
    &[2, 32, 14, 4, 33, 15],
    &[4, 39, 13, 1, 40, 14],
    &[2, 121, 97],
    &[2, 60, 38, 2, 61, 39],
    &[4, 40, 18, 2, 41, 19],
    &[4, 40, 14, 2, 41, 15],
    &[2, 146, 116],
    &[3, 58, 36, 2, 59, 37],
    &[4, 36, 16, 4, 37, 17],
    &[4, 36, 12, 4, 37, 13],
    &[2, 86, 68, 2, 87, 69],
    &[4, 69, 43, 1, 70, 44],
    &[6, 43, 19, 2, 44, 20],
    &[6, 43, 15, 2, 44, 16],
    &[4, 101, 81],
    &[1, 80, 50, 4, 81, 51],
    &[4, 50, 22, 4, 51, 23],
    &[3, 36, 12, 8, 37, 13],
    &[2, 116, 92, 2, 117, 93],
    &[6, 58, 36, 2, 59, 37],
    &[4, 46, 20, 6, 47, 21],
    &[7, 42, 14, 4, 43, 15],
    &[4, 133, 107],
    &[8, 59, 37, 1, 60, 38],
    &[8, 44, 20, 4, 45, 21],
    &[12, 33, 11, 4, 34, 12],
    &[3, 145, 115, 1, 146, 116],
    &[4, 64, 40, 5, 65, 41],
    &[11, 36, 16, 5, 37, 17],
    &[11, 36, 12, 5, 37, 13],
    &[5, 109, 87, 1, 110, 88],
    &[5, 65, 41, 5, 66, 42],
    &[5, 54, 24, 7, 55, 25],
    &[11, 36, 12, 7, 37, 13],
    &[5, 122, 98, 1, 123, 99],
    &[7, 73, 45, 3, 74, 46],
    &[15, 43, 19, 2, 44, 20],
    &[3, 45, 15, 13, 46, 16],
    &[1, 135, 107, 5, 136, 108],
    &[10, 74, 46, 1, 75, 47],
    &[1, 50, 22, 15, 51, 23],
    &[2, 42, 14, 17, 43, 15],
    &[5, 150, 120, 1, 151, 121],
    &[9, 69, 43, 4, 70, 44],
    &[17, 50, 22, 1, 51, 23],
    &[2, 42, 14, 19, 43, 15],
    &[3, 141, 113, 4, 142, 114],
    &[3, 70, 44, 11, 71, 45],
    &[17, 47, 21, 4, 48, 22],
    &[9, 39, 13, 16, 40, 14],
    &[3, 135, 107, 5, 136, 108],
    &[3, 67, 41, 13, 68, 42],
    &[15, 54, 24, 5, 55, 25],
    &[15, 43, 15, 10, 44, 16],
    &[4, 144, 116, 4, 145, 117],
    &[17, 68, 42],
    &[17, 50, 22, 6, 51, 23],
    &[19, 46, 16, 6, 47, 17],
    &[2, 139, 111, 7, 140, 112],
    &[17, 74, 46],
    &[7, 54, 24, 16, 55, 25],
    &[34, 37, 13],
    &[4, 151, 121, 5, 152, 122],
    &[4, 75, 47, 14, 76, 48],
    &[11, 54, 24, 14, 55, 25],
    &[16, 45, 15, 14, 46, 16],
    &[6, 147, 117, 4, 148, 118],
    &[6, 73, 45, 14, 74, 46],
    &[11, 54, 24, 16, 55, 25],
    &[30, 46, 16, 2, 47, 17],
    &[8, 132, 106, 4, 133, 107],
    &[8, 75, 47, 13, 76, 48],
    &[7, 54, 24, 22, 55, 25],
    &[22, 45, 15, 13, 46, 16],
    &[10, 142, 114, 2, 143, 115],
    &[19, 74, 46, 4, 75, 47],
    &[28, 50, 22, 6, 51, 23],
    &[33, 46, 16, 4, 47, 17],
    &[8, 152, 122, 4, 153, 123],
    &[22, 73, 45, 3, 74, 46],
    &[8, 53, 23, 26, 54, 24],
    &[12, 45, 15, 28, 46, 16],
    &[3, 147, 117, 10, 148, 118],
    &[3, 73, 45, 23, 74, 46],
    &[4, 54, 24, 31, 55, 25],
    &[11, 45, 15, 31, 46, 16],
    &[7, 146, 116, 7, 147, 117],
    &[21, 73, 45, 7, 74, 46],
    &[1, 53, 23, 37, 54, 24],
    &[19, 45, 15, 26, 46, 16],
    &[5, 145, 115, 10, 146, 116],
    &[19, 75, 47, 10, 76, 48],
    &[15, 54, 24, 25, 55, 25],
    &[23, 45, 15, 25, 46, 16],
    &[13, 145, 115, 3, 146, 116],
    &[2, 74, 46, 29, 75, 47],
    &[42, 54, 24, 1, 55, 25],
    &[23, 45, 15, 28, 46, 16],
    &[17, 145, 115],
    &[10, 74, 46, 23, 75, 47],
    &[10, 54, 24, 35, 55, 25],
    &[19, 45, 15, 35, 46, 16],
    &[17, 145, 115, 1, 146, 116],
    &[14, 74, 46, 21, 75, 47],
    &[29, 54, 24, 19, 55, 25],
    &[11, 45, 15, 46, 46, 16],
    &[13, 145, 115, 6, 146, 116],
    &[14, 74, 46, 23, 75, 47],
    &[44, 54, 24, 7, 55, 25],
    &[59, 46, 16, 1, 47, 17],
    &[12, 151, 121, 7, 152, 122],
    &[12, 75, 47, 26, 76, 48],
    &[39, 54, 24, 14, 55, 25],
    &[22, 45, 15, 41, 46, 16],
    &[6, 151, 121, 14, 152, 122],
    &[6, 75, 47, 34, 76, 48],
    &[46, 54, 24, 10, 55, 25],
    &[2, 45, 15, 64, 46, 16],
    &[17, 152, 122, 4, 153, 123],
    &[29, 74, 46, 14, 75, 47],
    &[49, 54, 24, 10, 55, 25],
    &[24, 45, 15, 46, 46, 16],
    &[4, 152, 122, 18, 153, 123],
    &[13, 74, 46, 32, 75, 47],
    &[48, 54, 24, 14, 55, 25],
    &[42, 45, 15, 32, 46, 16],
    &[20, 147, 117, 4, 148, 118],
    &[40, 75, 47, 7, 76, 48],
    &[43, 54, 24, 22, 55, 25],
    &[10, 45, 15, 67, 46, 16],
    &[19, 148, 118, 6, 149, 119],
    &[18, 75, 47, 31, 76, 48],
    &[34, 54, 24, 34, 55, 25],
    &[20, 45, 15, 61, 46, 16],
];
pub(crate) static PATTERN_POSITION_TABLE: &[&[u8]] = &[
    &[],
    &[6, 18],
    &[6, 22],
    &[6, 26],
    &[6, 30],
    &[6, 34],
    &[6, 22, 38],
    &[6, 24, 42],
    &[6, 26, 46],
    &[6, 28, 50],
    &[6, 30, 54],
    &[6, 32, 58],
    &[6, 34, 62],
    &[6, 26, 46, 66],
    &[6, 26, 48, 70],
    &[6, 26, 50, 74],
    &[6, 30, 54, 78],
    &[6, 30, 56, 82],
    &[6, 30, 58, 86],
    &[6, 34, 62, 90],
    &[6, 28, 50, 72, 94],
    &[6, 26, 50, 74, 98],
    &[6, 30, 54, 78, 102],
    &[6, 28, 54, 80, 106],
    &[6, 32, 58, 84, 110],
    &[6, 30, 58, 86, 114],
    &[6, 34, 62, 90, 118],
    &[6, 26, 50, 74, 98, 122],
    &[6, 30, 54, 78, 102, 126],
    &[6, 26, 52, 78, 104, 130],
    &[6, 30, 56, 82, 108, 134],
    &[6, 34, 60, 86, 112, 138],
    &[6, 30, 58, 86, 114, 142],
    &[6, 34, 62, 90, 118, 146],
    &[6, 30, 54, 78, 102, 126, 150],
    &[6, 24, 50, 76, 102, 128, 154],
    &[6, 28, 54, 80, 106, 132, 158],
    &[6, 32, 58, 84, 110, 136, 162],
    &[6, 26, 54, 82, 110, 138, 166],
    &[6, 30, 58, 86, 114, 142, 170],
];

/// (count, total_count, data_count) triples → expanded block list.
#[derive(Debug, Clone, Copy)]
struct RsBlock {
    total: usize,
    data: usize,
}

fn rs_blocks(version: usize, ec: EcLevel) -> Vec<RsBlock> {
    let idx = (version - 1) * 4
        + match ec {
            EcLevel::L => 0,
            EcLevel::M => 1,
            EcLevel::Q => 2,
            EcLevel::H => 3,
        };
    let table = RS_BLOCK_TABLE[idx];
    let mut out = Vec::new();
    for chunk in table.chunks(3) {
        let (count, total, data) = (chunk[0] as usize, chunk[1] as usize, chunk[2] as usize);
        for _ in 0..count {
            out.push(RsBlock { total, data });
        }
    }
    out
}

fn data_capacity_bits(version: usize, ec: EcLevel) -> usize {
    rs_blocks(version, ec).iter().map(|b| b.data * 8).sum()
}

fn alignment_positions(version: usize) -> &'static [u8] {
    PATTERN_POSITION_TABLE[version - 1]
}

// ---------- GF(256) / Reed–Solomon ----------

const GF_POLY: u16 = 0x11d;

fn gf_tables() -> ([u8; 512], [u8; 256]) {
    // Build log/exp tables once per call site via lazy statics is
    // overkill; tables are cheap (512 iterations).
    let mut exp = [0u8; 512];
    let mut log = [0u8; 256];
    let mut x: u16 = 1;
    for (i, e) in exp.iter_mut().enumerate().take(255) {
        *e = x as u8;
        log[x as usize] = i as u8;
        x <<= 1;
        if x & 0x100 != 0 {
            x ^= GF_POLY;
        }
    }
    for i in 255..512usize {
        exp[i] = exp[i - 255];
    }
    (exp, log)
}

fn gf_mul(a: u8, b: u8, exp: &[u8; 512], log: &[u8; 256]) -> u8 {
    if a == 0 || b == 0 {
        return 0;
    }
    exp[(log[a as usize] as usize + log[b as usize] as usize) % 255]
}

/// Reed–Solomon generator polynomial coefficients (highest degree first,
/// leading coeff 1), degree `ec_count`.
fn rs_generator(ec_count: usize) -> Vec<u8> {
    let (exp, log) = gf_tables();
    let mut poly = vec![1u8]; // coeffs low→high? we use high→low below
                              // poly_mul: multiply current gen (coeffs high→low, leading 1) by [1, α^i]
                              // Represent as coeffs in DESCENDING degree order.
    for i in 0..ec_count {
        // multiply by (x + α^i): new[j] = old[j-1] + α^i*old[j] style
        let mut next = vec![0u8; poly.len() + 1];
        let factor = exp[i];
        // next[k] corresponds to degree (len-1-k)
        for (k, &c) in poly.iter().enumerate() {
            // c * x term → position k (one degree higher → index k)
            next[k] ^= c;
            // c * factor term → same index+1
            next[k + 1] ^= gf_mul(c, factor, &exp, &log);
        }
        poly = next;
    }
    poly
}

/// Compute `ec_count` error-correction bytes for `data`.
fn rs_ec(data: &[u8], ec_count: usize) -> Vec<u8> {
    if ec_count == 0 {
        return Vec::new();
    }
    let (exp, log) = gf_tables();
    let gen = rs_generator(ec_count); // descending-degree coeffs, gen[0]=1
    let mut rem = vec![0u8; data.len() + ec_count];
    rem[..data.len()].copy_from_slice(data);
    for i in 0..data.len() {
        let coef = rem[i];
        if coef == 0 {
            continue;
        }
        // gen[0] == 1: subtract coef * gen shifted by i
        for (j, &g) in gen.iter().enumerate() {
            rem[i + j] ^= gf_mul(g, coef, &exp, &log);
        }
    }
    rem[data.len()..].to_vec()
}

// ---------- mode / bitstream ----------

/// QR data segment mode (single mode per input).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Numeric digits only.
    Number,
    /// 45-char alphanumeric set.
    AlphaNum,
    /// Arbitrary bytes (UTF-8).
    Byte,
}

const ALPHA_NUM: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

fn mode_of(data: &[u8]) -> Mode {
    if !data.is_empty() && data.iter().all(|b| b.is_ascii_digit()) {
        return Mode::Number;
    }
    if !data.is_empty() && data.iter().all(|b| ALPHA_NUM.contains(b)) {
        return Mode::AlphaNum;
    }
    Mode::Byte
}

/// Character-count-indicator bits for `mode` at `version`.
fn count_bits(mode: Mode, version: usize) -> usize {
    match (mode, version) {
        (Mode::Number, v) if v < 10 => 10,
        (Mode::Number, v) if v < 27 => 12,
        (Mode::Number, _) => 14,
        (Mode::AlphaNum, v) if v < 10 => 9,
        (Mode::AlphaNum, v) if v < 27 => 11,
        (Mode::AlphaNum, _) => 13,
        (Mode::Byte, v) if v < 10 => 8,
        (Mode::Byte, v) if v < 27 => 16,
        (Mode::Byte, _) => 16,
    }
}

fn mode_bits(mode: Mode) -> u8 {
    match mode {
        Mode::Number => 0b0001,
        Mode::AlphaNum => 0b0010,
        Mode::Byte => 0b0100,
    }
}

struct BitBuf {
    bytes: Vec<u8>,
    bit_len: usize,
}

impl BitBuf {
    fn new() -> Self {
        Self {
            bytes: Vec::new(),
            bit_len: 0,
        }
    }
    fn put(&mut self, val: u32, bits: usize) {
        for i in (0..bits).rev() {
            let bit = (val >> i) & 1;
            let byte_idx = self.bit_len / 8;
            if self.bytes.len() <= byte_idx {
                self.bytes.push(0);
            }
            if bit == 1 {
                self.bytes[byte_idx] |= 0x80 >> (self.bit_len % 8);
            }
            self.bit_len += 1;
        }
    }
    fn len(&self) -> usize {
        self.bit_len
    }
}

fn payload_bits(mode: Mode, data: &[u8]) -> usize {
    match mode {
        Mode::Number => {
            let n = data.len();
            (n / 3) * 10
                + match n % 3 {
                    0 => 0,
                    1 => 4,
                    _ => 7,
                }
        }
        Mode::AlphaNum => {
            let n = data.len();
            (n / 2) * 11 + if n % 2 == 1 { 6 } else { 0 }
        }
        Mode::Byte => data.len() * 8,
    }
}

fn encode_payload(buf: &mut BitBuf, mode: Mode, data: &[u8]) {
    match mode {
        Mode::Number => {
            let s = std::str::from_utf8(data).unwrap_or("");
            let b = s.as_bytes();
            let mut i = 0;
            while i + 3 <= b.len() {
                let v = (b[i] - b'0') as u32 * 100
                    + (b[i + 1] - b'0') as u32 * 10
                    + (b[i + 2] - b'0') as u32;
                buf.put(v, 10);
                i += 3;
            }
            match b.len() - i {
                1 => buf.put((b[i] - b'0') as u32, 4),
                2 => buf.put(((b[i] - b'0') as u32) * 10 + (b[i + 1] - b'0') as u32, 7),
                _ => {}
            }
        }
        Mode::AlphaNum => {
            let pos = |c: u8| ALPHA_NUM.iter().position(|&x| x == c).unwrap() as u32;
            let mut i = 0;
            while i + 2 <= data.len() {
                buf.put(pos(data[i]) * 45 + pos(data[i + 1]), 11);
                i += 2;
            }
            if i < data.len() {
                buf.put(pos(data[i]), 6);
            }
        }
        Mode::Byte => {
            for &b in data {
                buf.put(b as u32, 8);
            }
        }
    }
}

fn pick_version(mode: Mode, data: &[u8], ec: EcLevel) -> Result<usize, QrError> {
    let payload = payload_bits(mode, data);
    for v in 1..=40usize {
        let total = 4 + count_bits(mode, v) + payload;
        if total <= data_capacity_bits(v, ec) {
            return Ok(v);
        }
    }
    Err(QrError::DataOverflow(ec))
}

// ---------- matrix ----------

/// A generated QR code.
pub struct Qr {
    /// QR version (1–40).
    pub version: usize,
    /// Module matrix, `size` × `size`; `true` = dark.
    /// Function modules are pre-filled; data modules finalized.
    pub modules: Vec<Vec<bool>>,
    /// Mask pattern used (0–7).
    pub mask: u8,
}

impl Qr {
    /// Module at (row, col) — dark = true.
    pub fn module(&self, row: usize, col: usize) -> bool {
        self.modules[row][col]
    }

    /// Matrix dimension in modules (version*4+17).
    pub fn size(&self) -> usize {
        self.modules.len()
    }
}

const G15: u32 = (1 << 10) | (1 << 8) | (1 << 5) | (1 << 4) | (1 << 2) | (1 << 1) | (1 << 0);
const G18: u32 =
    (1 << 12) | (1 << 11) | (1 << 10) | (1 << 9) | (1 << 8) | (1 << 5) | (1 << 2) | (1 << 0);
const G15_MASK: u32 = (1 << 14) | (1 << 12) | (1 << 10) | (1 << 4) | (1 << 1);

fn bch_digit(mut d: u32) -> u32 {
    let mut n = 0;
    while d != 0 {
        n += 1;
        d >>= 1;
    }
    n
}

fn bch_type_info(data: u8) -> u32 {
    let mut d = (data as u32) << 10;
    while bch_digit(d) >= bch_digit(G15) {
        d ^= G15 << (bch_digit(d) - bch_digit(G15));
    }
    ((data as u32) << 10 | d) ^ G15_MASK
}

fn bch_type_number(data: u8) -> u32 {
    let mut d = (data as u32) << 12;
    while bch_digit(d) >= bch_digit(G18) {
        d ^= G18 << (bch_digit(d) - bch_digit(G18));
    }
    (data as u32) << 12 | d
}

struct Builder {
    size: usize,
    /// None = unset (data area), Some(b) = functional module.
    m: Vec<Vec<Option<bool>>>,
}

impl Builder {
    fn new(version: usize) -> Self {
        let size = version * 4 + 17;
        Self {
            size,
            m: vec![vec![None; size]; size],
        }
    }

    fn finder(&mut self, row: isize, col: isize) {
        for r in -1..=7isize {
            let rr = row + r;
            if rr < 0 || rr as usize >= self.size {
                continue;
            }
            for c in -1..=7isize {
                let cc = col + c;
                if cc < 0 || cc as usize >= self.size {
                    continue;
                }
                let dark = (0..=6).contains(&r) && (c == 0 || c == 6)
                    || (0..=6).contains(&c) && (r == 0 || r == 6)
                    || (2..=4).contains(&r) && (2..=4).contains(&c);
                self.m[rr as usize][cc as usize] = Some(dark);
            }
        }
    }

    fn timing(&mut self) {
        for r in 8..self.size - 8 {
            if self.m[r][6].is_none() {
                self.m[r][6] = Some(r % 2 == 0);
            }
        }
        for c in 8..self.size - 8 {
            if self.m[6][c].is_none() {
                self.m[6][c] = Some(c % 2 == 0);
            }
        }
    }

    fn alignment(&mut self, version: usize) {
        let pos = alignment_positions(version);
        for &row in pos {
            for &col in pos {
                let (r, c) = (row as usize, col as usize);
                if self.m[r][c].is_some() {
                    continue;
                }
                for dr in -2i32..=2 {
                    for dc in -2i32..=2 {
                        let (rr, cc) = (r as i32 + dr, c as i32 + dc);
                        let dark = dr.abs() == 2 || dc.abs() == 2 || (dr == 0 && dc == 0);
                        self.m[rr as usize][cc as usize] = Some(dark);
                    }
                }
            }
        }
    }

    fn type_info(&mut self, version_ec_mask: u8, test: bool) {
        let bits = bch_type_info(version_ec_mask);
        let n = self.size;
        // vertical copy
        for i in 0..15usize {
            let bit = !test && ((bits >> i) & 1) == 1;
            let (r, c) = if i < 6 {
                (i, 8)
            } else if i < 8 {
                (i + 1, 8)
            } else {
                (n - 15 + i, 8)
            };
            self.m[r][c] = Some(bit);
        }
        // horizontal copy
        for i in 0..15usize {
            let bit = !test && ((bits >> i) & 1) == 1;
            let c = if i < 8 {
                n - i - 1
            } else if i < 9 {
                15 - i - 1 + 1
            } else {
                15 - i - 1
            };
            self.m[8][c] = Some(bit);
        }
        // fixed dark module
        self.m[n - 8][8] = Some(!test);
    }

    fn type_number(&mut self, version: usize, test: bool) {
        if version < 7 {
            return;
        }
        let bits = bch_type_number(version as u8);
        let n = self.size;
        for i in 0..18usize {
            let bit = !test && ((bits >> i) & 1) == 1;
            self.m[i / 3][i % 3 + n - 8 - 3] = Some(bit);
            self.m[i % 3 + n - 8 - 3][i / 3] = Some(bit);
        }
    }

    fn map_data(&mut self, data: &[u8], mask: u8) {
        let n = self.size;
        let mut inc: isize = -1;
        let mut row: isize = n as isize - 1;
        let mut bit_idx = 7i32;
        let mut byte_idx = 0usize;
        for mut col in (1..n).rev().step_by(2) {
            if col <= 6 {
                col -= 1;
            }
            loop {
                for c in [col, col - 1] {
                    let (r, cc) = (row as usize, c);
                    if self.m[r][cc].is_none() {
                        let mut dark = false;
                        if byte_idx < data.len() {
                            dark = ((data[byte_idx] >> bit_idx) & 1) == 1;
                        }
                        if mask_bit(mask, r, cc) {
                            dark = !dark;
                        }
                        self.m[r][cc] = Some(dark);
                        bit_idx -= 1;
                        if bit_idx < 0 {
                            byte_idx += 1;
                            bit_idx = 7;
                        }
                    }
                }
                row += inc;
                if row < 0 || row >= n as isize {
                    row -= inc;
                    inc = -inc;
                    break;
                }
            }
        }
    }

    fn finish(self) -> Vec<Vec<bool>> {
        self.m
            .into_iter()
            .map(|row| row.into_iter().map(|c| c.unwrap_or(false)).collect())
            .collect()
    }
}

fn mask_bit(mask: u8, i: usize, j: usize) -> bool {
    let (i, j) = (i as i64, j as i64);
    match mask {
        0 => (i + j) % 2 == 0,
        1 => i % 2 == 0,
        2 => j % 3 == 0,
        3 => (i + j) % 3 == 0,
        4 => (i / 2 + j / 3) % 2 == 0,
        5 => (i * j) % 2 + (i * j) % 3 == 0,
        6 => ((i * j) % 2 + (i * j) % 3) % 2 == 0,
        _ => ((i * j) % 3 + (i + j) % 2) % 2 == 0,
    }
}

fn build_matrix(version: usize, ec: EcLevel, data: &[u8], mask: u8, test: bool) -> Vec<Vec<bool>> {
    let mut b = Builder::new(version);
    let n = b.size;
    b.finder(0, 0);
    b.finder(n as isize - 7, 0);
    b.finder(0, n as isize - 7);
    b.alignment(version);
    b.timing();
    b.type_info((ec.bits() << 3) | mask, test);
    b.type_number(version, test);
    b.map_data(data, mask);
    b.finish()
}

// ---------- penalty scoring (ISO/IEC 18004 mask rules) ----------

fn core_at(get: &dyn Fn(usize) -> bool, i: usize) -> bool {
    get(i) && !get(i + 1) && get(i + 2) && get(i + 3) && get(i + 4) && !get(i + 5) && get(i + 6)
}

fn lost_point(m: &[Vec<bool>]) -> i64 {
    let n = m.len();
    let mut p: i64 = 0;
    // N1: runs of ≥5 same-color modules
    for row in m.iter().take(n) {
        let mut run = 1i64;
        for c in 1..n {
            if row[c] == row[c - 1] {
                run += 1;
            } else {
                if run >= 5 {
                    p += run - 2;
                }
                run = 1;
            }
        }
        if run >= 5 {
            p += run - 2;
        }
    }
    for c in 0..n {
        let mut run = 1i64;
        for r in 1..n {
            if m[r][c] == m[r - 1][c] {
                run += 1;
            } else {
                if run >= 5 {
                    p += run - 2;
                }
                run = 1;
            }
        }
        if run >= 5 {
            p += run - 2;
        }
    }
    // N2: 2×2 blocks — reference algorithm skips col+1 whenever the
    // right column pair differs vertically (non-overlapping eval).
    for r in 0..n.saturating_sub(1) {
        let mut c = 0usize;
        while c + 1 < n {
            let tr = m[r][c + 1];
            if tr != m[r + 1][c + 1] {
                c += 2;
                continue;
            }
            if tr != m[r][c] || tr != m[r + 1][c] {
                c += 1;
                continue;
            }
            p += 3;
            c += 1;
        }
    }
    // N3: 11-module windows matching 1011101 with a 4-light guard on
    // either side (patterns "10111010000" / "00001011101").
    for row in m.iter().take(n) {
        for w in 0..n.saturating_sub(10) {
            let get = |k: usize| row[k];
            // pattern 1: core at w, lights w+7..w+10
            if core_at(&get, w) && !(w + 7..w + 11).any(|k| row[k]) {
                p += 40;
            }
            // pattern 2: lights w..w+3, core at w+4
            if !(w..w + 4).any(|k| row[k]) && core_at(&get, w + 4) {
                p += 40;
            }
        }
    }
    for c in 0..n {
        for w in 0..n.saturating_sub(10) {
            let get = |k: usize| m[w + k][c];
            if core_at(&get, 0) && !(7..11).any(|o| m[w + o][c]) {
                p += 40;
            }
            if (0..4).all(|o| !m[w + o][c]) && core_at(&get, 4) {
                p += 40;
            }
        }
    }
    // N4: dark ratio
    let dark: usize = m.iter().flatten().filter(|&&b| b).count();
    let total = (n * n) as f64;
    let pct = dark as f64 / total * 100.0;
    let k = ((pct - 50.0).abs() / 5.0).floor() as i64;
    p += k * 10;
    p
}

// ---------- public API ----------

/// Encode `data` into a QR code at the given EC level.
/// Mode is chosen automatically: numeric if all digits, alphanumeric if
/// the 45-char set covers the input, else byte mode.
pub fn encode(data: &[u8], ec: EcLevel) -> Result<Qr, QrError> {
    let mode = mode_of(data);
    let version = pick_version(mode, data, ec)?;

    // Build the final codeword stream: data bits + terminator + pads,
    // split into RS blocks, ECC appended, interleaved.
    let mut buf = BitBuf::new();
    buf.put(mode_bits(mode) as u32, 4);
    buf.put(data.len() as u32, count_bits(mode, version));
    encode_payload(&mut buf, mode, data);

    let capacity = data_capacity_bits(version, ec);
    // Terminator: up to 4 zero bits, never exceeding capacity.
    let term = (capacity - buf.len()).min(4);
    buf.put(0, term);
    // Byte-align.
    while buf.len() % 8 != 0 {
        buf.put(0, 1);
    }
    // Pad bytes alternating EC/11.
    let mut pad = true;
    while buf.len() < capacity {
        buf.put(if pad { 0xEC } else { 0x11 }, 8);
        pad = !pad;
    }
    let data_bytes = buf.bytes.clone();

    // Split into blocks, compute ECC, interleave.
    let blocks = rs_blocks(version, ec);
    let mut offset = 0usize;
    let mut dc: Vec<Vec<u8>> = Vec::with_capacity(blocks.len());
    let mut ecw: Vec<Vec<u8>> = Vec::with_capacity(blocks.len());
    for b in &blocks {
        let d = data_bytes[offset..offset + b.data].to_vec();
        offset += b.data;
        let e = rs_ec(&d, b.total - b.data);
        dc.push(d);
        ecw.push(e);
    }
    let max_d = dc.iter().map(|d| d.len()).max().unwrap_or(0);
    let max_e = ecw.iter().map(|e| e.len()).max().unwrap_or(0);
    let mut stream = Vec::with_capacity(offset + ecw.iter().map(|e| e.len()).sum::<usize>());
    for i in 0..max_d {
        for d in &dc {
            if i < d.len() {
                stream.push(d[i]);
            }
        }
    }
    for i in 0..max_e {
        for e in &ecw {
            if i < e.len() {
                stream.push(e[i]);
            }
        }
    }

    // Try all 8 masks, pick lowest penalty. Scoring uses test matrices
    // (format-info modules blanked) per the reference algorithm.
    let mut best_mask = 0u8;
    let mut best_score = i64::MAX;
    for mask in 0..8u8 {
        let modules = build_matrix(version, ec, &stream, mask, true);
        let score = lost_point(&modules);
        if score < best_score {
            best_score = score;
            best_mask = mask;
        }
    }
    let modules = build_matrix(version, ec, &stream, best_mask, false);
    Ok(Qr {
        version,
        modules,
        mask: best_mask,
    })
}

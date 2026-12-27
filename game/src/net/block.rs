//! Pictures repeat the same fields for every body. Encode runs of literals or copies
//! from the past 64 KiB of this picture. A late picture never holds up the next one.
use std::io;

const COPY: u8 = 128;
const MIN: usize = 4;

fn literals(out: &mut Vec<u8>, bytes: &[u8]) {
    for part in bytes.chunks(128) {
        out.push((part.len() - 1) as u8);
        out.extend_from_slice(part);
    }
}

pub(super) fn pack(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() / 6);
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    let mut last = vec![u32::MAX; 1 << 15];
    let mut start = 0;
    let mut i = 0;
    while i + MIN <= bytes.len() {
        let word = u32::from_le_bytes(bytes[i..i + MIN].try_into().unwrap());
        let slot = (word.wrapping_mul(0x9e37_79b9) >> 17) as usize;
        let from = std::mem::replace(&mut last[slot], i as u32) as usize;
        if from >= i || i - from > u16::MAX as usize || bytes[from..from + MIN] != bytes[i..i + MIN]
        {
            i += 1;
            continue;
        }
        let mut n = MIN;
        while n < MIN + 127 && i + n < bytes.len() && bytes[i + n] == bytes[from + n] {
            n += 1;
        }
        literals(&mut out, &bytes[start..i]);
        out.push(COPY | (n - MIN) as u8);
        out.extend_from_slice(&((i - from) as u16).to_le_bytes());
        i += n;
        start = i;
    }
    literals(&mut out, &bytes[start..]);
    out
}

pub(super) fn unpack(mut bytes: &[u8], limit: usize) -> io::Result<Vec<u8>> {
    let bad = || io::Error::new(io::ErrorKind::InvalidData, "Invalid picture block");
    let raw = bytes.split_off(..4).ok_or_else(bad)?;
    let size = u32::from_le_bytes(raw.try_into().unwrap()) as usize;
    if size > limit {
        return Err(bad());
    }
    let mut out = Vec::with_capacity(size);
    while let Some(&tag) = bytes.split_off_first() {
        if tag < COPY {
            let n = tag as usize + 1;
            if n > size - out.len() {
                return Err(bad());
            }
            out.extend_from_slice(bytes.split_off(..n).ok_or_else(bad)?);
        } else {
            let distance = bytes.split_off(..2).ok_or_else(bad)?;
            let distance = u16::from_le_bytes(distance.try_into().unwrap()) as usize;
            let n = MIN + (tag - COPY) as usize;
            if distance == 0 || distance > out.len() || n > size - out.len() {
                return Err(bad());
            }
            let i = out.len() - distance;
            if distance >= n {
                out.extend_from_within(i..i + n);
            } else {
                for j in i..i + n {
                    out.push(out[j]);
                }
            }
        }
    }
    (out.len() == size).then_some(out).ok_or_else(bad)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literals_copies_and_overlapping_runs_round_trip() {
        for data in [
            Vec::new(),
            vec![7; 90000],
            b"123".repeat(2048),
            (0u8..=255).cycle().take(200000).collect(),
            include_bytes!("picture.rs").to_vec(),
        ] {
            let compressed = pack(&data);
            assert_eq!(unpack(&compressed, data.len()).unwrap(), data);
            assert!(unpack(&compressed[..compressed.len() - 1], data.len()).is_err());
        }
    }

    #[test]
    fn copies_stay_inside_the_picture() {
        let mut block = pack(b"test");
        assert!(unpack(&block, 3).is_err());
        block.extend_from_slice(&[COPY, 4, 0]);
        assert!(unpack(&block, 8).is_err());
        block[0] = 8;
        assert_eq!(unpack(&block, 8).unwrap(), b"testtest");
        for wrong in [0, 5, 255] {
            block[10] = wrong;
            assert!(unpack(&block, 8).is_err());
        }
    }
}

//! A minimal OpenPGP signature check, for the one format yt-dlp publishes (D58): a
//! version 4 RSA signature over a binary document, with SHA-256 or SHA-512, made by
//! a version 4 RSA key given in ASCII armor (RFC 9580, sections 4, 5.2, 5.5 and 6).
//! Anything else is refused. The RSA arithmetic is the `rsa` crate's; this file only
//! reads the packets and builds what is hashed.
//!
//! A full OpenPGP library (`pgp`) was tried first, but it pulls in old versions of
//! `rsa`, `crypto-bigint` and `curve25519-dalek` that `cargo audit` flags.

use base64::Engine;
use rsa::{BoxedUint, Pkcs1v15Sign, PublicKey};
use sha2::{Digest, Sha256, Sha512};

const TAG_SIGNATURE: u8 = 2;
const TAG_PUBLIC_KEY: u8 = 6;
const ALGO_RSA: u8 = 1;
const ALGO_RSA_SIGN_ONLY: u8 = 3;
const HASH_SHA256: u8 = 8;
const HASH_SHA512: u8 = 10;
const SIG_BINARY: u8 = 0x00;

type Check<T> = Result<T, &'static str>;

/// An RSA public key read from an OpenPGP key block.
pub struct RsaKey(PublicKey);

/// The first packet in `bytes`: its tag, its body and what follows.
fn packet(bytes: &[u8]) -> Check<(u8, &[u8], &[u8])> {
    let first = *bytes.first().ok_or("empty")?;
    if first & 0x80 == 0 {
        return Err("not an OpenPGP packet");
    }
    let take = |range: std::ops::Range<usize>| bytes.get(range).ok_or("truncated packet");
    let (tag, len, header) = if first & 0x40 != 0 {
        // New format: one-, two- or five-octet lengths.
        let tag = first & 0x3f;
        match *take(1..2)?.first().unwrap() {
            l @ 0..=191 => (tag, l as usize, 2),
            l @ 192..=223 => (tag, ((l as usize - 192) << 8) + take(2..3)?[0] as usize + 192, 3),
            255 => (tag, u32::from_be_bytes(take(2..6)?.try_into().unwrap()) as usize, 6),
            _ => return Err("partial body lengths are not supported"),
        }
    } else {
        // Old format: the length type is in the two low bits.
        let tag = (first >> 2) & 0x0f;
        match first & 0x03 {
            0 => (tag, take(1..2)?[0] as usize, 2),
            1 => (tag, u16::from_be_bytes(take(1..3)?.try_into().unwrap()) as usize, 3),
            2 => (tag, u32::from_be_bytes(take(1..5)?.try_into().unwrap()) as usize, 5),
            _ => return Err("indeterminate lengths are not supported"),
        }
    };
    let body = take(header..header + len)?;
    Ok((tag, body, &bytes[header + len..]))
}

/// A multiprecision integer: its big-endian bytes and what follows.
fn mpi(bytes: &[u8]) -> Check<(&[u8], &[u8])> {
    let bits = u16::from_be_bytes(bytes.get(0..2).ok_or("truncated number")?.try_into().unwrap()) as usize;
    let len = bits.div_ceil(8);
    let value = bytes.get(2..2 + len).ok_or("truncated number")?;
    Ok((value, &bytes[2 + len..]))
}

/// The binary content of an ASCII-armored block: the base64 lines after the
/// headers, without the CRC line.
fn dearmor(armored: &str) -> Check<Vec<u8>> {
    let mut lines = armored.lines().map(str::trim);
    lines.find(|l| l.starts_with("-----BEGIN PGP ")).ok_or("no armor header")?;
    let body: String = lines
        .skip_while(|l| !l.is_empty() && l.contains(':'))
        .take_while(|l| !l.starts_with("-----END PGP "))
        .filter(|l| !l.is_empty() && !l.starts_with('='))
        .collect();
    base64::engine::general_purpose::STANDARD.decode(body).map_err(|_| "bad base64 in the armor")
}

/// The RSA key of an armored OpenPGP public key block (its primary key).
pub fn public_key(armored: &str) -> Check<RsaKey> {
    let bytes = dearmor(armored)?;
    let (tag, body, _) = packet(&bytes)?;
    if tag != TAG_PUBLIC_KEY {
        return Err("the block does not start with a public key");
    }
    let (version, rest) = body.split_first().ok_or("empty key")?;
    if *version != 4 {
        return Err("only version 4 keys are supported");
    }
    // Four octets of creation time, then the algorithm.
    let algo = *rest.get(4).ok_or("truncated key")?;
    if algo != ALGO_RSA && algo != ALGO_RSA_SIGN_ONLY {
        return Err("only RSA keys are supported");
    }
    let (n, rest) = mpi(&rest[5..])?;
    let (e, _) = mpi(rest)?;
    let key = PublicKey::new(BoxedUint::from_be_slice_vartime(n), BoxedUint::from_be_slice_vartime(e))
        .map_err(|_| "invalid RSA key")?;
    Ok(RsaKey(key))
}

/// Checks a detached binary signature (`.sig`) of `data`, made with `key`.
pub fn verify(key: &RsaKey, data: &[u8], signature: &[u8]) -> Check<()> {
    let (tag, body, _) = packet(signature)?;
    if tag != TAG_SIGNATURE {
        return Err("not a signature packet");
    }
    let [version, sig_type, pk_algo, hash_algo, ..] = *body else {
        return Err("truncated signature");
    };
    if version != 4 {
        return Err("only version 4 signatures are supported");
    }
    if sig_type != SIG_BINARY {
        return Err("only signatures of binary documents are supported");
    }
    if pk_algo != ALGO_RSA && pk_algo != ALGO_RSA_SIGN_ONLY {
        return Err("only RSA signatures are supported");
    }
    let hashed_len = u16::from_be_bytes(body.get(4..6).ok_or("truncated signature")?.try_into().unwrap()) as usize;
    // What the signature covers besides the data: from the version to the end of the
    // hashed subpackets, then a trailer with its length.
    let hashed_part = body.get(..6 + hashed_len).ok_or("truncated signature")?;
    let rest = &body[6 + hashed_len..];
    let unhashed_len = u16::from_be_bytes(rest.get(0..2).ok_or("truncated signature")?.try_into().unwrap()) as usize;
    let rest = rest.get(2 + unhashed_len..).ok_or("truncated signature")?;
    let left16 = rest.get(0..2).ok_or("truncated signature")?;
    let (value, _) = mpi(&rest[2..])?;

    let mut trailer = vec![0x04, 0xff];
    trailer.extend_from_slice(&(hashed_part.len() as u32).to_be_bytes());
    let (digest, scheme) = match hash_algo {
        HASH_SHA512 => (
            Sha512::new().chain_update(data).chain_update(hashed_part).chain_update(&trailer).finalize().to_vec(),
            Pkcs1v15Sign::new::<Sha512>(),
        ),
        HASH_SHA256 => (
            Sha256::new().chain_update(data).chain_update(hashed_part).chain_update(&trailer).finalize().to_vec(),
            Pkcs1v15Sign::new::<Sha256>(),
        ),
        _ => return Err("only SHA-256 and SHA-512 signatures are supported"),
    };
    // A quick check that it is the right data, before the RSA operation.
    if digest[..2] != *left16 {
        return Err("the signature does not match the data");
    }
    // The number may have lost leading zero octets: pad it to the modulus size.
    let size = rsa::traits::PublicKeyParts::size(&key.0);
    if value.len() > size {
        return Err("signature longer than the key");
    }
    let mut sig = vec![0u8; size - value.len()];
    sig.extend_from_slice(value);
    key.0.verify(scheme, &digest, &sig).map_err(|_| "the signature does not match the data")
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = include_str!("ytdlp-signing-key.asc");
    const SUMS: &[u8] = include_bytes!("../tests/fixtures/ytdlp/SHA2-256SUMS");
    const SIG: &[u8] = include_bytes!("../tests/fixtures/ytdlp/SHA2-256SUMS.sig");

    #[test]
    fn reads_the_packets_of_a_real_signature() {
        // yt-dlp's: old format, two-octet length.
        let (tag, body, rest) = packet(SIG).unwrap();
        assert_eq!(tag, TAG_SIGNATURE);
        assert_eq!(body.len() + 3, SIG.len());
        assert!(rest.is_empty());
        assert_eq!(&body[..4], &[4, SIG_BINARY, ALGO_RSA, HASH_SHA512]);
    }

    #[test]
    fn verifies_yt_dlps_signature_and_refuses_changes() {
        let key = public_key(KEY).unwrap();
        assert_eq!(rsa::traits::PublicKeyParts::size(&key.0), 512); // RSA 4096
        verify(&key, SUMS, SIG).unwrap();

        let mut data = SUMS.to_vec();
        data[10] ^= 0x01;
        assert!(verify(&key, &data, SIG).is_err());
        let mut sig = SIG.to_vec();
        let last = sig.len() - 1;
        sig[last] ^= 0x01;
        assert_eq!(verify(&key, SUMS, &sig), Err("the signature does not match the data"));
    }

    #[test]
    fn refuses_what_it_does_not_understand() {
        let key = public_key(KEY).unwrap();
        assert!(verify(&key, SUMS, b"").is_err());
        assert!(verify(&key, SUMS, b"<html>Not Found</html>").is_err());
        // Another hash algorithm (SHA-1 is 2).
        let mut sha1 = SIG.to_vec();
        sha1[3 + 3] = 2;
        assert_eq!(verify(&key, SUMS, &sha1), Err("only SHA-256 and SHA-512 signatures are supported"));
        // A text signature, not a binary one.
        let mut text = SIG.to_vec();
        text[3 + 1] = 0x01;
        assert_eq!(verify(&key, SUMS, &text), Err("only signatures of binary documents are supported"));
        assert!(public_key("not a key").is_err());
    }

    #[test]
    fn reads_new_format_lengths() {
        let one = [0xc0 | TAG_SIGNATURE, 3, 1, 2, 3, 9];
        assert_eq!(packet(&one).unwrap(), (TAG_SIGNATURE, &[1u8, 2, 3][..], &[9u8][..]));
        let mut two = vec![0xc0 | TAG_SIGNATURE, 192, 8];
        two.extend(std::iter::repeat_n(7u8, 200));
        let (_, body, rest) = packet(&two).unwrap();
        assert_eq!((body.len(), rest.len()), (200, 0));
        assert!(packet(&[0xc0 | TAG_SIGNATURE, 5, 1]).is_err());
    }
}

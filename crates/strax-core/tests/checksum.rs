//! Checksums (GOAL.md, M23): MD5, SHA-1, SHA-256 and SHA-512 against the
//! test vectors of their standards (RFC 1321, FIPS 180-4) and against
//! lengths around the block and padding boundaries, where hand-written
//! hashes usually go wrong. The expected values come from Python's
//! `hashlib`.

use strax_core::Checksum;

fn hex(kind: Checksum, bytes: &[u8]) -> String {
    kind.hex(bytes)
}

/// Bytes that differ at every position, so a mixed-up byte order shows.
fn pattern(len: usize) -> Vec<u8> {
    (0..len)
        .map(|index| ((index * 7 + 3) % 256) as u8)
        .collect()
}

#[test]
fn md5_matches_the_vectors_of_rfc_1321() {
    assert_eq!(hex(Checksum::Md5, b""), "d41d8cd98f00b204e9800998ecf8427e");
    assert_eq!(
        hex(Checksum::Md5, b"abc"),
        "900150983cd24fb0d6963f7d28e17f72"
    );
    assert_eq!(
        hex(Checksum::Md5, b"message digest"),
        "f96b697d7cb7938d525a2f31aaf161d0"
    );
    assert_eq!(
        hex(
            Checksum::Md5,
            b"12345678901234567890123456789012345678901234567890123456789012345678901234567890"
        ),
        "57edf4a22be3c955ac49da2e2107b67a"
    );
}

#[test]
fn sha1_matches_the_vectors_of_fips_180() {
    assert_eq!(
        hex(Checksum::Sha1, b""),
        "da39a3ee5e6b4b0d3255bfef95601890afd80709"
    );
    assert_eq!(
        hex(Checksum::Sha1, b"abc"),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
    assert_eq!(
        hex(
            Checksum::Sha1,
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
        ),
        "84983e441c3bd26ebaae4aa1f95129e5e54670f1"
    );
}

#[test]
fn sha256_matches_the_vectors_of_fips_180() {
    assert_eq!(
        hex(Checksum::Sha256, b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        hex(Checksum::Sha256, b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        hex(
            Checksum::Sha256,
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
        ),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn sha512_matches_the_vectors_of_fips_180() {
    assert_eq!(
        hex(Checksum::Sha512, b""),
        "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e"
    );
    assert_eq!(
        hex(Checksum::Sha512, b"abc"),
        "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
    );
    assert_eq!(
        hex(Checksum::Sha512, b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu"),
        "8e959b75dae313da8cf4f72814fc143f8f7779c6eb9f7fa17299aeadb6889018501d289e4900f7e4331b99dec4b5433ac7d329eeb6dd26545e96e55b874be909"
    );
}

#[test]
fn md5_is_right_around_the_block_boundaries() {
    let expected = [
        (55, "52c0e574e1198de5fe3f8f11440dcb1b"),
        (56, "46c9907fc908ee68b1e7b8e71286a518"),
        (63, "a62f6d59e837867693f042f5b8f5a236"),
        (64, "7160b8fb5e9e4023d549c3971fbaeead"),
        (65, "70bd662e7aefbda85a0f7244167b7897"),
        (1000, "10046f077f2082ac19676b8079f1cb1a"),
    ];
    for (len, digest) in expected {
        assert_eq!(hex(Checksum::Md5, &pattern(len)), digest, "{len} bytes");
    }
}

#[test]
fn sha1_is_right_around_the_block_boundaries() {
    let expected = [
        (55, "ddf57317ef34bfee3b6df83d359098930eb278bc"),
        (56, "a0d492bb0fc889d0eca3bc137066ab6f4f74f369"),
        (63, "c55856749bef509bdfe6bfebfc7bf4e793e82132"),
        (64, "bede92be29c3874e1b54ddc77988d606fc857a8e"),
        (65, "b05a80522b053d6dc7e0a517d0e70212c7dad11f"),
        (1000, "4231a8a50a10fa9758db8ec71fdef855b751048a"),
    ];
    for (len, digest) in expected {
        assert_eq!(hex(Checksum::Sha1, &pattern(len)), digest, "{len} bytes");
    }
}

#[test]
fn sha256_is_right_around_the_block_boundaries() {
    let expected = [
        (
            55,
            "e7313d333c272e639f790978283f9eb392e843d0f29b7016828bb1daa4aac70b",
        ),
        (
            56,
            "4324d65f3c103567f5589c710bc08f8523f929a9272e3af36fc968e52abc6c27",
        ),
        (
            63,
            "81c80242132f230c3bd41b3e63bbcff16107339549214a99614ff26664625055",
        ),
        (
            64,
            "39e3d7b6b5d075d37d053ad89b24b41bef4f3c29760c84447cab3f3be1882241",
        ),
        (
            65,
            "aacca6ff74fdbb296d165a45cecfa04e5127bc008770fbbdd48006f2d2fae95e",
        ),
        (
            1000,
            "1e9bc38cbf860b9ec31918b065f9b52476c549a782e0e7990bed8ce3868d2371",
        ),
    ];
    for (len, digest) in expected {
        assert_eq!(hex(Checksum::Sha256, &pattern(len)), digest, "{len} bytes");
    }
}

#[test]
fn sha512_is_right_around_the_block_boundaries() {
    let expected = [
        (
            111,
            "68cffa6d0d76f309c9ce0d35280939f8e25990c43b7b086ccdf709be35b07d4ddba599541ff2b1c19d34ea49aeafb9659adb7ac3c0b078bb30a22d57fc6687ef",
        ),
        (
            112,
            "d0865c524d1dddf7c23b799c413f5adcd7caefd3f66a9b49750ec81066012c25a8bcf94ddea6dc525691673097ca40e0101e897fc97218cfdb0704084e2bef4b",
        ),
        (
            119,
            "236bdd7f38a611b5014b239245c381ae5d20a96f1e5b3178227c00056b7fa8c44ef54880085d82b7e20cd65f2bfda1326696c3f94a6a5bad0cb5ce289aa46167",
        ),
        (
            127,
            "e0b6a20f1c0c88970a9340152cd5a1c1ecf3d3b8de55102741879438079473540133b812706e5dbec322c8c9523b6fc8c6d16ee626e87ad5fe3d2916afedc369",
        ),
        (
            128,
            "99b16f17aa0b969a5b8f08f367719d516e330ccd2660b6f0688ec031dbc783de50a1cd185a2568dba75070a2403d17d4741d163578515dfd2ff756ddfe4d47b1",
        ),
        (
            129,
            "a1556e29185778aa5991e34b8884c840d589f0fbb4b8ed590e51e9ac4eb03a008125000db2671f8fe7f485b59a77b518670078ecb41a54b4cd02a7f1d2ca4c6d",
        ),
        (
            1000,
            "00e36fccf193e59697a92b5ab24666ce6326d7fa16bf10832d0991ddc591112e9dfa6a636950ed9c4d67344a760654c2ff7785e1d60094d651038735b5dccabd",
        ),
    ];
    for (len, digest) in expected {
        assert_eq!(hex(Checksum::Sha512, &pattern(len)), digest, "{len} bytes");
    }
}

#[test]
fn a_million_letters_hash_like_the_standards_say() {
    let million = vec![b'a'; 1_000_000];
    assert_eq!(
        hex(Checksum::Md5, &million),
        "7707d6ae4e027c70eea2a935c2296f21"
    );
    assert_eq!(
        hex(Checksum::Sha1, &million),
        "34aa973cd4c4daa4f61eeb2bdbad27316534016f"
    );
    assert_eq!(
        hex(Checksum::Sha256, &million),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
    assert_eq!(
        hex(Checksum::Sha512, &million),
        "e718483d0ce769644e2e42c7bc15b4638e1f98b13b2044285632a803afa973ebde0ff244877ea60a4cb0432ce577c31beb009c5c2c49aa2e4eadb217ad8cc09b"
    );
}

#[test]
fn each_checksum_has_its_usual_name() {
    let names: Vec<&str> = Checksum::ALL.iter().map(|kind| kind.name()).collect();
    assert_eq!(names, ["MD5", "SHA-1", "SHA-256", "SHA-512"]);
}

use crate::prelude::*;

// RESERVED KEY KINDS: ML-DSA (post-quantum), NOT YET SUPPORTED BY SARGON
//
// The following values are reserved for ML-DSA (FIPS 204) transaction signing keys. They follow the
// same convention as the key kinds of `CAP26KeyKind` (the value is the ASCII sum of the name) and are
// already used by the Radix Babylon Ledger app (v0.9.0, ML-DSA-44 support, pending merge in
// https://github.com/radixdlt/babylon-ledger-app):
//
//   1552 = ASCII sum of "ML_DSA_44_TX_SIGNING"  (ML-DSA-44 transaction signing)
//   1555 = ASCII sum of "ML_DSA_65_TX_SIGNING"  (ML-DSA-65 transaction signing, reserved)
//
// Path: m/44'/1022'/<network>'/<entity>'/1552'/<index>' (entity 525' account or 618' identity).
//
// Do NOT add them to `CAP26KeyKind` until Sargon supports ML-DSA keys. On an ML-DSA path the SLIP-10
// Ed25519 private key is the ML-DSA key generation seed (xi), so an ML-DSA path must never be used to
// derive an Ed25519 or Secp256k1 key or address: exposing that Ed25519 public key would expose xi to a
// quantum attacker. Details: doc/ML_DSA_44.md in the Ledger app repository.

#[derive(
    Serialize_repr,
    Deserialize_repr,
    FromRepr,
    Clone,
    Copy,
    Debug,
    PartialEq,
    EnumAsInner,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    derive_more::Display,
)]
#[repr(u32)]
pub enum CAP26KeyKind {
    /// For a key to be used for signing transactions.
    /// The value is the ascii sum of `"TRANSACTION_SIGNING"`
    TransactionSigning = 1460,

    /// For a key to be used for signing authentication..
    /// The value is the ascii sum of `"AUTHENTICATION_SIGNING"`
    AuthenticationSigning = 1678,

    /// For a key to be used for encrypting messages.
    /// The value is the ascii sum of `"MESSAGE_ENCRYPTION"`
    MessageEncryption = 1391,
}

impl HasSampleValues for CAP26KeyKind {
    fn sample() -> Self {
        Self::TransactionSigning
    }
    fn sample_other() -> Self {
        Self::AuthenticationSigning
    }
}

impl CAP26KeyKind {
    /// The raw representation of this key kind, a `u32`.
    pub fn discriminant(&self) -> u32 {
        *self as u32
    }
}

impl TryFrom<U31> for CAP26KeyKind {
    type Error = CommonError;
    fn try_from(value: U31) -> Result<Self> {
        let repr = u32::from(value);
        Self::from_repr(repr)
            .ok_or(CommonError::InvalidKeyKind { bad_value: repr })
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn discriminant() {
        assert_eq!(CAP26KeyKind::TransactionSigning.discriminant(), 1460);
        assert_eq!(CAP26KeyKind::AuthenticationSigning.discriminant(), 1678);
        assert_eq!(CAP26KeyKind::AuthenticationSigning.discriminant(), 1678);
    }

    #[test]
    fn display() {
        assert_eq!(
            format!("{}", CAP26KeyKind::TransactionSigning),
            "TransactionSigning"
        );
        assert_eq!(
            format!("{}", CAP26KeyKind::AuthenticationSigning),
            "AuthenticationSigning"
        );
        assert_eq!(
            format!("{}", CAP26KeyKind::MessageEncryption),
            "MessageEncryption"
        );
    }

    #[test]
    fn debug() {
        assert_eq!(
            format!("{:?}", CAP26KeyKind::TransactionSigning),
            "TransactionSigning"
        );
        assert_eq!(
            format!("{:?}", CAP26KeyKind::AuthenticationSigning),
            "AuthenticationSigning"
        );
        assert_eq!(
            format!("{:?}", CAP26KeyKind::MessageEncryption),
            "MessageEncryption"
        );
    }

    #[test]
    fn json_roundtrip() {
        assert_json_value_eq_after_roundtrip(
            &CAP26KeyKind::TransactionSigning,
            json!(1460),
        );
        assert_json_roundtrip(&CAP26KeyKind::TransactionSigning);
    }
}

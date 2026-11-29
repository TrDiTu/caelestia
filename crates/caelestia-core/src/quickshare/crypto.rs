//! Pure-Rust UKEY2 P-256 ECDH + HKDF-SHA256 + AES-256-GCM + HMAC-SHA256 with `zeroize`.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use p256::PublicKey;
use p256::ecdh::EphemeralSecret;
use p256::elliptic_curve::Generate;
use p256::elliptic_curve::sec1::ToSec1Point;
use rand::RngCore;
use sha2::{Digest, Sha256};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::CoreError;

/// Zeroized symmetric session keys + 4-digit pairing PIN derived from UKEY2 ECDH.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct Ukey2Keys {
    encrypt_key: [u8; 32],
    decrypt_key: [u8; 32],
    #[zeroize(skip)]
    pin_code: String,
}

impl Ukey2Keys {
    #[must_use]
    pub fn pin_code(&self) -> &str {
        &self.pin_code
    }

    /// Encrypts `plaintext` with AES-256-GCM using a fresh 96-bit `OsRng` nonce (`nonce || ciphertext`).
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, CoreError> {
        let cipher = Aes256Gcm::new_from_slice(&self.encrypt_key)
            .map_err(|e| CoreError::Crypto(format!("aes-gcm init failed: {e}")))?;
        let mut nonce_bytes = [0u8; 12];
        rand::rng().fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from(nonce_bytes);
        let ciphertext = cipher
            .encrypt(&nonce, plaintext)
            .map_err(|e| CoreError::Crypto(format!("aes-gcm encrypt failed: {e}")))?;

        let mut out = Vec::with_capacity(12 + ciphertext.len());
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&ciphertext);
        Ok(out)
    }

    /// Decrypts a `nonce (12B) || ciphertext` frame using AES-256-GCM.
    pub fn decrypt(&self, frame: &[u8]) -> Result<Vec<u8>, CoreError> {
        if frame.len() < 12 {
            return Err(CoreError::Crypto("encrypted frame too short".into()));
        }
        let (nonce_slice, ciphertext) = frame.split_at(12);
        let nonce_bytes: [u8; 12] = nonce_slice
            .try_into()
            .map_err(|_| CoreError::Crypto("invalid nonce length".into()))?;
        let cipher = Aes256Gcm::new_from_slice(&self.decrypt_key)
            .map_err(|e| CoreError::Crypto(format!("aes-gcm init failed: {e}")))?;
        let nonce = Nonce::from(nonce_bytes);
        cipher
            .decrypt(&nonce, ciphertext)
            .map_err(|e| CoreError::Crypto(format!("aes-gcm decrypt failed: {e}")))
    }
}

/// Ephemeral P-256 ECDH state for one side of a UKEY2 handshake.
pub struct Ukey2Session {
    secret: EphemeralSecret,
    public_sec1: Vec<u8>,
}

impl Ukey2Session {
    /// Generates a fresh P-256 ephemeral keypair using OS entropy.
    #[must_use]
    pub fn new() -> Self {
        let secret = EphemeralSecret::generate();
        let public = secret.public_key();
        let public_sec1 = public.to_sec1_point(false).as_bytes().to_vec();
        Self {
            secret,
            public_sec1,
        }
    }

    #[must_use]
    pub fn public_key_sec1(&self) -> &[u8] {
        &self.public_sec1
    }

    /// Completes ECDH with the peer's SEC1 public key and derives directional AES-256-GCM keys + 4-digit PIN.
    pub fn derive_keys(
        self,
        peer_public_sec1: &[u8],
        is_initiator: bool,
    ) -> Result<Ukey2Keys, CoreError> {
        let peer_pk = PublicKey::from_sec1_bytes(peer_public_sec1)
            .map_err(|e| CoreError::Crypto(format!("invalid peer P-256 key: {e}")))?;
        let shared = self.secret.diffie_hellman(&peer_pk);
        let shared_bytes = Zeroizing::new(shared.raw_secret_bytes().to_vec());

        let mut transcript_hash = Sha256::new();
        if is_initiator {
            transcript_hash.update(&self.public_sec1);
            transcript_hash.update(peer_public_sec1);
        } else {
            transcript_hash.update(peer_public_sec1);
            transcript_hash.update(&self.public_sec1);
        }
        let salt = transcript_hash.finalize();

        let hk = Hkdf::<Sha256>::new(Some(&salt), &shared_bytes);
        let mut okm = Zeroizing::new([0u8; 68]);
        hk.expand(b"caelestia-ukey2-v1", &mut *okm)
            .map_err(|e| CoreError::Crypto(format!("hkdf expand failed: {e}")))?;

        let mut k_init = Zeroizing::new([0u8; 32]);
        let mut k_resp = Zeroizing::new([0u8; 32]);
        k_init.copy_from_slice(&okm[0..32]);
        k_resp.copy_from_slice(&okm[32..64]);

        let raw_pin = u32::from_be_bytes([okm[64], okm[65], okm[66], okm[67]]) % 10_000;
        let pin_code = format!("{raw_pin:04}");

        let (encrypt_key, decrypt_key) = if is_initiator {
            (*k_init, *k_resp)
        } else {
            (*k_resp, *k_init)
        };

        Ok(Ukey2Keys {
            encrypt_key,
            decrypt_key,
            pin_code,
        })
    }
}

impl Default for Ukey2Session {
    fn default() -> Self {
        Self::new()
    }
}

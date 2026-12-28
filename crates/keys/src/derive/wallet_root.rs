//! `WalletRoot`: the root orbinum-wallet keeps encrypted in its keystore, and what it
//! derives.
//!
//! `spending_key`: a digest, 12 field elements, each from 8 bytes reduced mod p, a
//! bias below 2^-32.
//!
//! `kem_key`: the account's X-Wing decapsulation key.
//!
//! `spending_key_at`, `kem_key_at`, `view_key_at`, `nullifier_key_at`: the same keys
//! for the account's `address`-th address, its own owner and X-Wing key so no two
//! addresses of an account are linkable, and every note to any of them is the account's
//! to spend. Address 0 is the account's main address, derived exactly as
//! `spending_key`, `kem_key`, `view_key` and `nullifier_key` derive it (no address in
//! the hash); address `i > 0` adds `i` after the account. Wallets use address 0.
//!
//! `signing_key`: the account's ML-DSA-44 key, the one that signs its extrinsics and
//! that a classical account binds to move to post-quantum signatures.
//!
//! `encapsulation_seed`: randomness for the sender's `counter`-th encapsulation
//! to `recipient`. Deterministic, so the sender can rebuild its outgoing channels
//! from the mnemonic. Binding the recipient key means a repeated counter never
//! reuses an ephemeral key across recipients, which would link handshakes.
//!
//! `self_channel_seed`: the seed of the account's own memo channel (shields,
//! change), so the wallet finds its own notes from the mnemonic alone.
//!
//! `outgoing_secret`: the secret of the account's `index`-th handshake, from which
//! the sender later recognises it and recovers the channel it opened. The memo's
//! recovery key also binds the handshake's X-Wing ciphertext, so an index repeated for
//! another recipient reuses no key; only the outgoing tag repeats, linking the two.
//!
//! `self_channel_seed`, `outgoing_secret` and `encapsulation_seed` return their bytes
//! in `Zeroizing`, wiped when the caller drops them. The `Digest` keys are `Copy` field
//! elements and are not wiped.
//!
//! `bound_blinding`: the blinding of the account's `index`-th bound output, the note
//! the chain mints for an action (private staking's shares, an exit's ORB). The chain
//! stores no memo for it, so the wallet recognises it from the mnemonic alone: its
//! `hidden = C(owner, bound_blinding(i))` for the next indexes. Reduced as
//! `spending_key` is.
//!
//! `view_key`: `C(tag(VIEW), spending_key)`, the key a watch-only wallet holds. It
//! derives the account's call accounts (`orbinum_primitives::call`), indexed by
//! the bound output each private call reserves so a restore finds them in the same
//! window, and it cannot spend: the call AIR derives it from the spending key.
//!
//! `nullifier_key`: `C(tag(NK), spending_key)`, from which the nullifiers of the
//! account's notes derive (`orbinum_primitives::note::nullifier`). With it a wallet or
//! an auditor the holder chooses sees which notes are spent, and cannot spend them:
//! the spend AIRs derive it from the spending key.

use alloc::vec::Vec;
use orbinum_primitives::{call, note, Digest, Hasher, DIGEST_ELEMS, F};
use p3_field::PrimeCharacteristicRing;
use shake::{ExtendableOutput, Shake256, Update, XofReader};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use super::labels;
use crate::{signing, xwing};

const MODULUS: u64 = 0x7f00_0001;
const _: () = assert!(MODULUS == (1 << 31) - (1 << 24) + 1);

fn address_parts<'a>(account: &'a [u8; 4], index: &'a [u8; 4], address: u32) -> Vec<&'a [u8]> {
    if address == 0 {
        alloc::vec![account.as_slice()]
    } else {
        alloc::vec![account.as_slice(), index.as_slice()]
    }
}

#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct WalletRoot([u8; 32]);

impl WalletRoot {
    pub fn from_bytes(root: [u8; 32]) -> Self {
        Self(root)
    }

    fn sub(&self, label: &[u8], parts: &[&[u8]], out: &mut [u8]) {
        let mut xof = Shake256::default();
        xof.update(&[label.len() as u8]);
        xof.update(label);
        xof.update(&self.0);
        for p in parts {
            xof.update(p);
        }
        xof.finalize_xof().read(out);
    }

    fn field_digest(&self, label: &[u8], parts: &[&[u8]]) -> Digest {
        let mut buf = [0u8; 8 * DIGEST_ELEMS];
        self.sub(label, parts, &mut buf);
        let digest = core::array::from_fn(|i| {
            let w = u64::from_le_bytes(buf[8 * i..8 * i + 8].try_into().unwrap());
            F::from_u32((w % MODULUS) as u32)
        });
        buf.zeroize();
        digest
    }

    pub fn spending_key(&self, account: u32) -> Digest {
        self.spending_key_at(account, 0)
    }

    pub fn spending_key_at(&self, account: u32, address: u32) -> Digest {
        self.field_digest(
            labels::SPEND,
            &address_parts(&account.to_le_bytes(), &address.to_le_bytes(), address),
        )
    }

    pub fn bound_blinding(&self, account: u32, index: u64) -> Digest {
        self.field_digest(
            labels::BOUND_OUTPUT,
            &[&account.to_le_bytes(), &index.to_le_bytes()],
        )
    }

    pub fn view_key(&self, account: u32) -> Digest {
        self.view_key_at(account, 0)
    }

    pub fn view_key_at(&self, account: u32, address: u32) -> Digest {
        call::view_key(&Hasher::new(), &self.spending_key_at(account, address))
    }

    pub fn nullifier_key(&self, account: u32) -> Digest {
        self.nullifier_key_at(account, 0)
    }

    pub fn nullifier_key_at(&self, account: u32, address: u32) -> Digest {
        note::nullifier_key(&Hasher::new(), &self.spending_key_at(account, address))
    }

    pub fn kem_key(&self, account: u32) -> xwing::SecretKey {
        self.kem_key_at(account, 0)
    }

    pub fn kem_key_at(&self, account: u32, address: u32) -> xwing::SecretKey {
        let mut seed = [0u8; 32];
        self.sub(
            labels::KEM,
            &address_parts(&account.to_le_bytes(), &address.to_le_bytes(), address),
            &mut seed,
        );
        let sk = xwing::SecretKey::from_seed(seed);
        seed.zeroize();
        sk
    }

    pub fn signing_key(&self, account: u32) -> signing::SecretKey {
        let mut seed = [0u8; signing::SEED_BYTES];
        self.sub(
            labels::ACCOUNT_SIGNING,
            &[&account.to_le_bytes()],
            &mut seed,
        );
        let sk = signing::SecretKey::from_seed(seed);
        seed.zeroize();
        sk
    }

    pub fn self_channel_seed(&self, account: u32) -> Zeroizing<[u8; 32]> {
        let mut out = Zeroizing::new([0u8; 32]);
        self.sub(
            labels::SELF_CHANNEL,
            &[&account.to_le_bytes()],
            out.as_mut_slice(),
        );
        out
    }

    pub fn outgoing_secret(&self, account: u32, index: u64) -> Zeroizing<[u8; 32]> {
        let mut out = Zeroizing::new([0u8; 32]);
        self.sub(
            labels::OUTGOING,
            &[&account.to_le_bytes(), &index.to_le_bytes()],
            out.as_mut_slice(),
        );
        out
    }

    pub fn encapsulation_seed(
        &self,
        account: u32,
        counter: u64,
        recipient: &xwing::PublicKey1216,
    ) -> Zeroizing<[u8; xwing::ENCAPSULATION_SEED_BYTES]> {
        let mut out = Zeroizing::new([0u8; xwing::ENCAPSULATION_SEED_BYTES]);
        self.sub(
            labels::ENCAPSULATION,
            &[
                &account.to_le_bytes(),
                &counter.to_le_bytes(),
                recipient.as_bytes(),
            ],
            out.as_mut_slice(),
        );
        out
    }
}

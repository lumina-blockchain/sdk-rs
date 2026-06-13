use lumina_crypto::KeyPair;
use lumina_primitives::Address;
use lumina_primitives::transaction::{Transaction, SignedTransaction};

pub struct Wallet {
    keypair: KeyPair,
    address: Address,
}

impl Wallet {
    /// Membuat wallet baru secara acak menggunakan OS entropy.
    pub fn new_random() -> Self {
        let keypair = KeyPair::generate();
        let pubkey = keypair.public_key_bytes();
        let address = Address::from_public_key(&pubkey);
        Self { keypair, address }
    }

    /// Membuat wallet baru dari mnemonic acak pada index derivasi 0.
    pub fn new_random_with_mnemonic() -> Result<(Self, String), Box<dyn std::error::Error>> {
        let (keypair, mnemonic) = KeyPair::generate_with_mnemonic()?;
        let pubkey = keypair.public_key_bytes();
        let address = Address::from_public_key(&pubkey);
        Ok((Self { keypair, address }, mnemonic))
    }

    /// Memulihkan wallet dari 12/24 kata sandi Mnemonic (BIP-39/SLIP-0010).
    pub fn from_mnemonic(mnemonic: &str, index: u32) -> Result<Self, Box<dyn std::error::Error>> {
        let keypair = KeyPair::from_mnemonic(mnemonic, index)?;
        let pubkey = keypair.public_key_bytes();
        let address = Address::from_public_key(&pubkey);
        Ok(Self { keypair, address })
    }

    /// Memulihkan wallet dari private key mentah (32 bytes).
    pub fn from_secret_bytes(bytes: &[u8]) -> Result<Self, Box<dyn std::error::Error>> {
        let keypair = KeyPair::from_ed25519_bytes(bytes)?;
        let pubkey = keypair.public_key_bytes();
        let address = Address::from_public_key(&pubkey);
        Ok(Self { keypair, address })
    }

    /// Mengambil alamat bech32 wallet ini.
    pub fn address(&self) -> Address {
        self.address
    }

    /// Mengambil public key wallet dalam format bytes.
    pub fn public_key_bytes(&self) -> [u8; 32] {
        self.keypair.public_key_bytes()
    }

    /// Mengambil secret key (private key) wallet dalam format bytes (32 bytes).
    pub fn secret_bytes(&self) -> [u8; 32] {
        self.keypair.secret_bytes()
    }

    /// Menandatangani transaksi sebagai pengirim (sender).
    pub fn sign_transaction(&self, tx: Transaction) -> SignedTransaction {
        let hash = tx.hash();
        let signature = self.keypair.sign(hash.as_bytes());
        let pubkey = self.keypair.public_key_bytes();

        SignedTransaction {
            transaction: tx,
            signature,
            pubkey,
            fee_payer_signature: None,
            fee_payer_pubkey: None,
        }
    }

    /// Menandatangani transaksi sebagai sponsor biaya (fee payer).
    pub fn sign_as_fee_payer(&self, mut signed_tx: SignedTransaction) -> SignedTransaction {
        let hash = signed_tx.transaction.hash();
        let signature = self.keypair.sign(hash.as_bytes());
        let pubkey = self.keypair.public_key_bytes();

        signed_tx.fee_payer_signature = Some(signature);
        signed_tx.fee_payer_pubkey = Some(pubkey);
        signed_tx
    }
}

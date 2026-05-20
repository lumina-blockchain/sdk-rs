use lumina_primitives::Address;
use lumina_primitives::transaction::Transaction;

pub struct TxBuilder {
    from: Address,
    to: Address,
    value: u128,
    nonce: u64,
    data: Vec<u8>,
    fee: u128,
    fee_payer: Option<Address>,
}

impl TxBuilder {
    /// Membuat builder transaksi baru dengan parameter minimal yang diwajibkan.
    pub fn new(from: Address, to: Address, value: u128) -> Self {
        Self {
            from,
            to,
            value,
            nonce: 0,
            data: Vec::new(),
            fee: 0,
            fee_payer: None,
        }
    }

    /// Menetapkan nilai nonce.
    pub fn nonce(mut self, nonce: u64) -> Self {
        self.nonce = nonce;
        self
    }

    /// Menetapkan payload data (misalnya untuk interaksi smart contract).
    pub fn data(mut self, data: Vec<u8>) -> Self {
        self.data = data;
        self
    }

    /// Menetapkan prioritas biaya (gas fee) transaksi.
    pub fn fee(mut self, fee: u128) -> Self {
        self.fee = fee;
        self
    }

    /// Menetapkan sponsor pembayar biaya transaksi (fee payer).
    pub fn fee_payer(mut self, fee_payer: Address) -> Self {
        self.fee_payer = Some(fee_payer);
        self
    }

    /// Membangun transaksi mentah.
    pub fn build(self) -> Transaction {
        Transaction {
            from: self.from,
            to: self.to,
            value: self.value,
            nonce: self.nonce,
            data: self.data,
            fee: self.fee,
            fee_payer: self.fee_payer,
        }
    }
}

use lumina_std::client::LuminaClient;
use lumina_std::wallet::Wallet;
use lumina_std::transaction::TxBuilder;
use lumina_primitives::Address;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== LUMINA RUST SDK DEMO ===");

    // 1. Inisialisasi client yang terhubung ke node lokal
    let rpc_url = "http://127.0.0.1:9098";
    println!("🔌 Menghubungkan ke Lumina Node di: {}", rpc_url);
    
    // Kita gunakan API Key kosong untuk pengujian lokal (auth bypassed secara default jika node tidak memasang --api-key)
    let client = LuminaClient::new(rpc_url, None)?;

    // 2. Cek tinggi blok terbaru
    match client.get_latest_block_height().await {
        Ok(height) => println!("📦 Tinggi Blok Terbaru: #{}", height),
        Err(e) => {
            println!("❌ Gagal terhubung ke node. Apakah node lokal sudah dijalankan?");
            println!("   Silakan jalankan node di terminal terpisah dengan perintah:");
            println!("   cargo run -p lumina-node --bin lumina-node");
            return Err(e);
        }
    }

    // 3. Memulihkan Wallet Genesis Sultan (yang memiliki koin banyak dari genesis.json)
    let secret_hex = "fdc94d54460e2b7e548f294bb58e4d525b5a67cd95ed7de2be477a9379db2630";
    let secret_bytes = hex::decode(secret_hex)?;
    let wallet = Wallet::from_secret_bytes(&secret_bytes)?;
    
    println!("🔑 Wallet Alamat: {}", wallet.address());
    println!("💳 Public Key: {}", hex::encode(wallet.public_key_bytes()));

    // 4. Ambil saldo akun
    let balance = client.get_balance(&wallet.address()).await?;
    println!("💰 Saldo saat ini: {} Lumlets", balance);

    // 5. Ambil nonce saat ini untuk akun ini
    let nonce = client.get_nonce(&wallet.address()).await?;
    println!("🔢 Nonce akun saat ini: {}", nonce);

    // 6. Buat transaksi pengiriman koin (transfer) ke alamat lain
    let receiver = Address::from_bytes([9u8; 20]);
    println!("📤 Membuat transaksi transfer ke: {}", receiver);
    
    // Kirim 500 Lumlets, fee dinamis atau manual (misalnya 10000000000000 Lumlets)
    let tx = TxBuilder::new(wallet.address(), receiver, 500)
        .nonce(nonce)
        .fee(20_000_000_000_000) // Sesuai requirement minimum fee
        .build();

    // 7. Tanda tangani transaksi secara lokal di SDK
    let signed_tx = wallet.sign_transaction(tx);
    println!("✍️  Transaksi berhasil ditandatangani secara lokal!");
    println!("🔍 Hash Transaksi: {}", signed_tx.transaction.hash());

    // 8. Kirim ke node
    println!("📡 Mengirim transaksi ke mempool node...");
    match client.send_transaction(signed_tx).await {
        Ok(tx_hash) => {
            println!("✅ Transaksi Berhasil Dikirim!");
            println!("   Tx Hash: {}", tx_hash);
        }
        Err(e) => {
            println!("❌ Transaksi gagal dikirim: {:?}", e);
        }
    }

    Ok(())
}

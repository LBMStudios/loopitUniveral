/// Cifrado AES-256-GCM para el PAN de tarjetas.
/// La clave está embebida en el binario (cifrado a nivel de aplicación):
/// protege el campo de inspección directa del archivo SQLite.
use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    Aes256Gcm, Key, Nonce,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

// 32 bytes exactos para AES-256
const APP_CIPHER_KEY: &[u8; 32] = b"LoopIT2024-AES256-SecureKey!!!!x";

/// Cifra el PAN y devuelve base64(nonce[12] || ciphertext).
pub fn encrypt_pan(pan: &str) -> Result<String, String> {
    let key = Key::<Aes256Gcm>::from_slice(APP_CIPHER_KEY);
    let cipher = Aes256Gcm::new(key);
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ciphertext = cipher
        .encrypt(&nonce, pan.as_bytes())
        .map_err(|e| format!("Error al cifrar: {e}"))?;
    let mut out = nonce.to_vec();
    out.extend_from_slice(&ciphertext);
    Ok(B64.encode(&out))
}

/// Descifra un valor producido por `encrypt_pan`.
pub fn decrypt_pan(enc: &str) -> Result<String, String> {
    let data = B64
        .decode(enc)
        .map_err(|e| format!("Base64 inválido: {e}"))?;
    if data.len() < 12 {
        return Err("Dato cifrado inválido (muy corto)".into());
    }
    let (nonce_bytes, ciphertext) = data.split_at(12);
    let key = Key::<Aes256Gcm>::from_slice(APP_CIPHER_KEY);
    let cipher = Aes256Gcm::new(key);
    let nonce = Nonce::from_slice(nonce_bytes);
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| format!("Error al descifrar: {e}"))?;
    String::from_utf8(plaintext).map_err(|e| format!("UTF-8 inválido: {e}"))
}

/// Calcula HMAC-SHA256 del PAN usando APP_CIPHER_KEY como secreto.
/// Devuelve un hex string de 64 caracteres (256 bits).
/// Se usa exclusivamente para detectar duplicados y como constraint UNIQUE en DB.
/// NO es reversible — no expone el PAN ni los últimos 4 dígitos.
pub fn hash_pan(pan: &str) -> String {
    // Desambiguar: Mac::new_from_slice vs KeyInit::new_from_slice
    let mut mac = <HmacSha256 as Mac>::new_from_slice(APP_CIPHER_KEY)
        .expect("HMAC acepta clave de cualquier tamaño");
    mac.update(pan.as_bytes());
    let bytes = mac.finalize().into_bytes();
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

/// Extrae los últimos 4 dígitos de un PAN de 16 dígitos.
pub fn ultimos4(pan: &str) -> &str {
    &pan[pan.len().saturating_sub(4)..]
}

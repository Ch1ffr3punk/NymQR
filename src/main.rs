use anyhow::{anyhow, Context, Result};
use clap::Parser;
use image::ImageFormat;
use qirust::helper::{generate_frameqr_buffer, FrameStyle};
use qirust::qrcode::{EncodeTextOptions, QrCode, QrCodeEcc, Version};
use std::path::PathBuf;

const BASE58_ALPHABET: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

#[derive(Parser, Debug)]
#[command(author, version, about = "Nym QR-Code (c) 2026 Ch1ffr3punk")]
struct Cli {
    #[arg(short, long)]
    data: String,

    #[arg(short, long)]
    logo: PathBuf,

    #[arg(short, long)]
    output: PathBuf,

    #[arg(short = 'm', long, value_parser = ["community", "team"])]
    mode: String,

    #[arg(short, long, default_value = "H")]
    ecc: String,

    #[arg(short, long, default_value = "6")]
    scale: u32,

    #[arg(long, default_value = "5")]
    outer_frame: u32,

    #[arg(long, default_value = "5")]
    inner_frame: u32,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if !is_valid_nym_address(&cli.data) && !is_valid_nym_wallet_address(&cli.data) {
        anyhow::bail!(
            "Invalid Nym address or Nym wallet address format: {}",
            cli.data
        );
    }

    let ecc = match cli.ecc.to_uppercase().as_str() {
        "L" => QrCodeEcc::Low,
        "M" => QrCodeEcc::Medium,
        "Q" => QrCodeEcc::Quartile,
        "H" => QrCodeEcc::High,
        _ => anyhow::bail!("Invalid ECC-Level: {}", cli.ecc),
    };

    let fg_rgb = match cli.mode.as_str() {
        "community" => [122, 110, 243],
        "team" => [7, 255, 148],
        _ => anyhow::bail!("Invalid mode: {}", cli.mode),
    };

    let mut outbuffer = vec![0u8; Version::MAX.buffer_len()];
    let mut tempbuffer = vec![0u8; Version::MAX.buffer_len()];

    let qr = QrCode::encode_text(
        &cli.data,
        &mut tempbuffer,
        &mut outbuffer,
        EncodeTextOptions {
            ecl: ecc,
            minversion: Version::MIN,
            maxversion: Version::MAX,
            mask: None,
            boostecl: true,
        },
    )
    .map_err(|e| anyhow!("Error while encoding: {:?}", e))?;

    generate_png(&cli, qr, fg_rgb)?;

    println!("Nym QR-Code generated: {}", cli.output.display());
    Ok(())
}

fn generate_png(cli: &Cli, qr: QrCode<'_>, fg_rgb: [u8; 3]) -> Result<()> {
    let logo_path = cli.logo.to_str().context("Logo path invalid")?;
    let img = generate_frameqr_buffer(
        qr,
        logo_path,
        Some(cli.scale),
        Some(fg_rgb),
        Some(cli.outer_frame),
        Some(cli.inner_frame),
        Some(FrameStyle::Rounded),
    );

    let format = match cli.output.extension().and_then(|ext| ext.to_str()) {
        Some("png") => ImageFormat::Png,
        _ => ImageFormat::Png,
    };

    img.save_with_format(&cli.output, format)
        .with_context(|| "Error saving png file")?;
    Ok(())
}

fn is_valid_nym_address(address: &str) -> bool {
    let parts: Vec<&str> = address.split('@').collect();
    if parts.len() != 2 {
        return false;
    }

    let client_part = parts[0];
    let gateway_part = parts[1];

    let client_subparts: Vec<&str> = client_part.split('.').collect();
    if client_subparts.len() != 2 {
        return false;
    }

    let identity_key = client_subparts[0];
    let encryption_key = client_subparts[1];

    is_valid_base58_ed25519_key(identity_key)
        && is_valid_base58_ed25519_key(encryption_key)
        && is_valid_base58_ed25519_key(gateway_part)
}

fn is_valid_base58_ed25519_key(key: &str) -> bool {
    if !key.chars().all(|c| BASE58_ALPHABET.contains(&(c as u8))) {
        return false;
    }

    match bs58::decode(key).into_vec() {
        Ok(bytes) => bytes.len() == 32,
        Err(_) => false,
    }
}

fn is_valid_nym_wallet_address(address: &str) -> bool {
    address.starts_with("n1")
        && address.len() == 40
        && (bech32::decode(address).map_or(false, |(hrp, _)| hrp.as_str() == "n1")
            || address.chars().all(|c| c.is_ascii_alphanumeric()))
}

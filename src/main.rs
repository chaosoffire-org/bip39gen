use anyhow::Result;
use bip39gen::{EntropySources, HybridSources, MnemonicGenerator, MnemonicOutput, WordCount};
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "bip39gen",
    version,
    about = "Minimal BIP39 generator: raw entropy, OS random, Argon2id passphrase, and hybrid modes",
    long_about = "random: 12/24 words directly from OS entropy.\n\
                  from-hex / from-base64: exactly 16 bytes (12 words) or 32 bytes (24 words) used directly as BIP39 entropy; no KDF.\n\
                  from-passphrase: Argon2id(passphrase, salt=SHA-256(passphrase)) -> 16/32 bytes of BIP39 entropy.\n\
                  hybrid: concatenate the selected sources in the order random,hex,base64,passphrase, then Argon2id(input, salt=SHA-256(input)).\n\
                  Argon2id parameters are fixed: m=64 MiB, t=3, p=1.\n\
                  Argon2id modes are non-standard and only for advanced/testing use."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Generate 12 or 24 words directly from OS entropy.
    Random {
        /// 12 or 24 words.
        #[arg(long, default_value_t = WordCount::Twelve)]
        words: WordCount,
    },
    /// Use exactly 16 bytes (12 words) or 32 bytes (24 words) of hex as BIP39 entropy.
    FromHex {
        /// Hex-encoded entropy; must decode to 16 or 32 bytes.
        hex: String,
    },
    /// Use exactly 16 bytes (12 words) or 32 bytes (24 words) of base64 as BIP39 entropy.
    FromBase64 {
        /// Base64 entropy; must decode to 16 or 32 bytes. Standard/URL-safe, padded/unpadded accepted.
        base64: String,
    },
    /// Argon2id from a passphrase; salt = SHA-256(passphrase).
    FromPassphrase {
        /// Passphrase bytes (UTF-8).
        passphrase: String,
        /// 12 or 24 words.
        #[arg(long, default_value_t = WordCount::Twelve)]
        words: WordCount,
        /// Print input_hex and salt_hex to stderr for reproducibility.
        #[arg(long)]
        show_input: bool,
    },
    /// Argon2id over a concatenation of optional sources; salt = SHA-256(input).
    Hybrid {
        /// Include 32 bytes from the OS RNG.
        #[arg(long)]
        random: bool,
        /// Hex source bytes; repeatable.
        #[arg(long, value_name = "HEX", action = clap::ArgAction::Append)]
        hex: Vec<String>,
        /// Base64 source bytes; repeatable.
        #[arg(long, value_name = "BASE64", action = clap::ArgAction::Append)]
        base64: Vec<String>,
        /// UTF-8 passphrase source; repeatable.
        #[arg(long, value_name = "TEXT", action = clap::ArgAction::Append)]
        passphrase: Vec<String>,
        /// 12 or 24 words.
        #[arg(long, default_value_t = WordCount::Twelve)]
        words: WordCount,
        /// Print input_hex and salt_hex to stderr for reproducibility.
        #[arg(long)]
        show_input: bool,
    },
}

fn print_trace(generated: &MnemonicOutput) {
    if let Some(trace) = &generated.trace {
        eprintln!("input_hex: {}", trace.input_hex);
        if let Some(salt) = &trace.salt_hex {
            eprintln!("salt_hex: {salt}");
        }
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let generator = MnemonicGenerator::system();

    let generated = match cli.command {
        Command::Random { words } => generator.random(words)?,
        Command::FromHex { hex } => {
            eprintln!(
                "warning: raw entropy mode. Only choose this if you know exactly what you are doing: the bytes are used directly as BIP39 entropy, with no KDF."
            );
            generator.from_hex(&hex)?
        }
        Command::FromBase64 { base64 } => {
            eprintln!(
                "warning: raw entropy mode. Only choose this if you know exactly what you are doing: the bytes are used directly as BIP39 entropy, with no KDF."
            );
            generator.from_base64(&base64)?
        }
        Command::FromPassphrase {
            passphrase,
            words,
            show_input,
        } => {
            let generated = generator.from_passphrase(&passphrase, words)?;
            if show_input {
                print_trace(&generated);
            }
            eprintln!(
                "warning: non-standard Argon2id brainwallet mode. A weak passphrase remains weak; salt=SHA-256(passphrase). Standard wallets cannot recover this without the same tool and parameters."
            );
            generated
        }
        Command::Hybrid {
            random,
            hex,
            base64,
            passphrase,
            words,
            show_input,
        } => {
            let sources = HybridSources {
                random,
                extra: EntropySources {
                    hex,
                    base64,
                    passphrase,
                },
            };
            let generated = generator.from_hybrid(&sources, words)?;
            if show_input {
                print_trace(&generated);
            }
            eprintln!(
                "warning: non-standard Argon2id hybrid mode. input=concatenation of random,hex,base64,passphrase; salt=SHA-256(input). Standard wallets cannot recover this without the same tool, inputs, and parameters."
            );
            if random {
                eprintln!(
                    "note: --random was included; save input_hex (--show-input) if you need to reproduce this mnemonic."
                );
            }
            generated
        }
    };

    println!("{}", generated.phrase);
    Ok(())
}

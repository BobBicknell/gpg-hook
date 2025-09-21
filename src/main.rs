use anyhow::{Context, Result};
use clap::Parser;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Simple wrapper to encrypt a file with gpg symmetric encryption
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// Input file to encrypt
    #[arg(short, long, default_value = "junk.txt")]
    input: PathBuf,

    /// Output encrypted file
    #[arg(short, long, default_value = "junk.txt.gpg")]
    output: PathBuf,

    /// Passphrase to use.
    ///
    /// If not provided, the tool will attempt to read the passphrase from a credentials file.
    /// The search order for the credentials file is as follows:
    /// 1. The path specified by the --creds option.
    /// 2. $XDG_CONFIG_HOME/gpg_hook/gpgcreds
    /// 3. ~/.config/gpg_hook/gpgcreds
    /// 4. ~/.gpgcreds
    /// If no credentials file is found, the user will be prompted to enter the passphrase.
    #[arg(short, long)]
    passphrase: Option<String>,

    /// Path to a credentials file to read the passphrase from.
    ///
    /// This option overrides the default credential file lookup paths.
    #[arg(long)]
    creds: Option<PathBuf>,

    /// Activate verbose mode
    #[arg(short, long, default_value_t = false)]
    verbose: bool,
}

fn print_gpg_version() {
    match Command::new("gpg").arg("--version").output() {
        Ok(output) => {
            println!("GPG version info:");
            if let Ok(s) = String::from_utf8(output.stdout) {
                println!("{}", s);
            }
        }
        Err(e) => eprintln!("Could not get GPG version: {}", e),
    }
}

fn encrypt_file(input: &Path, output: &Path, passphrase: &str) -> Result<()> {
    let status = Command::new("gpg")
        .arg("--batch")
        .arg("--yes")
        .arg("--quiet")
        .arg("--symmetric")
        .arg("--cipher-algo")
        .arg("AES256")
        .arg("--passphrase")
        .arg(passphrase)
        .arg("--output")
        .arg(output)
        .arg(input)
        .status()
        .context("failed to spawn gpg process")?;

    if status.success() {
        println!("Encryption successful");
        Ok(())
    } else {
        Err(anyhow::anyhow!("gpg exited with status: {}", status))
    }
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.verbose {
        print_gpg_version();
    }

    let passphrase = match args.passphrase {
        Some(p) => p,
        None => {
            // Resolve credentials file candidates in order:
            // 1. --creds explicit path
            // 2. $XDG_CONFIG_HOME/gpg_hook/gpgcreds
            // 3. ~/.config/gpg_hook/gpgcreds
            // 4. ~/.gpgcreds
            let mut candidates: Vec<PathBuf> = Vec::new();

            if let Some(ref c) = args.creds {
                candidates.push(c.clone());
            }

            if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
                candidates.push(PathBuf::from(xdg).join("gpg_hook").join("gpgcreds"));
            } else if let Some(home) = dirs::home_dir() {
                candidates.push(home.join(".config").join("gpg_hook").join("gpgcreds"));
            }

            if let Some(home) = dirs::home_dir() {
                candidates.push(home.join(".gpgcreds"));
            }

            // Try candidates in order
            let mut from_file: Option<String> = None;
            for cand in &candidates {
                if cand.exists() {
                    if let Ok(s) = std::fs::read_to_string(cand) {
                        from_file = Some(s.lines().next().unwrap_or("").to_string());
                        break;
                    }
                }
            }

            if let Some(pw) = from_file {
                pw
            } else {
                rpassword::prompt_password("Enter passphrase for encryption: ")?
            }
        }
    };

    encrypt_file(&args.input, &args.output, &passphrase)
        .with_context(|| format!("Failed to encrypt {}", args.input.display()))?;

    println!(
        "File {} successfully encrypted to {}",
        args.input.display(),
        args.output.display()
    );

    Ok(())
}

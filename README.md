# gpg_hook (Rust)

This is a Rust conversion of the original `gnupg_encrypt.py` script.

Build:

```bash
cargo build --release
```

Run:

```bash
# prompt for passphrase
cargo run --release -- --input junk.txt --output junk.txt.gpg

# or provide passphrase on the command line (less secure)
cargo run --release -- --input junk.txt --output junk.txt.gpg --passphrase "mypassword"

The program will also look for a file at `~/.gpgcreds` and use the first line as the passphrase when `--passphrase` is not provided. Store this file with restrictive permissions (`chmod 600 ~/.gpgcreds`) if you use it.
You can also specify an explicit credentials file with `--creds /path/to/creds`.

Lookup order when `--passphrase` is not provided:

1. `--creds /path/to/file` (if provided)
2. `$XDG_CONFIG_HOME/gpg_hook/gpgcreds` (if $XDG_CONFIG_HOME is set)
3. `~/.config/gpg_hook/gpgcreds`
4. `~/.gpgcreds`

Set credentials file permissions to be readable only by your user:

```bash
chmod 600 ~/.gpgcreds
```

```bash
# provide passphrase on the command line (less secure)
cargo run --release -- --input junk.txt --output junk.txt.gpg --passphrase "mypassword"
```
```

Decrypting (example):

```bash
gpg --batch --yes --quiet --decrypt --passphrase "mypassword" --output junk_decrypted.txt junk.txt.gpg
```

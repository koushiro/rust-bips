use std::{
    fs::File,
    io::{self, IsTerminal, Read},
    mem,
    path::{Path, PathBuf},
    str,
};

use anyhow::{Context, Result, anyhow, ensure};
use clap::Args;
use zeroize::Zeroizing;

const MAX_INPUT_BYTES: u64 = 64 * 1024;
const INITIAL_INPUT_CAPACITY: usize = 256;

#[derive(Args)]
pub struct Input {
    /// Read from a UTF-8 file, or '-' for stdin. By default, prompt on a terminal or read piped
    /// stdin.
    #[arg(short = 'i', long, value_name = "PATH")]
    pub input: Option<PathBuf>,
}

impl Input {
    pub fn uses_stdin(&self) -> bool {
        match &self.input {
            Some(path) => path == Path::new("-"),
            None => !io::stdin().is_terminal(),
        }
    }

    pub fn read(&self, message: &str) -> Result<Zeroizing<String>> {
        match &self.input {
            Some(path) => read_file(path),
            None if io::stdin().is_terminal() => prompt(message),
            None => read_text(io::stdin().lock()),
        }
    }
}

pub(crate) fn prompt(message: &str) -> Result<Zeroizing<String>> {
    let text = Zeroizing::new(rpassword::prompt_password(message)?);
    check_length(text.len())?;
    Ok(text)
}

pub(crate) fn read_file(path: &Path) -> Result<Zeroizing<String>> {
    if path == Path::new("-") {
        read_text(io::stdin().lock())
    } else {
        let file =
            File::open(path).with_context(|| format!("failed to open '{}'", path.display()))?;
        read_text(file)
    }
}

fn read_text(reader: impl Read) -> Result<Zeroizing<String>> {
    let mut bytes = Zeroizing::new(Vec::with_capacity(INITIAL_INPUT_CAPACITY));
    reader.take(MAX_INPUT_BYTES + 1).read_to_end(&mut bytes)?;
    check_length(bytes.len())?;
    str::from_utf8(&bytes).map_err(|_| anyhow!("input is not valid UTF-8"))?;

    // Move the validated buffer into `Zeroizing<String>` without copying; `bytes` drops empty.
    let raw = mem::take(&mut *bytes);
    let mut text = Zeroizing::new(String::from_utf8(raw).expect("input was validated as UTF-8"));
    // Strip one transport line ending, not whitespace that may belong to a passphrase.
    if text.ends_with('\n') {
        text.pop();
        if text.ends_with('\r') {
            text.pop();
        }
    }
    Ok(text)
}

fn check_length(len: usize) -> Result<()> {
    ensure!(len as u64 <= MAX_INPUT_BYTES, "input exceeds the 64 KiB limit");
    Ok(())
}

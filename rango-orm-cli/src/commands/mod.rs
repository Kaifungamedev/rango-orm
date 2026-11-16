pub mod dump;
pub mod export;
pub mod import;
pub mod init;
pub mod makemigrations;
pub mod migrate;

/// Print `text` to stdout; a closed pipe (`rango export | head`) ends quietly instead of panicking.
pub(crate) fn print_stdout(text: &str) -> anyhow::Result<()> {
    use std::io::{ErrorKind, Write};
    let mut out = std::io::stdout().lock();
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Err(e) if e.kind() != ErrorKind::BrokenPipe => Err(e.into()),
        _ => Ok(()),
    }
}
#[cfg(feature = "surrealdb")]
pub mod surreal;

/// Error of a SurrealDB command in a `rango` built without the `surrealdb` feature.
#[cfg(not(feature = "surrealdb"))]
pub(crate) const SURREAL_DISABLED: &str = "this rango was built without SurrealDB support \
     (the SurrealDB SDK is BUSL-1.1, so it is opt-in): reinstall with \
     `cargo install rango-orm-cli --features surrealdb`";

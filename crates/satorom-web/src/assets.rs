//! The files that pages refer to: one stylesheet.

#[cfg(test)]
mod tests;

/// The stylesheet, built into the program.
pub(crate) const STYLESHEET: &str = include_str!("../assets/site.css");

/// The stylesheet under the address at which it is served.
///
/// The address contains a fingerprint of the content. A browser may
/// therefore keep the file for good: a changed stylesheet has a new address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Stylesheet {
    file: String,
    path: String,
}

impl Stylesheet {
    pub(crate) fn new() -> Self {
        let file = format!("site-{:016x}.css", fingerprint(STYLESHEET.as_bytes()));
        let path = format!("/assets/{file}");
        Self { file, path }
    }

    /// The name of the file, the last part of its address.
    pub(crate) fn file(&self) -> &str {
        &self.file
    }

    /// The address of the file on the site.
    pub(crate) fn path(&self) -> &str {
        &self.path
    }
}

/// A fingerprint that tells one version of a file from another (FNV-1a, 64
/// bits). It protects nothing: it only changes when the content changes.
fn fingerprint(bytes: &[u8]) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    bytes.iter().fold(OFFSET, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(PRIME)
    })
}

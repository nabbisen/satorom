//! A look at a dataset before it is imported.

use std::fmt::Write as _;
use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use anyhow::{Context, bail};
use satorom_domain::ingest::Batch;
use satorom_domain::value::AttributeValue;
use satorom_domain::vocabulary::{AttributeDef, Vocabulary};
use satorom_import::manifest::Manifest;
use satorom_import::{MAX_BYTES, import};
use time::OffsetDateTime;

#[cfg(test)]
mod tests;

/// The most that is read of a manifest (RFC 001, section 6).
const MAX_MANIFEST_BYTES: usize = 1024 * 1024;

/// Reads a dataset as an import would, and prints what it would bring in.
///
/// Records that cannot be read are listed with the reason. They are not a
/// failure of the check: the program ends with success whenever the dataset
/// as a whole can be read.
pub(crate) fn run(manifest: &Path, data: &Path) -> anyhow::Result<()> {
    let (manifest_text, bytes) = read(manifest, data)?;
    print!(
        "{}",
        report(&manifest_text, &bytes, OffsetDateTime::now_utc())?
    );
    Ok(())
}

/// Reads the two files of a dataset: the text of the manifest and the bytes
/// of the data.
///
/// # Errors
///
/// Fails when a file cannot be read or is larger than is read of it.
pub(crate) fn read(manifest: &Path, data: &Path) -> anyhow::Result<(String, Vec<u8>)> {
    read_within(manifest, MAX_MANIFEST_BYTES, data, MAX_BYTES)
}

/// Reads the two files of a dataset, each within its limit.
///
/// # Errors
///
/// Fails when a file cannot be read or is larger than its limit.
fn read_within(
    manifest: &Path,
    manifest_limit: usize,
    data: &Path,
    data_limit: usize,
) -> anyhow::Result<(String, Vec<u8>)> {
    let manifest_text = String::from_utf8(read_up_to(manifest, "manifest", manifest_limit)?)
        .with_context(|| format!("cannot read the manifest {}", manifest.display()))?;
    let bytes = read_up_to(data, "dataset", data_limit)?;
    Ok((manifest_text, bytes))
}

/// The bytes of a file that holds no more than the limit.
///
/// No more than one byte beyond the limit is read, whatever the file system
/// says of the size of the file: it reports none for a pipe.
///
/// # Errors
///
/// Fails when the file cannot be read or holds more than the limit.
fn read_up_to(path: &Path, what: &str, limit: usize) -> anyhow::Result<Vec<u8>> {
    let failed = || format!("cannot read the {what} {}", path.display());
    let one_more = u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1);
    let mut bytes = Vec::new();
    File::open(path)
        .with_context(failed)?
        .take(one_more)
        .read_to_end(&mut bytes)
        .with_context(failed)?;
    if bytes.len() > limit {
        bail!(
            "the {what} {} has more than the {limit} bytes that are read",
            path.display()
        );
    }
    Ok(bytes)
}

/// What an import of a dataset would bring in, as a text for a person.
///
/// # Errors
///
/// Fails when the manifest or the dataset as a whole cannot be read.
pub(crate) fn report(manifest: &str, data: &[u8], now: OffsetDateTime) -> anyhow::Result<String> {
    let (mut text, _) = describe(manifest, data, now)?;
    writeln!(text, "Nothing was stored.")?;
    Ok(text)
}

/// The report of a dataset without its last line, which says what became of
/// it, and the batch that was read from it.
///
/// # Errors
///
/// Fails when the manifest or the dataset as a whole cannot be read.
pub(crate) fn describe(
    manifest: &str,
    data: &[u8],
    now: OffsetDateTime,
) -> anyhow::Result<(String, Batch)> {
    let vocabulary = Vocabulary::builtin().context("the built-in vocabulary cannot be read")?;
    let manifest = Manifest::parse(manifest).context("the manifest is not valid")?;
    let imported =
        import(&vocabulary, &manifest, data, now).context("the dataset cannot be read")?;
    let batch = &imported.batch;
    let source = &batch.header.source;

    let mut text = String::new();
    writeln!(
        text,
        "Source        {} ({})",
        source.title(),
        source.slug().as_str()
    )?;
    writeln!(text, "Publisher     {}", source.publisher())?;
    writeln!(text, "License       {}", source.license().code)?;
    writeln!(text, "Credit        {}", source.attribution())?;
    writeln!(text, "Data as of    {}", batch.header.as_of)?;
    writeln!(text, "Encoding      {}", imported.encoding.name())?;
    writeln!(text, "Fingerprint   {}", batch.header.fingerprint.as_str())?;
    writeln!(text)?;
    writeln!(text, "Places        {}", batch.places.len())?;
    writeln!(
        text,
        "  with a statement about accessibility     {}",
        batch.observations.len()
    )?;
    writeln!(
        text,
        "  without any (shown as \"no information\")  {}",
        batch.places.len() - batch.observations.len()
    )?;
    writeln!(text, "Statements")?;
    for attribute in vocabulary.attributes() {
        writeln!(
            text,
            "  {:<34} {}",
            attribute.key().as_str(),
            stated(batch, attribute)
        )?;
    }
    writeln!(text, "Areas         {}", batch.areas.len())?;
    for area in &batch.areas {
        writeln!(text, "  {} {}", area.code.with_check_digit(), area.name)?;
    }
    writeln!(text, "Set aside     {}", batch.rejections.len())?;
    for rejection in &batch.rejections {
        writeln!(text, "  record {}: {}", rejection.record, rejection.reason)?;
    }
    writeln!(text)?;
    Ok((text, imported.batch))
}

/// What the records of a dataset state about one attribute, in numbers. An
/// operator sees here whether the columns of the file were understood: a
/// column that the file has and that counts as "not stated" for every place
/// was not recognized, or was recognized and is empty in every row.
fn stated(batch: &Batch, attribute: &AttributeDef) -> String {
    let (mut yes, mut no, mut other) = (0_usize, 0_usize, 0_usize);
    for observation in &batch.observations {
        match observation.values.get(attribute.key()) {
            Some(AttributeValue::Boolean(true)) => yes += 1,
            Some(AttributeValue::Boolean(false)) => no += 1,
            Some(_) => other += 1,
            None => {}
        }
    }
    let silent = batch.places.len().saturating_sub(yes + no + other);
    if other == 0 && yes + no > 0 {
        format!("yes {yes}, no {no}, not stated {silent}")
    } else {
        format!("stated {}, not stated {silent}", yes + no + other)
    }
}

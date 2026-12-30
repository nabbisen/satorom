use std::fs;
#[cfg(unix)]
use std::io::Write as _;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::sync::mpsc;
#[cfg(unix)]
use std::time::Duration;

use satorom_import::MAX_BYTES;
use time::OffsetDateTime;
use time::macros::datetime;

use super::{MAX_MANIFEST_BYTES, read, read_within, report};

const NOW: OffsetDateTime = datetime!(2026-12-27 03:00 UTC);

const MANIFEST: &str = r#"
format = 1

[source]
slug = "mihon-city-public-toilets"
title = "公衆トイレ一覧"
publisher = "見本市"
license = "CC-BY-4.0"
attribution = "見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成"

[dataset]
layout = "public-toilets"
as_of = "2026-10-01"
"#;

const FILE: &str = "全国地方公共団体コード,ID,地方公共団体名,名称,車椅子使用者用トイレ有無\r\n\
999997,1,見本市,見本中央公園,有\r\n\
999997,2,見本市,見本駅南口,無\r\n\
999997,3,見本市,川ぞい緑道,\r\n\
999997,3,見本市,川ぞい緑道 南,有\r\n\
999997,5,見本市,,有\r\n";

#[test]
fn the_report_says_what_an_import_would_bring_in() {
    let text = report(MANIFEST, FILE.as_bytes(), NOW).unwrap();
    let expected = "\
Source        公衆トイレ一覧 (mihon-city-public-toilets)
Publisher     見本市
License       CC-BY-4.0
Credit        見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成
Data as of    2026-10-01
Encoding      UTF-8
Fingerprint   ";
    assert!(text.starts_with(expected), "{text}");
    let rest = &text[expected.len()..];
    let (fingerprint, rest) = rest.split_once('\n').unwrap();
    assert_eq!(fingerprint.len(), 64);
    assert_eq!(
        rest,
        "
Places        3
  with a statement about accessibility     2
  without any (shown as \"no information\")  1
Statements
  toilet.wheelchair_accessible       yes 1, no 1, not stated 1
  toilet.ostomate_facility           stated 0, not stated 3
  toilet.baby_care_facility          stated 0, not stated 3
  toilet.accessible_stall_count      stated 0, not stated 3
  toilet.all_gender_stall_count      stated 0, not stated 3
Areas         1
  999997 見本市
Set aside     2
  record 4: the identifier `3` was already used by an earlier record
  record 5: the field `名称` is missing

Nothing was stored.
"
    );
}

#[test]
fn the_same_file_gives_the_same_report_whenever_it_is_read() {
    let later = datetime!(2027-03-01 12:00 UTC);
    assert_eq!(
        report(MANIFEST, FILE.as_bytes(), NOW).unwrap(),
        report(MANIFEST, FILE.as_bytes(), later).unwrap()
    );
}

#[test]
fn a_manifest_that_is_not_valid_is_reported_with_its_reason() {
    let newer = MANIFEST.replace("format = 1", "format = 2");
    let error = report(&newer, FILE.as_bytes(), NOW).unwrap_err();
    assert_eq!(
        format!("{error:#}"),
        "the manifest is not valid: manifest format 2 is not supported"
    );
    let error = report("format = 1", FILE.as_bytes(), NOW).unwrap_err();
    let message = format!("{error:#}");
    assert!(
        message.starts_with("the manifest is not valid: "),
        "{message}"
    );
    assert!(message.contains("missing field `source`"), "{message}");
}

#[test]
fn a_dataset_that_cannot_be_read_is_reported_with_its_reason() {
    let error = report(MANIFEST, b"\xff\xfeI\x00D\x00", NOW).unwrap_err();
    assert_eq!(
        format!("{error:#}"),
        "the dataset cannot be read: the file is UTF-16; save it as CSV in UTF-8 instead"
    );
    let error = report(MANIFEST, "名称\r\n見本中央公園\r\n".as_bytes(), NOW).unwrap_err();
    assert!(
        format!("{error:#}").starts_with("the dataset cannot be read: "),
        "{error:#}"
    );
}

#[test]
fn a_dataset_from_the_future_is_refused() {
    let early = datetime!(2026-09-01 00:00 UTC);
    let error = report(MANIFEST, FILE.as_bytes(), early).unwrap_err();
    assert_eq!(
        format!("{error:#}"),
        "the dataset cannot be read: the manifest dates the dataset in the future"
    );
}

/// The limits that these tests give: small ones, so that no test makes a
/// large file for them.
const MANIFEST_LIMIT: usize = 32;
const DATA_LIMIT: usize = 16;

/// A new directory for the files of one test, removed when the test ends.
struct Files(PathBuf);

impl Files {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("satorom-check-{name}-{}", std::process::id()));
        if path.exists() {
            fs::remove_dir_all(&path).unwrap();
        }
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn file(&self, name: &str, size: usize) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, vec![b'x'; size]).unwrap();
        path
    }

    /// A pipe that gives so many bytes to whoever opens it. The file system
    /// reports no size for it.
    #[cfg(unix)]
    fn pipe(&self, name: &str, size: usize) -> PathBuf {
        let path = self.0.join(name);
        let made = std::process::Command::new("mkfifo")
            .arg(&path)
            .status()
            .unwrap();
        assert!(made.success(), "`mkfifo` ended with {made}");
        let writer = path.clone();
        std::thread::spawn(move || {
            // The reader may close the pipe before everything is written.
            fs::write(writer, vec![b'x'; size]).ok();
        });
        assert_eq!(fs::metadata(&path).unwrap().len(), 0);
        path
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

fn read_small(manifest: &Path, data: &Path) -> Result<(String, Vec<u8>), String> {
    read_within(manifest, MANIFEST_LIMIT, data, DATA_LIMIT).map_err(|error| format!("{error:#}"))
}

fn too_large(what: &str, path: &Path, limit: usize) -> String {
    format!(
        "the {what} {} has more than the {limit} bytes that are read",
        path.display()
    )
}

#[test]
fn a_file_of_exactly_its_limit_is_read() {
    let files = Files::new("exact");
    let manifest = files.file("manifest", MANIFEST_LIMIT);
    let data = files.file("data", DATA_LIMIT);

    let (text, bytes) = read_small(&manifest, &data).unwrap();

    assert_eq!(text.len(), MANIFEST_LIMIT);
    assert_eq!(bytes.len(), DATA_LIMIT);
}

#[test]
fn a_file_of_one_byte_more_than_its_limit_is_refused() {
    let files = Files::new("more");
    let manifest = files.file("manifest", MANIFEST_LIMIT);
    let data = files.file("data", DATA_LIMIT);
    let large_manifest = files.file("large-manifest", MANIFEST_LIMIT + 1);
    let large_data = files.file("large-data", DATA_LIMIT + 1);

    assert_eq!(
        read_small(&manifest, &large_data).unwrap_err(),
        too_large("dataset", &large_data, DATA_LIMIT)
    );
    assert_eq!(
        read_small(&large_manifest, &data).unwrap_err(),
        too_large("manifest", &large_manifest, MANIFEST_LIMIT)
    );
}

#[cfg(unix)]
#[test]
fn a_file_that_comes_through_a_pipe_is_held_to_its_limit() {
    let files = Files::new("pipe");
    let manifest = files.file("manifest", MANIFEST_LIMIT);
    let data = files.file("data", DATA_LIMIT);

    // More than a pipe holds at a time, so that the end is not reached.
    let endless = files.pipe("large-data", 1024 * 1024);
    assert_eq!(
        read_small(&manifest, &endless).unwrap_err(),
        too_large("dataset", &endless, DATA_LIMIT)
    );
    let endless = files.pipe("large-manifest", 1024 * 1024);
    assert_eq!(
        read_small(&endless, &data).unwrap_err(),
        too_large("manifest", &endless, MANIFEST_LIMIT)
    );
    let exact = files.pipe("data-through-a-pipe", DATA_LIMIT);
    assert_eq!(read_small(&manifest, &exact).unwrap().1.len(), DATA_LIMIT);
}

#[cfg(unix)]
#[test]
fn reading_stops_at_the_limit_and_does_not_wait_for_the_end_of_a_file() {
    let files = Files::new("open");
    let manifest = files.file("manifest", MANIFEST_LIMIT);
    let data = files.0.join("data-without-an-end");
    let made = std::process::Command::new("mkfifo")
        .arg(&data)
        .status()
        .unwrap();
    assert!(made.success(), "`mkfifo` ended with {made}");
    // One byte more than is read, and then the pipe stays open: whoever waits
    // for its end waits until the test has its answer.
    let (answered, stay_open) = mpsc::channel::<()>();
    let writer = data.clone();
    std::thread::spawn(move || {
        let mut pipe = fs::File::options().write(true).open(writer).unwrap();
        pipe.write_all(&[b'x'; DATA_LIMIT + 1]).unwrap();
        stay_open.recv().ok();
    });

    let (result, read) = mpsc::channel();
    let path = data.clone();
    std::thread::spawn(move || result.send(read_small(&manifest, &path)));
    let refused = read.recv_timeout(Duration::from_secs(30));
    drop(answered);

    assert_eq!(
        refused
            .expect("an answer before the end of the file")
            .unwrap_err(),
        too_large("dataset", &data, DATA_LIMIT)
    );
}

#[test]
fn the_limits_that_are_read_to_are_those_that_were_decided() {
    assert_eq!(MAX_BYTES, 64 * 1024 * 1024);
    assert_eq!(MAX_MANIFEST_BYTES, 1024 * 1024);

    let files = Files::new("decided");
    let manifest = files.file("manifest", MAX_MANIFEST_BYTES + 1);
    let data = files.file("data", 1);

    let error = read(&manifest, &data).unwrap_err();

    assert_eq!(
        format!("{error:#}"),
        too_large("manifest", &manifest, MAX_MANIFEST_BYTES)
    );
}

use std::str::FromStr;

use super::{AddressError, DatabaseAddress};

fn read(text: &str) -> Result<(), AddressError> {
    DatabaseAddress::from_str(text).map(drop)
}

/// Test 13 of unit 001/07: nothing here opens a connection, the address is
/// refused when it is read.
#[test]
fn a_host_that_is_not_local_is_refused_before_any_connection_is_made() {
    for remote in [
        "postgres://satorom_web:secret@db.example.org/satorom",
        "postgres://satorom_web@192.0.2.7:5432/satorom",
        "postgres://satorom_web@127.0.0.2/satorom",
        "postgres://satorom_web@[2001:db8::1]/satorom",
        "postgres://satorom_web@localhost.example.org/satorom",
        // One host of a list is enough.
        "postgres://satorom_web@localhost,db.example.org/satorom",
        "host=localhost,db.example.org user=satorom_web",
        // `hostaddr` names the host that is connected to, whatever `host` says.
        "postgres://satorom_web@localhost/satorom?hostaddr=192.0.2.7",
        "host=localhost hostaddr=192.0.2.7 user=satorom_web",
        "hostaddr=192.0.2.7 user=satorom_web",
        "hostaddr=127.0.0.1,192.0.2.7 host=localhost,localhost user=satorom_web",
        // A host that is added as a parameter is a host too.
        "postgres://satorom_web@localhost/satorom?host=db.example.org",
        "postgres://satorom_web@db.example.org/satorom?hostaddr=127.0.0.1",
    ] {
        assert_eq!(read(remote), Err(AddressError::NotThisMachine), "{remote}");
    }
}

#[test]
fn a_local_socket_localhost_and_the_loopback_addresses_are_accepted() {
    for local in [
        "postgres://satorom_web:secret@localhost/satorom",
        "postgres://satorom_web@LOCALHOST:5433/satorom",
        "postgres://satorom_web@127.0.0.1/satorom",
        "postgres://satorom_web@[::1]:5432/satorom",
        "postgres://satorom_web@%2Fvar%2Frun%2Fpostgresql/satorom",
        "postgres:///satorom?host=/var/run/postgresql&user=satorom_web",
        "host=/var/run/postgresql user=satorom_web",
        "hostaddr=127.0.0.1 user=satorom_web",
        "host=localhost hostaddr=::1 user=satorom_web",
    ] {
        assert_eq!(read(local), Ok(()), "{local}");
    }
}

#[test]
fn an_address_without_a_host_is_refused() {
    for nowhere in ["postgres:///satorom", "user=satorom_web dbname=satorom", ""] {
        assert_eq!(read(nowhere), Err(AddressError::NoHost), "{nowhere:?}");
    }
}

#[test]
fn neither_an_address_nor_its_refusal_shows_the_password() {
    let address =
        DatabaseAddress::from_str("postgres://satorom_web:hunter2@localhost/satorom").unwrap();
    assert_eq!(format!("{address:?}"), "DatabaseAddress(..)");

    for refused in [
        "postgres://satorom_web:hunter2@db.example.org/satorom",
        "postgres://satorom_web:hunter2@localhost:port/satorom",
    ] {
        let error = DatabaseAddress::from_str(refused).unwrap_err();
        let shown = format!("{error} {error:?}");
        assert!(!shown.contains("hunter2"), "{shown}");
        assert!(!shown.contains("example"), "{shown}");
    }
}

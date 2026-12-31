//! Who signs in, and what a failure of the first connection is taken for
//! (unit 003/01).

use std::error::Error as _;
use std::io;
use std::net::IpAddr;
use std::str::FromStr as _;

use tokio_postgres::config::Host;
use tokio_postgres::error::SqlState;

use super::{Role, connection, not_connected, pool, unconnected};
use crate::address::DatabaseAddress;
use crate::error::StoreError;
use crate::testing::server::{Template, TestDatabase};
use satorom_test_support::again_if_stopped;

const ROLES: [(Role, &str); 3] = [
    (Role::Owner, "satorom_owner"),
    (Role::Keeper, "satorom_keeper"),
    (Role::Web, "satorom_web"),
];

fn address(text: &str) -> DatabaseAddress {
    DatabaseAddress::from_str(text).unwrap()
}

/// What a first connection that failed with this code is taken for, when a
/// command of the keeper asked for it.
fn taken_for(address: &DatabaseAddress, code: Option<&SqlState>) -> StoreError {
    not_connected(address, Role::Keeper, code, "what the database said".into())
}

#[cfg(unix)]
#[test]
fn without_a_setting_the_address_is_the_local_socket_and_the_user_the_role_of_the_command() {
    for (role, name) in ROLES {
        let config = DatabaseAddress::without_setting().config_for(role.name());

        assert_eq!(
            config.get_hosts(),
            [Host::Unix("/var/run/postgresql".into())]
        );
        assert_eq!(config.get_hostaddrs(), [] as [IpAddr; 0]);
        // None, so the driver takes the usual one.
        assert_eq!(config.get_ports(), [] as [u16; 0]);
        assert_eq!(config.get_dbname(), Some("satorom"));
        assert_eq!(config.get_user(), Some(name));
        assert_eq!(config.get_password(), None);
    }
}

#[test]
fn an_address_that_names_no_user_signs_in_as_the_role_of_the_command() {
    for text in [
        "postgres://localhost/satorom",
        "postgres://:secret@localhost/satorom",
        "postgres://@localhost/satorom",
        "host=localhost dbname=satorom",
        "host=localhost user='' dbname=satorom",
    ] {
        for (role, name) in ROLES {
            let config = address(text).config_for(role.name());
            assert_eq!(config.get_user(), Some(name), "{text}");
            assert_eq!(config.get_dbname(), Some("satorom"), "{text}");
        }
    }
}

#[test]
fn an_address_that_names_a_user_is_taken_as_it_is() {
    for text in [
        "postgres://satorom_web@localhost/satorom",
        "host=localhost user=satorom_web dbname=satorom",
    ] {
        for (role, _) in ROLES {
            let config = address(text).config_for(role.name());
            assert_eq!(config.get_user(), Some("satorom_web"), "{text}");
        }
    }
}

#[cfg(unix)]
#[test]
fn a_refused_sign_in_at_a_socket_where_the_command_chose_the_role_asks_for_another_user() {
    for address in [
        DatabaseAddress::without_setting(),
        address("host=/run/elsewhere dbname=mihon"),
    ] {
        for code in [
            SqlState::INVALID_AUTHORIZATION_SPECIFICATION,
            SqlState::INVALID_PASSWORD,
        ] {
            let error = taken_for(&address, Some(&code));
            assert!(
                matches!(
                    error,
                    StoreError::SignInAtSocket {
                        role: "satorom_keeper",
                        ..
                    }
                ),
                "{error:?}"
            );
            assert_eq!(
                error.source().map(ToString::to_string).as_deref(),
                Some("what the database said")
            );
        }
    }
}

/// Over a socket the database goes by the name of the system user, whoever
/// chose the role. The line keeps the setting where the address is its.
#[cfg(unix)]
#[test]
fn an_address_that_names_the_role_of_the_command_at_a_socket_asks_for_another_user_too() {
    let refused = Some(&SqlState::INVALID_AUTHORIZATION_SPECIFICATION);
    for (address, set) in [
        (address("host=/run/elsewhere user=satorom_keeper"), true),
        (address("host=/run/elsewhere"), true),
        (DatabaseAddress::without_setting(), false),
    ] {
        let error = taken_for(&address, refused);
        assert!(
            matches!(
                error,
                StoreError::SignInAtSocket { from_setting, .. } if from_setting == set
            ),
            "{error:?}"
        );
    }
    // Another role than the command's: the setting is what has to change.
    let other = address("host=/run/elsewhere user=satorom_web");
    let error = taken_for(&other, refused);
    assert!(matches!(error, StoreError::Connect(_)), "{error:?}");
    // Over the network of the machine a named role keeps today's words.
    let network = address("postgres://satorom_keeper:secret@localhost/satorom");
    let error = taken_for(&network, refused);
    assert!(matches!(error, StoreError::Connect(_)), "{error:?}");
}

#[test]
fn a_refused_sign_in_over_the_network_where_the_command_chose_the_role_asks_for_its_password() {
    for text in [
        "postgres://:secret@localhost/satorom",
        "postgres://127.0.0.1/satorom",
        "hostaddr=127.0.0.1 dbname=satorom",
    ] {
        let error = taken_for(&address(text), Some(&SqlState::INVALID_PASSWORD));
        assert_eq!(
            error.to_string(),
            "the database did not let this command in as the role satorom_keeper. \
             SATOROM_DATABASE_URL names no role, so the command took its own, and the password \
             in it is not that role's. Give the password of satorom_keeper, or name the role \
             that the password belongs to",
            "{text}"
        );
    }
}

#[test]
fn a_refused_sign_in_of_a_role_that_the_address_names_keeps_todays_words() {
    let named = address("postgres://satorom_web:secret@localhost/satorom");

    let error = taken_for(&named, Some(&SqlState::INVALID_PASSWORD));

    assert!(matches!(error, StoreError::Connect(_)), "{error:?}");
}

#[test]
fn without_a_setting_a_missing_database_and_a_socket_that_is_not_reached_are_told_apart() {
    let without = DatabaseAddress::without_setting();

    assert_eq!(
        taken_for(&without, Some(&SqlState::INVALID_CATALOG_NAME)).to_string(),
        "the database server has no database named satorom. An installation by the guide \
         creates it. Where the database of the site has another name, SATOROM_DATABASE_URL \
         names it"
    );
    for code in [None, Some(&SqlState::TOO_MANY_CONNECTIONS)] {
        assert_eq!(
            taken_for(&without, code).to_string(),
            "cannot connect to the database at the local socket in /var/run/postgresql. Is \
             PostgreSQL installed, and does it run? Where the database of the site is somewhere \
             else, SATOROM_DATABASE_URL names it"
        );
    }
}

#[test]
fn every_other_failure_keeps_todays_words() {
    let set = address("postgres://satorom_keeper:secret@localhost/satorom");
    let no_user = address("postgres://:secret@localhost/satorom");

    for address in [set, no_user] {
        for code in [None, Some(&SqlState::INVALID_CATALOG_NAME)] {
            assert_eq!(
                taken_for(&address, code).to_string(),
                "cannot connect to the database that SATOROM_DATABASE_URL names"
            );
        }
    }
}

/// The failure that brings about the fourth text: there is no socket.
#[cfg(unix)]
#[test]
fn a_socket_that_is_not_there_gives_the_words_of_the_socket_only_without_a_setting()
-> io::Result<()> {
    again_if_stopped(async || {
        let nowhere = address("host=/nonexistent/satorom dbname=satorom");

        let set = pool(&nowhere, Role::Owner).await.unwrap_err();
        let without = pool(&nowhere.clone().treated_as_without_setting(), Role::Owner)
            .await
            .unwrap_err();

        assert!(matches!(set, StoreError::Connect(_)), "{set:?}");
        assert!(
            matches!(without, StoreError::NotAtTheSocket(_)),
            "{without:?}"
        );
    })
}

/// The failure that brings about the third text, from a server that says it.
/// No gate has a server at the socket of the system, so the address that is
/// taken for the one without a setting leads to the server of the tests.
#[test]
#[ignore = "needs a database: run the gate db"]
fn a_server_that_has_no_database_of_the_name_gives_the_words_of_the_database() -> io::Result<()> {
    again_if_stopped(async || {
        let database = TestDatabase::create(Template::Ready).await.unwrap();
        let url = database
            .url("satorom_owner")
            .replace("//satorom_owner:", "//:");
        let elsewhere = url.replace(&database.name, "no_database_of_this_name");

        let missing = pool(
            &address(&elsewhere).treated_as_without_setting(),
            Role::Owner,
        )
        .await
        .unwrap_err();
        let set = pool(&address(&elsewhere), Role::Owner).await.unwrap_err();

        assert!(
            matches!(missing, StoreError::NoSuchDatabase(_)),
            "{missing:?}"
        );
        assert!(matches!(set, StoreError::Connect(_)), "{set:?}");
        // And an address without a user signs in as the role.
        pool(&address(&url), Role::Owner).await.unwrap();
    })
}

/// A connection that is asked for after the first one, and cannot be had.
#[cfg(unix)]
#[test]
fn a_later_connection_that_cannot_be_had_is_said_by_what_the_address_is() -> io::Result<()> {
    again_if_stopped(async || {
        let nowhere = address("host=/nonexistent/satorom dbname=satorom");

        let set = unconnected(&nowhere, Role::Web).unwrap();
        let without =
            unconnected(&nowhere.clone().treated_as_without_setting(), Role::Web).unwrap();

        let set = connection(&set).await.unwrap_err();
        assert!(matches!(set, StoreError::Connect(_)), "{set:?}");
        let without = connection(&without).await.unwrap_err();
        assert!(
            matches!(without, StoreError::NotAtTheSocket(_)),
            "{without:?}"
        );
    })
}

/// The same with a server: the first connection is had and kept, and then the
/// database lets no further one of the role in.
#[test]
#[ignore = "needs a database: run the gate db"]
fn a_further_connection_that_the_database_refuses_is_said_by_what_the_address_is() -> io::Result<()>
{
    again_if_stopped(async || {
        for without_setting in [true, false] {
            let database = TestDatabase::create(Template::Ready).await.unwrap();
            let mut address = address(&database.url("satorom_owner"));
            if without_setting {
                address = address.treated_as_without_setting();
            }
            let superuser = database.superuser().await.unwrap();
            let pool = pool(&address, Role::Owner).await.unwrap();
            let _first = connection(&pool).await.unwrap();

            superuser
                .batch_execute(&format!(
                    "ALTER DATABASE {} CONNECTION LIMIT 0",
                    database.name
                ))
                .await
                .unwrap();
            let refused = connection(&pool).await.unwrap_err();

            if without_setting {
                assert!(
                    matches!(refused, StoreError::NotAtTheSocket(_)),
                    "{refused:?}"
                );
            } else {
                assert!(matches!(refused, StoreError::Connect(_)), "{refused:?}");
            }
        }
    })
}

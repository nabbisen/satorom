use super::derive;
use crate::place::PlaceId;

#[test]
fn the_same_parts_always_give_the_same_identifier() {
    assert_eq!(
        derive(&["place", "a-source", "12"]),
        derive(&["place", "a-source", "12"])
    );
}

#[test]
fn the_boundary_between_parts_matters() {
    assert_ne!(derive(&["ab", "c"]), derive(&["a", "bc"]));
    assert_ne!(derive(&["a", "b"]), derive(&["a", "b", ""]));
    assert_ne!(derive(&["place", "x"]), derive(&["observation", "x"]));
}

#[test]
fn a_derived_identifier_carries_no_timestamp() {
    // Version 5: derived from a name by hashing.
    assert_eq!(derive(&["place", "a-source", "12"]).get_version_num(), 5);
}

#[test]
fn an_identifier_is_read_only_in_its_canonical_form() {
    let text = "3f0c1b7e-5a44-4a53-9d0c-2b8f6f0f8a11";
    let id: PlaceId = text.parse().unwrap();
    assert_eq!(id.to_string(), text);
    assert_eq!(PlaceId::from_uuid(id.as_uuid()), id);

    for refused in [
        "",
        "not-an-id",
        "3F0C1B7E-5A44-4A53-9D0C-2B8F6F0F8A11",
        "3f0c1b7e5a444a539d0c2b8f6f0f8a11",
        "{3f0c1b7e-5a44-4a53-9d0c-2b8f6f0f8a11}",
        "urn:uuid:3f0c1b7e-5a44-4a53-9d0c-2b8f6f0f8a11",
        " 3f0c1b7e-5a44-4a53-9d0c-2b8f6f0f8a11",
    ] {
        let error = refused.parse::<PlaceId>().unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("`{refused}` is not an identifier")
        );
    }
}

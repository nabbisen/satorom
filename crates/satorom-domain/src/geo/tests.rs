use super::{GeoError, LonLat};

#[test]
fn a_position_keeps_longitude_and_latitude_apart() {
    let tokyo_station = LonLat::new(139.767_125, 35.681_236).unwrap();
    assert!((tokyo_station.lon() - 139.767_125).abs() < f64::EPSILON);
    assert!((tokyo_station.lat() - 35.681_236).abs() < f64::EPSILON);
}

#[test]
fn values_outside_their_axis_are_refused() {
    assert_eq!(LonLat::new(180.1, 0.0), Err(GeoError::OutOfRange));
    assert_eq!(LonLat::new(0.0, 90.1), Err(GeoError::OutOfRange));
    assert_eq!(LonLat::new(f64::NAN, 35.0), Err(GeoError::OutOfRange));
    assert_eq!(LonLat::new(139.0, f64::INFINITY), Err(GeoError::OutOfRange));
    // Swapped axes are caught here only when the longitude is not a latitude.
    assert_eq!(
        LonLat::new(35.681_236, 139.767_125),
        Err(GeoError::OutOfRange)
    );
}

#[test]
fn the_limits_of_each_axis_are_accepted() {
    assert!(LonLat::new(-180.0, -90.0).is_ok());
    assert!(LonLat::new(180.0, 90.0).is_ok());
}

#[test]
fn positions_in_japan_are_recognized_from_wakkanai_to_yonaguni() {
    let wakkanai = LonLat::new(141.673, 45.415).unwrap();
    let yonaguni = LonLat::new(122.934, 24.449).unwrap();
    let minamitorishima = LonLat::new(153.980, 24.283).unwrap();
    assert!(wakkanai.is_within_japan());
    assert!(yonaguni.is_within_japan());
    assert!(minamitorishima.is_within_japan());
}

#[test]
fn typical_data_errors_fall_outside_japan() {
    let null_island = LonLat::new(0.0, 0.0).unwrap();
    let swapped_but_valid = LonLat::new(35.0, 35.0).unwrap();
    assert!(!null_island.is_within_japan());
    assert!(!swapped_but_valid.is_within_japan());
}

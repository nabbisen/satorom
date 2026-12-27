//! Positions on the earth.

#[cfg(test)]
mod tests;

/// A position in WGS 84, the coordinate system of `GeoJSON` and of the
/// official Japanese open datasets.
///
/// The order is longitude, then latitude, as in `GeoJSON`. The two are named
/// wherever they are written, because the opposite order is just as common.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LonLat {
    lon: f64,
    lat: f64,
}

impl LonLat {
    /// Makes a position from a longitude and a latitude in degrees.
    ///
    /// # Errors
    ///
    /// Returns [`GeoError::OutOfRange`] when a value is not a finite number
    /// within the range of its axis.
    pub fn new(lon: f64, lat: f64) -> Result<Self, GeoError> {
        let lon_ok = lon.is_finite() && (-180.0..=180.0).contains(&lon);
        let lat_ok = lat.is_finite() && (-90.0..=90.0).contains(&lat);
        if lon_ok && lat_ok {
            Ok(Self { lon, lat })
        } else {
            Err(GeoError::OutOfRange)
        }
    }

    /// The longitude in degrees, east positive.
    #[must_use]
    pub const fn lon(self) -> f64 {
        self.lon
    }

    /// The latitude in degrees, north positive.
    #[must_use]
    pub const fn lat(self) -> f64 {
        self.lat
    }

    /// Whether the position lies within the bounds of Japan.
    ///
    /// The bounds are a generous rectangle around the whole territory. The
    /// test exists to catch data errors, such as swapped axes or a position
    /// of zero, and says nothing about borders.
    #[must_use]
    pub fn is_within_japan(self) -> bool {
        (122.0..=154.0).contains(&self.lon) && (20.0..=46.0).contains(&self.lat)
    }
}

/// Why a position was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum GeoError {
    /// A coordinate is not a finite number within the range of its axis.
    #[error("the longitude must be within -180..=180 and the latitude within -90..=90")]
    OutOfRange,
}

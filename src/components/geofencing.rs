use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{GeolocationPosition, GeolocationCoordinates};
use std::f64::consts::PI;

const CAMPUS_LAT: f64 = -33.9173; // campus coordinates
const CAMPUS_LNG: f64 = 18.4217;  // campus coordinates
const GEOFENCE_RADIUS: f64 = 100.0; // Radius in meters

pub async fn verify_location() -> Result<bool, String> {
    let window = web_sys::window().unwrap();
    let navigator = window.navigator();
    let geolocation = navigator.geolocation().map_err(|_| "Geolocation not supported")?;

    let position_promise = JsFuture::from(
        geolocation
            .get_current_position()
            .map_err(|_| "Failed to get position")?
    ).await.map_err(|_| "Failed to get position")?;

    let position: GeolocationPosition = position_promise.unchecked_into();
    let coords: GeolocationCoordinates = position.coords();
    
    let distance = calculate_distance(
        coords.latitude(),
        coords.longitude(),
        CAMPUS_LAT,
        CAMPUS_LNG
    );

    Ok(distance <= GEOFENCE_RADIUS)
}

fn calculate_distance(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6371000.0; // Earth radius in meters
    let φ1 = lat1 * PI / 180.0;
    let φ2 = lat2 * PI / 180.0;
    let Δφ = (lat2 - lat1) * PI / 180.0;
    let Δλ = (lon2 - lon1) * PI / 180.0;

    let a = (Δφ / 2.0).sin() * (Δφ / 2.0).sin()
        + φ1.cos() * φ2.cos() * (Δλ / 2.0).sin() * (Δλ / 2.0).sin();
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    r * c // Distance in meters
}
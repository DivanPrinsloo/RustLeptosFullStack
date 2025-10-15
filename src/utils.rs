use leptos::wasm_bindgen::prelude::*;
use leptos::wasm_bindgen::JsCast;

#[derive(Debug, Clone, Copy)]
pub struct BrowserLocation {
    pub latitude: f64,
    pub longitude: f64,
    pub accuracy: Option<f64>,
}

#[cfg(target_arch = "wasm32")]
pub async fn get_current_location() -> Result<BrowserLocation, String> {
    use futures::channel::oneshot;
    use web_sys::console;

    console::log_1(&"🛰️ get_current_location() called".into());

    let window = web_sys::window().ok_or_else(|| {
        console::error_1(&"❌ No window object found".into());
        "No window available".to_string()
    })?;

    let navigator = window.navigator();

    let geolocation = navigator.geolocation().map_err(|_| {
        console::error_1(&"❌ Geolocation not supported".into());
        "Geolocation not supported".to_string()
    })?;

    console::log_1(&"✅ Geolocation API found".into());

    // Geolocation options
    let mut options = web_sys::PositionOptions::new();
    options.set_enable_high_accuracy(true);
    options.set_timeout(10_000);
    options.set_maximum_age(0);

    let (sender, receiver) = oneshot::channel();
    let sender = std::rc::Rc::new(std::cell::RefCell::new(Some(sender)));

    // ✅ Success callback
    let success_sender = sender.clone();
    let success_callback = Closure::once(move |position: web_sys::Position| {
        let coords = position.coords();
        if let Some(tx) = success_sender.borrow_mut().take() {
            let location = BrowserLocation {
                latitude: coords.latitude(),
                longitude: coords.longitude(),
                accuracy: Some(coords.accuracy()),
            };
            web_sys::console::log_1(&format!(
                "✅ Location retrieved: lat={}, lng={}",
                location.latitude, location.longitude
            ).into());
            let _ = tx.send(Ok(location));
        }
    });

    // ❌ Error callback
    let error_sender = sender.clone();
    let error_callback = Closure::once(move |error: web_sys::PositionError| {
        let msg = format!("❌ Browser error: {}", error.message());
        web_sys::console::error_1(&msg.clone().into());
        if let Some(tx) = error_sender.borrow_mut().take() {
            let _ = tx.send(Err(error.message()));
        }
    });

    // 📡 Request position
    console::log_1(&"📍 Requesting current position...".into());

    geolocation
        .get_current_position_with_error_callback(
            success_callback.as_ref().unchecked_ref(),
            Some(error_callback.as_ref().unchecked_ref()),
        )
        .map_err(|_| {
            console::error_1(&"❌ Failed to request position".into());
            "Failed to request position".to_string()
        })?;

    // Prevent closures from being dropped prematurely
    success_callback.forget();
    error_callback.forget();

    console::log_1(&"⌛ Awaiting position response...".into());

    // Await result
    receiver
        .await
        .map_err(|_| {
            console::error_1(&"⚠️ Location request cancelled".into());
            "Location request cancelled".to_string()
        })?
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn get_current_location() -> Result<BrowserLocation, String> {
    Err("Geolocation is only available in the browser".to_string())
}

/// ------------------------------------------------------------
/// 🌍 Utility function: Haversine Distance (in meters)
/// ------------------------------------------------------------
pub fn haversine_distance(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6371e3_f64; // Earth radius in meters
    let phi1 = lat1.to_radians();
    let phi2 = lat2.to_radians();
    let delta_phi = (lat2 - lat1).to_radians();
    let delta_lambda = (lon2 - lon1).to_radians();

    let a = (delta_phi / 2.0).sin().powi(2)
        + phi1.cos() * phi2.cos() * (delta_lambda / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    r * c // distance in meters
}

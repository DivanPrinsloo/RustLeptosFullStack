use leptos::prelude::*;
use leptos::wasm_bindgen::prelude::*;
use leptos::wasm_bindgen::JsCast;
use web_sys::{self, Window};
use crate::utils::{get_current_location, BrowserLocation, haversine_distance};

#[component]
pub fn LocationPermissionPage() -> impl IntoView {
    let (location, set_location) = signal(None::<BrowserLocation>);
    let (error, set_error) = signal(None::<String>);
    let (is_loading, set_is_loading) = signal(false);

    // Define your allowed area center and radius
    const TARGET_LAT: f64 = -33.932262;
    const TARGET_LON: f64 = 18.860587;
    const ALLOWED_RADIUS_METERS: f64 = 100.0;

    let handle_get_location = move |_| {
        set_is_loading.set(true);
        set_error.set(None);

        wasm_bindgen_futures::spawn_local(async move {
            match get_current_location().await {
                Ok(loc) => {
                    // Calculate distance from target
                    let distance = haversine_distance(
                        loc.latitude,
                        loc.longitude,
                        TARGET_LAT,
                        TARGET_LON,
                    );

                    if distance <= ALLOWED_RADIUS_METERS {
                        //  Within allowed area
                        set_location.set(Some(loc));
                        set_is_loading.set(false);

                        if let Some(window) = web_sys::window() {
                            let window_clone = window.clone();
                            let closure = Closure::<dyn FnMut()>::new(move || {
                                window_clone
                                    .location()
                                    .set_href("/student_details_page")
                                    .unwrap();
                            });
                            window
                                .set_timeout_with_callback_and_timeout_and_arguments_0(
                                    closure.as_ref().unchecked_ref(),
                                    3500,
                                )
                                .unwrap();
                            closure.forget();
                        }
                    } else {
                        // ❌ Outside permitted area
                        set_error.set(Some(format!(
                            "You are {:.1} m away from the permitted area (max 50 m).",
                            distance
                        )));
                        set_is_loading.set(false);
                    }
                }
                Err(e) => {
                    set_error.set(Some(e));
                    set_is_loading.set(false);
                }
            }
        });
    };

    let handle_retry = move |_| {
        web_sys::window().unwrap().location().reload().unwrap();
    };

    view! {
        <div style="
            width:100vw; 
            height:100vh; 
            display:flex; 
            justify-content:center; 
            align-items:center; 
            background:#e5e5e5;
        ">
            <div style="
                width:100%; 
                max-width:390px;   
                height:844px;      
                border-radius:32px; 
                background:#f5f5f5;
                box-shadow:0 4px 20px rgba(0,0,0,0.15);
                display:flex;
                flex-direction:column;
                justify-content:center;
                align-items:center;
                padding:24px;
                text-align:center;
            ">
                <h1 style="color: #5c1d3d; margin-bottom: 1rem;">
                    {"Location Permission"}
                </h1>

                <p style="color: #666; margin-bottom: 2rem;">
                    {"Allow Attendify to access your location for attendance verification."}
                </p>

                <div>
    {move || {
        if is_loading.get() {
            Some(view! {
                <div>{"Loading..."}</div>
            })
        } else if let Some(err) = error.get() {
            Some(view! {
                <div>
                    <p style="color: red; margin-bottom: 1rem;">
                        {format!("Error: {}", err)}
                    </p>
                    <button
                        on:click=handle_retry
                        style="
                            background-color: #f4a460;
                            color: white;
                            border: none;
                            padding: 0.5rem 1rem;
                            border-radius: 4px;
                            cursor: pointer;
                        "
                    >
                        {"Reload & Retry"}
                    </button>
                </div>
            })
        } else {
            Some(view! {
                <div>
                    <button
                        on:click=handle_get_location
                        style="
                            background-color: #5c1d3d;
                            color: white;
                            border: none;
                            padding: 0.5rem 1rem;
                            border-radius: 4px;
                            cursor: pointer;
                        "
                    >
                        {"Get My Location"}
                    </button>
                </div>
            })
        }
    }}
</div>

                {move || if let Some(loc) = location.get() {
                    view! {
                        <p style="color: #666; margin-top: 1rem;">
                            {"✅ Location verified within allowed area!"}
                            <br/>
                            {format!("Your position: ({:.6}, {:.6})", loc.latitude, loc.longitude)}
                        </p>
                    }
                } else {
                    view! { <p style="display: none;">{""}</p> }
                }}
            </div>
        </div>
    }
}

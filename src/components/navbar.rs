use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};
use web_sys::window;
use leptos::task::spawn_local;
use gloo_timers::future::TimeoutFuture;
use std::time::Duration;

#[component]
pub fn NavBar() -> impl IntoView {
    // Signal to track dropdown visibility
    let (dropdown_open, set_dropdown_open) = signal(false);
    let toggle_dropdown = move |_| set_dropdown_open.update(|open| *open = !*open);

    // Lecturer name signal
    let (lecturer_name, set_lecturer_name) = signal(String::from("Lecturer"));
    let navigate = use_navigate();
    let location = use_location();

    //  (WASM32)
    #[cfg(target_arch = "wasm32")]
    {
        spawn_local({
            let set_lecturer_name = set_lecturer_name.clone();
            async move {
                for attempt in 0..5 {
                    if let Some(win) = window() {
                        if let Ok(Some(storage)) = win.local_storage() {
                            if let Ok(Some(name)) = storage.get_item("user_name") {
                                leptos::logging::log!(
                                    "✅ Loaded user_name from localStorage on attempt {}: {}",
                                    attempt,
                                    name
                                );
                                set_lecturer_name.set(name);
                                return;
                            }
                        }
                    }
                    leptos::logging::log!("⏳ Retrying localStorage read... attempt {}", attempt + 1);
                    TimeoutFuture::new(Duration::from_millis(200).as_millis() as u32).await;
                }
                leptos::logging::log!("⚠️ No user_name found after retries");
            }
        });
    }

    //  Logout handler
    let handle_logout = {
        let navigate = navigate.clone();
        let set_lecturer_name = set_lecturer_name.clone();
        move |_| {
            if let Some(win) = window() {
                if let Ok(Some(storage)) = win.local_storage() {
                    storage.remove_item("user_name").ok();
                    storage.remove_item("user_type").ok();
                    storage.remove_item("user_email").ok();
                }
            }
            leptos::logging::log!("👋 User logged out — localStorage cleared");
            set_lecturer_name.set("Lecturer".to_string());
            navigate("/login", Default::default());
        }
    };

    view! {
        <nav class="navbar">
            <ul class="nav-links-list">
                <li class=move || {
                    let path = location.pathname.get();
                    format!(
                        "nav-item {}",
                        if path == "/modules" || path.starts_with("/modules/") { "active" } else { "" }
                    )
                }>
                    <a href="/modules" class="nav-link">"Modules"</a>
                </li>

                <li class=move || {
                    let path = location.pathname.get();
                    format!(
                        "nav-item {}",
                        if path == "/attendance" || path.starts_with("/attendance/") { "active" } else { "" }
                    )
                }>
                    <a href="/attendance" class="nav-link">"Attendance"</a>
                </li>

                <li class=move || {
                    let path = location.pathname.get();
                    format!(
                        "nav-item {}",
                        if path == "/calendar" || path.starts_with("/calendar/") { "active" } else { "" }
                    )
                }>
                    <a href="/calendar" class="nav-link">"Schedule"</a>
                </li>
            </ul>

            <div class="dropdown-container" style="display:flex;align-items:center;gap:0.8rem;">
                {/*  Show signed-in lecturer name */}
                <span style="color:white;font-size:18px;font-weight:600;font-family:'Segoe UI',sans-serif;">
                    {move || lecturer_name.get()}
                </span>

                <button on:click=toggle_dropdown class="profile-button" style="background:none;border:none;cursor:pointer;">
                    <svg xmlns="http://www.w3.org/2000/svg" width="40" height="40" viewBox="0 0 24 24">
                        <circle cx="12" cy="12" r="12" fill="#ddd"/>
                        <circle cx="12" cy="9" r="3" fill="#555"/>
                        <path d="M12 13c-3 0-5.5 2-5.5 4v1h11v-1c0-2-2.5-4-5.5-4z" fill="#555"/>
                    </svg>
                </button>

                {move || {
                    //  clone the handler INSIDE the reactive closure
                    let handle_logout = handle_logout.clone();

                    if dropdown_open.get() {
                        view! {
                            <div class="dropdown-menu">
                                <a href="/profile" class="dropdown-item dropdown-item-divider">"Profile"</a>
                                <a href="#" on:click=handle_logout class="dropdown-item">"Logout"</a>
                            </div>
                        }.into_any()
                    } else {
                        view! { <div class="dropdown-menu dropdown-hidden"></div> }.into_any()
                    }
                }}
            </div>
        </nav>
    }
}

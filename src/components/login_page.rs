use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use serde::{Serialize, Deserialize};
use crate::routes::auth::CheckUserExists;
use web_sys::window;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginResponse {
    pub success: bool,
    pub message: String,
    pub user_type: Option<String>,
    pub full_name: Option<String>, 
}

#[component]
pub fn LoginPage() -> impl IntoView {
    leptos::logging::log!("Rendering LoginPage component");

    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (remember_device, set_remember_device) = signal(false);
    let (signin_error, set_signin_error) = signal(Option::<String>::None);
    let (is_loading, set_is_loading) = signal(false);

    let navigate = use_navigate();
    let check_action = ServerAction::<CheckUserExists>::new();

    // Handle submit button
    let handle_submit = {
        let check_action = check_action.clone();
        let navigate = navigate.clone();

        move |_| {
            if email.get().is_empty() || password.get().is_empty() {
                set_signin_error.set(Some("Please fill in all fields".to_string()));
                return;
            }

            // Start loading animation
            set_is_loading.set(true);

            // Run the CheckUserExists server function
            check_action.dispatch(CheckUserExists {
                email: email.get(),
                password: password.get(),
            });
        }
    };

    // Handle forgot password click
    let navigate_clone = navigate.clone();
    let handle_forgot_password = move |ev: web_sys::MouseEvent| {
        ev.prevent_default();
        navigate_clone("/reset-password", Default::default());
    };

    // Handle create account click
    let navigate_clone2 = navigate.clone();
    let handle_create_account_click = move |_| {
        navigate_clone2("/create-account", Default::default());
    };

  {
    let check_action = check_action.clone();
    let navigate = use_navigate();

    Effect::new(move |_| {
        if let Some(Ok(response)) = check_action.value().get() {
            leptos::logging::log!("✅ Received login response: {:?}", response);

            if response.success {
                if let Some(user_type) = &response.user_type {
                    leptos::logging::log!("✅ Login success, user_type = {}", user_type);

                    // Save to localStorage (CSR)
                    if let Some(win) = web_sys::window() {
                        if let Ok(Some(storage)) = win.local_storage() {
                            // Store full_name (first name + surname) in localStorage
                            if let Some(name) = &response.full_name {
                                storage.set_item("user_name", name).ok();
                            } else {
                                storage.set_item("user_name", "Lecturer").ok();
                            }
                            storage.set_item("user_type", user_type).ok();
                            leptos::logging::log!("💾 Stored user_name and user_type in localStorage");
                        }
                    }

                    //  Navigate based on role
                    match user_type.as_str() {
                        "lecturer" => {
                            leptos::logging::log!("➡️ Redirecting to /modules");
                            navigate("/modules", Default::default());
                        }
                        "student" => {
                            leptos::logging::log!("➡️ Redirecting to /student");
                            navigate("/student", Default::default());
                        }
                        _ => {
                            leptos::logging::log!("⚠️ Unknown user type: {}", user_type);
                        }
                    }
                }
            } else {
                leptos::logging::log!("❌ Login failed: {}", response.message);
            }
        }
    });
}



    view! {
        <div class="auth-container">
            <div class="decorative-shape"></div>

            <a href="/modules" class="logo-link">
                <img src="/attendify_logo.png" alt="Attendify Logo" class="logo"/>
            </a>

            <div class="header-section">
                <h1 class="main-title">"Welcome to Attendify"</h1>
                <p class="subtitle">"Map Your Way to Better Attendance"</p>
            </div>

            <div class="content-wrapper">
                <div class="auth-card">
                    <h2 class="card-title">"Sign In"</h2>

                    {move || signin_error.get().map(|err| view! {
                        <div class="error-message">{err}</div>
                    })}

                    <div class="form-group">
                        <label class="form-label">"Email"</label>
                        <input
                            type="email"
                            placeholder="Enter your email"
                            class="form-input"
                            prop:value=move || email.get()
                            on:input=move |e| {
                                set_email.set(event_target_value(&e));
                                set_signin_error.set(None);
                            }
                            disabled=move || is_loading.get()
                        />
                    </div>

                    <div class="form-group">
                        <label class="form-label">"Password"</label>
                        <input
                            type="password"
                            placeholder="Enter your password"
                            class="form-input"
                            prop:value=move || password.get()
                            on:input=move |e| {
                                set_password.set(event_target_value(&e));
                                set_signin_error.set(None);
                            }
                            disabled=move || is_loading.get()
                        />
                    </div>

                    <div class="forgot-password-wrapper">
                        <a href="#" on:click=handle_forgot_password class="forgot-password-link">
                            "Forgot password?"
                        </a>
                    </div>

                    <div class="checkbox-wrapper">
                        <input
                            type="checkbox"
                            id="remember"
                            class="checkbox-input"
                            prop:checked=move || remember_device.get()
                            on:change=move |e| set_remember_device.set(event_target_checked(&e))
                            disabled=move || is_loading.get()
                        />
                        <label for="remember" class="checkbox-label">
                            "Remember this device for 30 days?"
                        </label>
                    </div>

                    //  Success or error message
                    {move || match check_action.value().get() {
                        Some(Ok(response)) => {
                            if response.success {
                                view! {
                                    <div style="margin-bottom:16px; padding:12px; background:#d4edda;
                                                color:#155724; border:1px solid #c3e6cb; border-radius:8px;">
                                        {response.message}
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <div style="margin-bottom:16px; padding:12px; background:#f8d7da;
                                                color:#721c24; border:1px solid #f5c6cb; border-radius:8px;">
                                        {response.message}
                                    </div>
                                }.into_any()
                            }
                        }
                        Some(Err(e)) => view! {
                            <div style="margin-bottom:16px; padding:12px; background:#f8d7da;
                                        color:#721c24; border:1px solid #f5c6cb; border-radius:8px;">
                                {format!("Error: {}", e)}
                            </div>
                        }.into_any(),
                        None => view! { <span></span> }.into_any()
                    }}

                    <button
                        on:click=handle_submit
                        disabled=move || check_action.pending().get()
                        style="width:100%; padding:14px; border:none; border-radius:12px;
                               background:#6d0026; color:white; font-size:20px; font-weight:600;
                               cursor:pointer; box-shadow:0 4px 12px rgba(109,0,38,0.3);">
                        {move || if check_action.pending().get() { "Signing In..." } else { "Sign In" }}
                    </button>

                    <div class="divider">
                        <p class="divider-text">"Don't have an account?"</p>
                        <button on:click=handle_create_account_click class="btn-secondary">
                            "Create Account"
                        </button>
                    </div>
                </div>
            </div>
        </div>
    }
}
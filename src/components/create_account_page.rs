use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use crate::routes::auth::RegisterLecturer;
use leptos::prelude::ServerAction;
use wasm_bindgen_futures::spawn_local;


#[component]
pub fn CreateAccountPage() -> impl IntoView {
    // State signals for form inputs and status
    let (name, set_name) = signal(String::new());
    let (surname, set_surname) = signal(String::new());
    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (confirm_password, set_confirm_password) = signal(String::new());
    let (accept_terms, set_accept_terms) = signal(false);
    let (create_error, set_create_error) = signal(Option::<String>::None);
    let (is_loading, set_is_loading) = signal(false);

    let (success_message, set_success_message) = signal(Option::<String>::None);


    let navigate = use_navigate();
    let register_action = ServerAction::<RegisterLecturer>::new();


    //  Handle "Create Account" button click
    let handle_create_account = {
        let register_action = register_action.clone();
        let set_create_error = set_create_error.clone();
        let set_is_loading = set_is_loading.clone();
        let accept_terms = accept_terms.clone();
        let name = name.clone();
        let surname = surname.clone();
        let email = email.clone();
        let password = password.clone();
        let confirm_password = confirm_password.clone();

        move |_| {
            set_create_error.set(None);

            let name_val = name.get_untracked();
            let surname_val = surname.get_untracked();
            let email_val = email.get_untracked();
            let password_val = password.get_untracked();
            let confirm_val = confirm_password.get_untracked();

            if name_val.trim().is_empty() {
                set_create_error.set(Some("Name is required".to_string()));
                return;
            }
            if surname_val.trim().is_empty() {
                set_create_error.set(Some("Surname is required".to_string()));
                return;
            }
            if email_val.trim().is_empty() {
                set_create_error.set(Some("Email is required".to_string()));
                return;
            }
            if !email_val.contains('@') || !email_val.contains('.') {
                set_create_error.set(Some("Please enter a valid email address".to_string()));
                return;
            }
            if password_val.len() < 8 {
                set_create_error.set(Some("Password must be at least 8 characters".to_string()));
                return;
            }
            let has_uppercase = password_val.chars().any(|c| c.is_uppercase());
            let has_lowercase = password_val.chars().any(|c| c.is_lowercase());
            let has_digit = password_val.chars().any(|c| c.is_numeric());
            if !has_uppercase || !has_lowercase || !has_digit {
                set_create_error.set(Some(
                    "Password must contain uppercase, lowercase, and a number".to_string(),
                ));
                return;
            }
            if password_val != confirm_val {
                set_create_error.set(Some("Passwords do not match".to_string()));
                return;
            }
            if !accept_terms.get_untracked() {
                set_create_error.set(Some(
                    "You must agree to the Terms of Services to create an account.".to_string(),
                ));
                return;
            }

            // --- Dispatch Server Action ---
            set_is_loading.set(true);
            register_action.dispatch(RegisterLecturer {
                name: name_val,
                surname: surname_val,
                email: email_val,
                password: password_val,
            });
        }
    };

    //  Back to Login navigation
    let navigate_clone2 = navigate.clone();
    let handle_back_to_login = move |_| {
        navigate_clone2("/login", Default::default());
    };

    // Handle server response
    {
    let register_action = register_action.clone();
    let navigate = navigate.clone();
    let set_is_loading = set_is_loading.clone();
    let set_create_error = set_create_error.clone();
    let set_success_message = set_success_message.clone();

    Effect::new(move |_| {
        if let Some(resp) = register_action.value().get() {
            match resp {
                Ok(msg) => {
                    leptos::logging::log!("✅ Account created: {}", msg);
                    set_is_loading.set(false);
                    set_success_message.set(Some("Account created successfully!".to_string()));

                    //  Delay 1 second before redirecting to OTP verification
                    let navigate_clone = navigate.clone();
                    spawn_local(async move {
                        leptos::logging::log!("⏳ Redirecting to OTP verification page...");
                        gloo_timers::future::sleep(std::time::Duration::from_secs(1)).await;
                        navigate_clone("/lecturer_otp_page", Default::default());
                    });

                }
                Err(err) => {
                    leptos::logging::log!("❌ Registration failed: {}", err);
                    set_is_loading.set(false);
                    set_create_error.set(Some(format!("Error: {}", err)));
                }
            }
        }
    });



  
    //  View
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
                <div class="auth-card create-account-card">
                    <button on:click=handle_back_to_login class="back-button">"←"</button>
                    <h2 class="card-title">"Create Account"</h2>

                    {move || success_message.get().map(|msg| view! {
                        <div class="success-message">{msg}</div>
                    })}

                    {move || create_error.get().map(|err| view! {
                        <div class="error-message">{err}</div>
                    })}

                    <div class="form-row">
                        <div class="form-group-half">
                            <label class="form-label">"Name"</label>
                            <input
                                type="text"
                                placeholder="First name"
                                class="form-input"
                                prop:value=move || name.get()
                                on:input=move |e| set_name.set(event_target_value(&e))
                                disabled=move || is_loading.get()
                            />
                        </div>

                        <div class="form-group-half">
                            <label class="form-label">"Surname"</label>
                            <input
                                type="text"
                                placeholder="Last name"
                                class="form-input"
                                prop:value=move || surname.get()
                                on:input=move |e| set_surname.set(event_target_value(&e))
                                disabled=move || is_loading.get()
                            />
                        </div>
                    </div>

                    <div class="form-group">
                        <label class="form-label">"Email"</label>
                        <input
                            type="email"
                            placeholder="studentnumber@unidomain.com"
                            class="form-input"
                            prop:value=move || email.get()
                            on:input=move |e| set_email.set(event_target_value(&e))
                            disabled=move || is_loading.get()
                        />
                    </div>

                    <div class="form-group">
                        <label class="form-label">"Password"</label>
                        <input
                            type="password"
                            placeholder="Create a password (min. 8 characters)"
                            class="form-input"
                            prop:value=move || password.get()
                            on:input=move |e| set_password.set(event_target_value(&e))
                            disabled=move || is_loading.get()
                        />
                        <p class="password-hint">"Must contain uppercase, lowercase, and a number"</p>
                    </div>

                    <div class="form-group">
                        <label class="form-label">"Confirm Password"</label>
                        <input
                            type="password"
                            placeholder="Confirm your password"
                            class="form-input"
                            prop:value=move || confirm_password.get()
                            on:input=move |e| set_confirm_password.set(event_target_value(&e))
                            disabled=move || is_loading.get()
                        />
                    </div>

                    <div class="terms-acceptance-wrapper">
                        <input
                            type="checkbox"
                            id="accept_terms"
                            class="form-checkbox"
                            prop:checked=accept_terms
                            on:change=move |e| set_accept_terms.set(event_target_checked(&e))
                            disabled=move || is_loading.get()
                        />
                        <label for="accept_terms" class="form-label-inline">
                            "I agree to the "
                            <a
                                href="/terms-and-conditions"
                                class="terms-link-inline"
                                on:click=|e| e.stop_propagation()
                                target="_blank"
                            >
                                "Terms of Services"
                            </a>
                        </label>
                    </div>

                    <button
                        on:click=handle_create_account
                        disabled=move || is_loading.get()
                        class=move || if is_loading.get() {
                            "btn-primary btn-loading create-account-btn"
                        } else {
                            "btn-primary create-account-btn"
                        }
                    >
                        {move || if is_loading.get() { "Creating Account..." } else { "Create Account" }}
                    </button>
                </div>
            </div>
        </div>
    }
}
}

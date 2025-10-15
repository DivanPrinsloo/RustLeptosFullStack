use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use web_sys::window;
use crate::routes::auth::UpdateLecturerPassword;

#[component]
pub fn ResetPasswordPage() -> impl IntoView {
    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (confirm_password, set_confirm_password) = signal(String::new());
    let (show_password, set_show_password) = signal(false);
    let (show_confirm_password, set_show_confirm_password) = signal(false);
    let (error_message, set_error_message) = signal(Option::<String>::None);
    let (success_message, set_success_message) = signal(false);
    let (is_loading, set_is_loading) = signal(false);

    let navigate = use_navigate();
    let update_action = ServerAction::<UpdateLecturerPassword>::new();

    // --- Handle password change ---
    let handle_reset_password = {
        let email = email.clone();
        let password = password.clone();
        let confirm_password = confirm_password.clone();
        let set_error_message = set_error_message.clone();
        let set_success_message = set_success_message.clone();
        let set_is_loading = set_is_loading.clone();
        let update_action = update_action.clone();

        move |_| {
            set_error_message.set(None);

            let email_val = email.get();
            let password_val = password.get();
            let confirm_val = confirm_password.get();

            if email_val.is_empty() {
                set_error_message.set(Some("Email is required".to_string()));
                return;
            }

            if password_val.is_empty() {
                set_error_message.set(Some("Password is required".to_string()));
                return;
            }

            if password_val.len() < 8 {
                set_error_message.set(Some("Password must be at least 8 characters".to_string()));
                return;
            }

            if confirm_val.is_empty() {
                set_error_message.set(Some("Please confirm your password".to_string()));
                return;
            }

            if password_val != confirm_val {
                set_error_message.set(Some("Passwords do not match".to_string()));
                return;
            }

            //  Store email to localStorage for next time
            if let Some(win) = window() {
                if let Ok(Some(storage)) = win.local_storage() {
                    let _ = storage.set_item("user_email", &email_val);
                }
            }

            set_is_loading.set(true);

            leptos::task::spawn_local(async move {
                leptos::logging::log!("🔄 Attempting password update for lecturer...");

                update_action.dispatch(UpdateLecturerPassword {
                    email: email_val,
                    new_password: password_val.clone(),
                });

                leptos::logging::log!("✅ Lecturer password update dispatched");

                set_is_loading.set(false);
                set_success_message.set(true);
            });
        }
    };

    let navigate_clone2 = navigate.clone();
    let handle_back = move |_| navigate_clone2("/login", Default::default());

    // --- UI ---
    view! {
        <div style="width:100vw; height:100vh; position:fixed; top:0; left:0;
            background: linear-gradient(to bottom, #C9AE7C 0%, #E6DDC4 50%, #9E6767 100%);
            overflow:hidden; font-family:'Inter', sans-serif;">

            <div style="position:absolute; bottom:-100px; right:-100px; width:400px; height:400px; 
                background:rgba(201, 174, 124, 0.15);
                transform:rotate(45deg); border-radius:30px; z-index:0;"></div>

            <a href="/login" style="position:absolute; top:40px; left:40px; z-index:3; text-decoration:none;">
                <img 
                    src="/attendify_logo.png" 
                    alt="Attendify Logo"
                    style="width:140px; height:auto; filter:drop-shadow(0 4px 12px rgba(0,0,0,0.2));"
                />
            </a>

            <div style="position:absolute; top:80px; left:0; right:0; text-align:center; z-index:3;">
                <h1 style="font-size:72px; font-weight:bold; color:#6d0026; margin:0; 
                    text-shadow:3px 3px 6px rgba(255,255,255,0.7); letter-spacing:1px; font-family:serif;">
                    "Welcome to Attendify"
                </h1>
                <p style="font-size:28px; color:#1a1a1a; margin-top:12px; font-weight:500;
                    text-shadow:2px 2px 4px rgba(255,255,255,0.8); font-family:'Inter', sans-serif;">
                    "Map Your Way to Better Attendance"
                </p>
            </div>

            <div style="position:absolute; top:0; left:0; width:100%; height:100%; 
                display:flex; justify-content:center; align-items:center; z-index:2; padding-top:120px;">
                
                <div style="background:rgba(255,255,255,0.95); border-radius:20px; padding:40px; 
                    box-shadow:0 20px 40px rgba(0,0,0,0.2);
                    backdrop-filter:blur(10px);
                    max-width:500px; width:90%; border:1px solid rgba(255,255,255,0.5);
                    font-family:'Inter', sans-serif; position:relative;">

                    <button
                        on:click=handle_back
                        style="position:absolute; top:20px; left:20px; background:none; border:none; 
                            font-size:28px; cursor:pointer; color:#6d0026; padding:0; 
                            display:flex; align-items:center; transition:transform 0.2s;"
                        onmouseover="this.style.transform='translateX(-4px)'"
                        onmouseout="this.style.transform='translateX(0)'"
                    >
                        "←"
                    </button>

                    <div style="margin-top:20px;">
                        <h2 style="color:#6d0026; font-size:24px; font-weight:700; margin-bottom:8px; text-align:center;">
                            "Set a New Password"
                        </h2>
                        <p style="font-size:16px; color:#666; text-align:center; margin-bottom:32px;">
                            "Create a new password that differs from your previous one"
                        </p>

                        {move || error_message.get().map(|err| view! {
                            <div style="background:#fee; border:1px solid #fcc; color:#c33; padding:12px; 
                                border-radius:8px; margin-bottom:20px; font-size:15px; text-align:center;">
                                {err}
                            </div>
                        })}

                        //   EMAIL FIELD
                        <div style="margin-bottom:24px;">
                            <label style="display:block; font-size:18px; color:#333; margin-bottom:8px; font-weight:600;">
                                "Lecturer Email"
                            </label>
                            <input
                                type="email"
                                placeholder="Enter your registered email"
                                prop:value=move || email.get()
                                on:input=move |e| set_email.set(event_target_value(&e))
                                style="width:100%; padding:14px; border-radius:12px; border:1px solid #ddd;
                                       font-size:16px; background:#f8f8f8; box-sizing:border-box;"
                            />
                        </div>

                        // Password field
                        <div style="margin-bottom:24px;">
                            <label style="display:block; font-size:18px; color:#333; margin-bottom:8px; font-weight:600;">
                                "New Password"
                            </label>
                            <div style="position:relative;">
                                <input
                                    type=move || if show_password.get() { "text" } else { "password" }
                                    placeholder="Enter new password"
                                    prop:value=move || password.get()
                                    on:input=move |e| {
                                        set_password.set(event_target_value(&e));
                                        set_error_message.set(None);
                                    }
                                    disabled=move || is_loading.get()
                                    style="width:100%; padding:14px 50px 14px 16px; border:1px solid #ddd; 
                                        border-radius:12px; font-size:16px; background:#f8f8f8; box-sizing:border-box;"
                                />
                                <button
                                    on:click=move |ev| {
                                        ev.prevent_default();
                                        set_show_password.set(!show_password.get());
                                    }
                                    style="position:absolute; right:14px; top:50%; transform:translateY(-50%); 
                                        background:none; border:none; cursor:pointer; padding:4px;"
                                >
                                    {move || if show_password.get() { "👁" } else { "👁‍🗨" }}
                                </button>
                            </div>
                        </div>

                        // Confirm Password
                        <div style="margin-bottom:32px;">
                            <label style="display:block; font-size:18px; color:#333; margin-bottom:8px; font-weight:600;">
                                "Confirm Password"
                            </label>
                            <div style="position:relative;">
                                <input
                                    type=move || if show_confirm_password.get() { "text" } else { "password" }
                                    placeholder="Confirm new password"
                                    prop:value=move || confirm_password.get()
                                    on:input=move |e| {
                                        set_confirm_password.set(event_target_value(&e));
                                        set_error_message.set(None);
                                    }
                                    disabled=move || is_loading.get()
                                    style=move || format!(
                                        "width:100%; padding:14px 50px 14px 16px; border-radius:12px; \
                                        font-size:16px; background:#f8f8f8; box-sizing:border-box; border:2px solid {};",
                                        if !confirm_password.get().is_empty() && password.get() != confirm_password.get() {
                                            "#ff6b6b"
                                        } else {
                                            "#ddd"
                                        }
                                    )
                                />
                                <button
                                    on:click=move |ev| {
                                        ev.prevent_default();
                                        set_show_confirm_password.set(!show_confirm_password.get());
                                    }
                                    style="position:absolute; right:14px; top:50%; transform:translateY(-50%); 
                                        background:none; border:none; cursor:pointer; padding:4px;"
                                >
                                    {move || if show_confirm_password.get() { "👁" } else { "👁‍🗨" }}
                                </button>
                            </div>
                        </div>

                        <button
                            on:click=handle_reset_password
                            disabled=move || is_loading.get()
                            style=move || format!(
                                "width:100%; padding:16px; border:none; border-radius:12px; \
                                color:white; font-size:18px; font-weight:700; \
                                cursor:pointer; box-shadow:0 4px 12px rgba(109,0,38,0.4); \
                                transition:all 0.2s; {}",
                                if is_loading.get() {
                                    "background:#999; cursor:not-allowed;"
                                } else {
                                    "background:#6d0026;"
                                }
                            )>
                            {move || if is_loading.get() { "Resetting Password..." } else { "Reset Password" }}
                        </button>

                        //  Popup success message
                        {move || {
                            success_message.get().then_some(view! {
                                <div style="position:absolute;bottom:80px;left:50%;transform:translateX(-50%);
                                            width:90%;padding:1rem;background:#e6ffed;border:1px solid #4caf50;border-radius:8px;
                                            color:#2e7d32;font-weight:bold;font-size:1.1rem;
                                            box-shadow:0 2px 10px rgba(0,0,0,0.15);text-align:center;">
                                    <button
                                        on:click={{
                                            let nav = navigate.clone();
                                            move |_| nav("/login", Default::default())
                                        }}
                                        style="position:absolute;top:6px;right:10px;background:none;border:none;
                                               font-size:16px;cursor:pointer;color:#333;"
                                    >
                                        "✖"
                                    </button>
                                    "✅ Password successfully changed!"
                                </div>
                            })
                        }}
                    </div>
                </div>
            </div>
        </div>
    }
}

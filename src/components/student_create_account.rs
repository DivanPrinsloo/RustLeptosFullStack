use leptos::*;
use leptos::prelude::*;

#[component]
pub fn StudentCreateAccountPage() -> impl IntoView {
    let (first_name, set_first_name) = signal(String::new());
    let (last_name, set_last_name) = signal(String::new());
    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (confirm_password, set_confirm_password) = signal(String::new());
    let (terms_accepted, set_terms_accepted) = signal(false);
    let (error, set_error) = signal(String::new());
    let (active_tab, set_active_tab) = signal("create");

    // Updated handle_create_account function with web_sys navigation
    let handle_create_account = move |_| {
        set_error.set(String::new());
        
        // Validation logic
        if first_name.get().trim().is_empty() {
            set_error.set("First name is required".to_string());
            return;
        }
        
        if last_name.get().trim().is_empty() {
            set_error.set("Last name is required".to_string());
            return;
        }
        
        if email.get().trim().is_empty() {
            set_error.set("Email is required".to_string());
            return;
        }
        
        if !email.get().contains('@') {
            set_error.set("Please enter a valid email address".to_string());
            return;
        }
        
        if password.get().trim().is_empty() {
            set_error.set("Password is required".to_string());
            return;
        }
        
        if password.get().len() < 6 {
            set_error.set("Password must be at least 6 characters".to_string());
            return;
        }
        
        if password.get() != confirm_password.get() {
            set_error.set("Passwords do not match".to_string());
            return;
        }
        
        if !terms_accepted.get() {
            set_error.set("Please accept the terms of service".to_string());
            return;
        }

        // If all validations pass, navigate to OTP page using web_sys
        if let Some(window) = web_sys::window() {
            if let Err(_) = window.location().set_href("/student_otp_page") {
                set_error.set("Navigation failed. Please try again.".to_string());
            }
        } else {
            set_error.set("Navigation not supported in this browser.".to_string());
        }
    };

    view! {
        <div style="
            width:100vw; height:100vh;
            display:flex; justify-content:center; align-items:center;
            background:#e5e5e5;
        ">
            <div style="
                width:100%; max-width:390px; height:844px;
                border-radius:32px; background:#fff;
                box-shadow:0 8px 24px rgba(0,0,0,0.2);
                display:flex; flex-direction:column;
                overflow:hidden;
            ">

                // Banner with logo - slightly increased height
                <div style="
                    width:100%; height:200px;
                    background-image:url(/banner3.jpg);
                    background-size:cover;
                    background-position:center;
                    position:relative;
                    flex-shrink:0;
                ">
                    <div style="position:absolute; top:0; left:0; width:100%; height:100%;
                        background:rgba(255,255,255,0.4);"></div>

                    <div style="
                        position:absolute;
                        top:50%; left:50%; transform:translate(-50%, -50%);
                        display:flex; justify-content:center; align-items:center;
                    ">
                       
                    </div>
                </div>

                // Main Content 
                <div style="
                    flex:1;
                    display:flex;
                    flex-direction:column;
                    padding:20px;
                    overflow-y:auto;
                ">

                    // Title section 
                    <div style="text-align:center; margin-bottom:20px;">
                        <h1 style="font-size:28px; font-weight:700; color:#8b6914; margin:0;">
                            "Welcome to Attendify"
                        </h1>
                        <p style="font-size:17px; color:#444; margin-top:6px;">
                            "Map Your Way to Better Attendance"
                        </p>
                    </div>

                    // Tabs 
                    <div style="display:flex; justify-content:center; gap:12px; margin-bottom:20px;">
                        <button
                            on:click=move |_| {
                                if let Some(window) = web_sys::window() {
                                    let _ = window.location().set_href("/student_login_page");
                                }
                            }
                            style=move || format!(
                                "padding:8px 18px; border-radius:20px; border:none; font-size:15px; cursor:pointer; {}",
                                if active_tab.get() == "signin" {
                                    "background:#f0f0f0; font-weight:600;"
                                } else {
                                    "background:transparent; color:#666;"
                                }
                            )
                        >
                            "Sign In"
                        </button>
                        <button
                            on:click=move |_| set_active_tab.set("create")
                            style=move || format!(
                                "padding:8px 18px; border-radius:20px; border:none; font-size:15px; cursor:pointer; {}",
                                if active_tab.get() == "create" {
                                    "background:#f0f0f0; font-weight:600;"
                                } else {
                                    "background:transparent; color:#666;"
                                }
                            )
                        >
                            "Create Account"
                        </button>
                    </div>

                    // Create Account Form
                    <div style="width:100%; max-width:320px; margin:0 auto;">

                        // Name fields row 
                        <div style="display:flex; gap:8px; margin-bottom:16px;">
                            <div style="flex:1;">
                                <label style="font-size:15px; color:#333; font-weight:500;">"First Name"</label>
                                <input
                                    type="text"
                                    placeholder="John"
                                    prop:value=move || first_name.get()
                                    on:input=move |ev| {
                                        set_first_name.set(event_target_value(&ev));
                                        set_error.set(String::new());
                                    }
                                    style="
                                        width:100%; padding:12px; margin:6px 0 0 0;
                                        border:none; border-radius:22px; background:#f5f5f5;
                                        font-size:15px; outline:none; box-sizing:border-box;
                                    "
                                />
                            </div>
                            <div style="flex:1;">
                                <label style="font-size:15px; color:#333; font-weight:500;">"Last Name"</label>
                                <input
                                    type="text"
                                    placeholder="James"
                                    prop:value=move || last_name.get()
                                    on:input=move |ev| {
                                        set_last_name.set(event_target_value(&ev));
                                        set_error.set(String::new());
                                    }
                                    style="
                                        width:100%; padding:12px; margin:6px 0 0 0;
                                        border:none; border-radius:22px; background:#f5f5f5;
                                        font-size:15px; outline:none; box-sizing:border-box;
                                    "
                                />
                            </div>
                        </div>

                        // Email field 
                        <label style="font-size:15px; color:#333; font-weight:500;">"University Email"</label>
                        <input
                            type="email"
                            placeholder="J.attendee@domain.co.za"
                            prop:value=move || email.get()
                            on:input=move |ev| {
                                set_email.set(event_target_value(&ev));
                                set_error.set(String::new());
                            }
                            style="
                                width:100%; padding:12px; margin:6px 0 16px 0;
                                border:none; border-radius:22px; background:#f5f5f5;
                                font-size:15px; outline:none; box-sizing:border-box;
                            "
                        />

                        // Password field 
                        <label style="font-size:15px; color:#333; font-weight:500;">"Password"</label>
                        <input
                            type="password"
                            placeholder="••••••••"
                            prop:value=move || password.get()
                            on:input=move |ev| {
                                set_password.set(event_target_value(&ev));
                                set_error.set(String::new());
                            }
                            style="
                                width:100%; padding:12px; margin:6px 0 16px 0;
                                border:none; border-radius:22px; background:#f5f5f5;
                                font-size:15px; outline:none; box-sizing:border-box;
                            "
                        />

                        // Confirm Password field 
                        <label style="font-size:15px; color:#333; font-weight:500;">"Confirm Password"</label>
                        <input
                            type="password"
                            placeholder="••••••••"
                            prop:value=move || confirm_password.get()
                            on:input=move |ev| {
                                set_confirm_password.set(event_target_value(&ev));
                                set_error.set(String::new());
                            }
                            style="
                                width:100%; padding:12px; margin:6px 0 12px 0;
                                border:none; border-radius:22px; background:#f5f5f5;
                                font-size:15px; outline:none; box-sizing:border-box;
                            "
                        />

                        // Terms checkbox 
                        <div style="display:flex; align-items:center; gap:8px; margin:12px 0 16px 0;">
                            <input
                                type="checkbox"
                                id="terms"
                                prop:checked=move || terms_accepted.get()
                                on:change=move |ev| {
                                    set_terms_accepted.set(event_target_checked(&ev));
                                    set_error.set(String::new());
                                }
                                style="width:16px; height:16px; cursor:pointer;"
                            />
                            <label for="terms" style="font-size:14px; color:#8b6914; cursor:pointer;">
                                "I accept the "
                                <a
                                    href="/terms_of_services"
                                    style="color:#6d0026; text-decoration:underline; font-weight:500;"
                                >
                                    "Terms of Service"
                                </a>
                            </label>
                        </div>

                        // Error message 
                        {move || (!error.get().is_empty()).then_some(view! {
                            <div style="
                                background:#ffebee; color:#c62828; padding:10px;
                                border-radius:18px; margin-bottom:16px; text-align:center;
                                font-size:13px; font-weight:500;
                            ">
                                {error.get()}
                            </div>
                        })}

                        // Create Account button
                        <button
                            on:click=handle_create_account
                            style="
                                width:100%; padding:14px; border:none; border-radius:22px;
                                background:#5c1d3d; color:white; font-size:16px; font-weight:600;
                                cursor:pointer; margin-bottom:25px;
                            "
                        >
                            "Create Account"
                        </button>
                    </div>
                </div>
            </div>
        </div>
    }
}

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use web_sys::window;
use crate::routes::auth::CheckStudentLogin; // Import server function
use serde::{Serialize, Deserialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginResponse {
    pub success: bool,
    pub message: String,
    pub user_type: Option<String>,
    pub full_name: Option<String>,
}

#[component]
pub fn StudentLoginPage() -> impl IntoView {
    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (remember_device, set_remember_device) = signal(false);
    let (active_tab, set_active_tab) = signal("signin");
    let (error_message, set_error_message) = signal(None::<String>);

    let navigate = use_navigate();
    let check_action = ServerAction::<CheckStudentLogin>::new();

    // Handle login click
    let handle_login = {
        let check_action = check_action.clone();
        let email = email.clone();
        let password = password.clone();
        let set_error_message = set_error_message.clone();

        move |_| {
            if email.get().trim().is_empty() || password.get().trim().is_empty() {
                set_error_message.set(Some("Please fill in both fields.".to_string()));
                return;
            }

            // Trigger the server-side login for students
            check_action.dispatch(CheckStudentLogin {
                email: email.get(),
                password: password.get(),
            });
        }
    };

    //  Effect to handle server response
    {
        let navigate = navigate.clone();
        let set_error_message = set_error_message.clone();
        let email = email.clone(); // capture for localStorage

        Effect::new(move |_| {
            if let Some(Ok(response)) = check_action.value().get() {
                if response.success {
                    if let Some(user_type) = &response.user_type {
                        if user_type == "student" {
                            // ✅ Store user details locally
                            if let Some(win) = window() {
                                if let Ok(Some(storage)) = win.local_storage() {
                                    // Store student's name and user type
                                    if let Some(name) = &response.full_name {
                                        storage.set_item("user_name", name).ok();
                                    }
                                    storage.set_item("user_type", user_type).ok();
                                    //  Store student email for reset password use
                                    storage.set_item("user_email", &email.get()).ok();
                                }
                            }

                            //  Redirect to student module page
                            navigate("/student_module_page", Default::default());
                        } else {
                            set_error_message.set(Some("Only students can log in here.".to_string()));
                        }
                    }
                } else {
                    set_error_message.set(Some(response.message));
                }
            }
        });
    }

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

                // Banner
                <div style="
                    width:100%; height:220px;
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
                        top:30%; left:50%; transform:translate(-50%, -50%);
                        display:flex; justify-content:center; align-items:center;
                    ">
                        
                    </div>
                </div>

                // Main Content
                <div style="
                    flex:1;
                    display:flex;
                    flex-direction:column;
                    justify-content:center;
                    align-items:center;
                    padding:10px;
                ">

                    <div style="text-align:center; margin-bottom:24px;">
                        <h1 style="font-size:30px; font-weight:700; color:#8b6914; margin:0;">
                            "Welcome to Attendify"
                        </h1>
                        <p style="font-size:20px; color:#444; margin-top:6px;">
                            "Map Your Way to Better Attendance"
                        </p>
                    </div>

                    // Tabs
                    <div style="display:flex; justify-content:center; gap:12px; margin-bottom:24px;">
                        <button
                            on:click=move |_| set_active_tab.set("signin")
                            style=move || format!(
                                "padding:8px 20px; border-radius:20px; border:none; font-size:16px; cursor:pointer; {}",
                                if active_tab.get() == "signin" {
                                    "background:#f0f0f0; font-weight:600;"
                                } else {
                                    "background:transparent; color:#666;"
                                }
                            )>
                            "Sign In"
                        </button>
                        <button
                            on:click={
                                let navigate_create = navigate.clone();
                                move |_| navigate_create("/student_create_account", Default::default())
                            }
                            style=move || format!(
                                "padding:8px 20px; border-radius:20px; border:none; font-size:16px; cursor:pointer; {}",
                                if active_tab.get() == "create" {
                                    "background:#f0f0f0; font-weight:600;"
                                } else {
                                    "background:transparent; color:#666;"
                                }
                            )>
                            "Create Account"
                        </button>
                    </div>

                    // Sign In Form
                    <div style=move || if active_tab.get() == "signin" { "width:100%; max-width:320px;" } else { "display:none;" }>

                        <label style="font-size:17px; color:#333; font-weight:500;">"Email"</label>
                        <input
                            type="email"
                            placeholder="example@student.ac.za"
                            prop:value=move || email.get()
                            on:input=move |e| set_email.set(event_target_value(&e))
                            style="width:100%; padding:14px; margin:8px 0 16px 0;
                                border:none; border-radius:24px; background:#f5f5f5;
                                font-size:16px;"
                        />

                        <label style="font-size:17px; color:#333; font-weight:500;">"Password"</label>
                        <input
                            type="password"
                            placeholder="*************"
                            prop:value=move || password.get()
                            on:input=move |e| set_password.set(event_target_value(&e))
                            style="width:100%; padding:14px; margin:8px 0 8px 0;
                                border:none; border-radius:24px; background:#f5f5f5;
                                font-size:16px;"
                        />

                        {move || error_message.get().map(|msg| view! {
                            <p style="color:red; font-size:14px; margin-top:8px;">{msg}</p>
                        })}

                        <div style="text-align:center; margin-bottom:12px; font-size:17px;">
                            <a
                                on:click={
                                    let navigate_forgot = navigate.clone();
                                    move |_| navigate_forgot("/student_reset_password_page", Default::default())
                                }
                                style="color:#6d0026; font-size:14px; text-decoration:underline; font-weight:500; cursor:pointer;"
                            >
                                "Forgot password?"
                            </a>
                        </div>

                        <div style="display:flex; align-items:center; gap:8px; margin-bottom:20px;">
                            <input
                                type="checkbox"
                                id="remember"
                                prop:checked=move || remember_device.get()
                                on:change=move |e| set_remember_device.set(event_target_checked(&e))
                                style="width:16px; height:16px; cursor:pointer;"
                            />
                            <label for="remember" style="font-size:16px; color:#8b6914; cursor:pointer;">
                                "Remember this device for 30 days?"
                            </label>
                        </div>

                        <button 
                            on:click=handle_login
                            style="width:100%; padding:14px; border:none; border-radius:25px;
                                background:#5c1d3d; color:white; font-size:16px; font-weight:600; cursor:pointer;">
                            {move || if check_action.pending().get() { "Signing in..." } else { "Login" }}
                        </button>
                    </div>
                </div>
            </div>
        </div>
    }
}

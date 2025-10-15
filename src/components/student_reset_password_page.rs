use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use crate::routes::auth::UpdateStudentPassword;
use web_sys::window;

#[component]
pub fn StudentResetPasswordPage() -> impl IntoView {
    // --- signals ---
    let (password, set_password) = signal(String::new());
    let (confirm_password, set_confirm_password) = signal(String::new());
    let (show_password, set_show_password) = signal(false);
    let (show_confirm_password, set_show_confirm_password) = signal(false);
    let (passwords_match, set_passwords_match) = signal(true);
    let (show_popup, set_show_popup) = signal(false);

    // --- hooks outside the view! macro ---
    let navigate = use_navigate();
    let navigate_popup = navigate.clone(); //  dedicated clone for popup
    let update_action = ServerAction::<UpdateStudentPassword>::new();

    // --- handle button click ---
    let handle_change_password = {
        let password = password.clone();
        let confirm_password = confirm_password.clone();
        let set_passwords_match = set_passwords_match.clone();
        let set_show_popup = set_show_popup.clone();
        let update_action = update_action.clone();

        move |_| {
            if password.get() == confirm_password.get() && !password.get().is_empty() {
                if let Some(win) = window() {
                    if let Ok(Some(storage)) = win.local_storage() {
                        if let Ok(Some(email)) = storage.get_item("user_email") {
                            update_action.dispatch(UpdateStudentPassword {
                                email,
                                new_password: password.get(),
                            });
                            set_show_popup.set(true);
                        } else {
                            leptos::logging::log!("⚠️ No stored user_email found in localStorage");
                        }
                    }
                }
            } else {
                set_passwords_match.set(false);
            }
        }
    };

    // --- optional effect for logging backend result ---
    {
        let update_action = update_action.clone();
        Effect::new(move |_| {
            if let Some(Ok(success)) = update_action.value().get() {
                if success {
                    leptos::logging::log!("✅ Password updated successfully in DB");
                } else {
                    leptos::logging::log!("❌ Password update failed");
                }
            }
        });
    }

    // --- UI ---
    view! {
        <div style="width:100vw;height:100vh;display:flex;justify-content:center;align-items:center;background:#e5e5e5;font-family:'Inter', sans-serif;">
            <div style="width:100%;max-width:390px;height:844px;border-radius:32px;background:#fff;
                         box-shadow:0 8px 24px rgba(0,0,0,0.2);display:flex;flex-direction:column;overflow:hidden;position:relative;">

                // Banner: Replaced image with consistent gradient
                <div style="width:100%;height:220px;
                            background:linear-gradient(to bottom, #C9AE7C 0%, #E6DDC4 50%, #9E6767 100%);
                            background-size:cover;background-position:center;position:relative;">
                    // Logo centered within the gradient banner
                    <div style="position:absolute;top:50%;left:50%;transform:translate(-50%,-50%);
                                 display:flex;justify-content:center;align-items:center;">
                        <img src="/attendify_logo.png" alt="Attendify Logo" style="width:100px;height:auto;"/>
                    </div>
                </div>

                // Main content
                <div style="flex:1;display:flex;flex-direction:column;align-items:center;padding:24px;">

                    // Back button
                    <div style="width:100%;display:flex;align-items:center;justify-content:flex-start;margin-bottom:20px;">
                        <button
                            on:click={
                                let nav = navigate.clone();
                                move |_| nav("/student_login_page", Default::default())
                            }
                            style="background:none;border:none;font-size:24px;cursor:pointer;color:#5c1d3d;"
                        >
                            "←"
                        </button>
                    </div>

                    <h2 style="color:#5c1d3d;font-size:22px;font-weight:700;margin-bottom:6px;">"Set a new password"</h2>
                    <p style="font-size:15px;color:#666;text-align:center;margin-bottom:20px;">
                        "Create a new password. Ensure it differs from previous ones for security."
                    </p>

                    // Password
                    <label style="font-size:16px;color:#333;font-weight:600;align-self:flex-start;margin-top:10px;margin-bottom:5px;">"Password"</label>
                    <input
                        type=move || if show_password.get() { "text" } else { "password" }
                        placeholder="Create a new password"
                        prop:value=move || password.get()
                        on:input=move |e| {
                            set_password.set(event_target_value(&e));
                            set_passwords_match.set(password.get() == confirm_password.get() || confirm_password.get().is_empty());
                        }
                        // Updated border-radius to 8px and border to 1px solid
                        style=move || format!("width:100%;padding:14px;border-radius:8px;border:1px solid {};background:#f5f5f5;font-size:16px;margin-bottom:20px;",
                            if passwords_match.get() { "#ccc" } else { "red" })
                    />

                    // Confirm password
                    <label style="font-size:16px;color:#333;font-weight:600;align-self:flex-start;margin-top:5px;margin-bottom:5px;">"Confirm Password"</label>
                    <input
                        type=move || if show_confirm_password.get() { "text" } else { "password" }
                        placeholder="Confirm new password"
                        prop:value=move || confirm_password.get()
                        on:input=move |e| {
                            set_confirm_password.set(event_target_value(&e));
                            set_passwords_match.set(password.get() == event_target_value(&e));
                        }
                        // Updated border-radius to 8px and border to 1px solid
                        style=move || format!("width:100%;padding:14px;border-radius:8px;border:1px solid {};background:#f5f5f5;font-size:16px;",
                            if passwords_match.get() { "#ccc" } else { "red" })
                    />

                    {move || (!passwords_match.get()).then_some(view! {
                        <p style="color:red;font-size:14px;margin-top:4px;margin-bottom:16px;font-style:italic;text-align:center;">
                            "Passwords don't match"
                        </p>
                    })}

                    <button
                        on:click=handle_change_password
                        style="width:80%;padding:14px;border:none;border-radius:25px;background:#5c1d3d;color:white;
                               font-size:16px;font-weight:600;cursor:pointer;margin-top:40px;" // <-- Increased margin-top here
                    >
                        {move || if update_action.pending().get() { "Updating password..." } else { "Change Password" }}
                    </button>

                    //  FIXED POPUP SECTION
                    {move || {
                        show_popup.get().then_some(view! {
                            <div style="position:absolute;bottom:80px;left:50%;transform:translateX(-50%);
                                         width:90%;padding:1rem;background:#e6ffed;border:1px solid #4caf50;border-radius:8px;
                                         color:#2e7d32;font-weight:bold;font-size:1.1rem;
                                         box-shadow:0 2px 10px rgba(0,0,0,0.15);text-align:center;">
                                <button
                                    on:click={
                                        let nav = navigate_popup.clone();
                                        move |_| nav("/student_login_page", Default::default())
                                    }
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
    }
}

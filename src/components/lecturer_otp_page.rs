use leptos::prelude::*;

#[component]
pub fn LecturerOtpVerification() -> impl IntoView {
    // Signal setup
    let (otp_counter, set_otp_counter) = signal(1u32);
    let generated_otp = move || {
        let counter = otp_counter.get();
        let otp = ((counter * 1337 + 99) % 9000) + 1000;
        format!("{:04}", otp)
    };

    let (otp_inputs, set_otp_inputs) = signal(vec!["".to_string(); 4]);
    let (show_success, set_show_success) = signal(false);
    let (show_error, set_show_error) = signal(false);

    // Verification logic
    let verify_otp = move || {
        let entered_otp = otp_inputs.get().join("");
        let expected_otp = generated_otp();

        web_sys::console::log_1(&format!("Entered: {}, Expected: {}", entered_otp, expected_otp).into());

        if entered_otp == expected_otp {
            set_show_success.set(true);
            set_show_error.set(false);

            if let Some(window) = web_sys::window() {
                let _ = window.alert_with_message("✅ OTP Verified Successfully!");
                let _ = window.location().set_href("/login");
            }
        } else {
            set_show_error.set(true);
            set_show_success.set(false);

            if let Some(window) = web_sys::window() {
                let _ = window.alert_with_message("❌ Invalid OTP. Please try again.");
            }
        }
    };

    // Regenerate OTP
    let resend_otp = move || {
        set_otp_counter.set(otp_counter.get() + 1);
        set_otp_inputs.set(vec!["".to_string(); 4]);
        set_show_error.set(false);
        set_show_success.set(false);
    };

    let handle_input_change = move |index: usize, value: String| {
        let mut inputs = otp_inputs.get();
        if let Some(input) = inputs.get_mut(index) {
            *input = value.chars().take(1).collect();
        }
        set_otp_inputs.set(inputs);
    };

    // --- UI ---
    view! {
        <div style="
            width:100vw; height:100vh;
            display:flex; justify-content:center; align-items:center;
            background:linear-gradient(to bottom, #fdf4f6, #f5e4e8);
        ">
            <div style="
                width:100%; max-width:420px; height:auto;
                background:white; padding:40px;
                border-radius:20px; text-align:center;
                box-shadow:0 8px 32px rgba(0,0,0,0.1);
                display:flex; flex-direction:column; justify-content:center;
            ">
                <img src="/attendify_logo.png" alt="Attendify Logo"
                    style="width:70px; margin:0 auto 15px auto;"/>

                <h1 style="color:#5c1d3d; margin-bottom:10px;">"Lecturer OTP Verification"</h1>
                <p style="color:#777; margin-bottom:25px;">
                    "Please enter the 4-digit verification code: " <strong>{generated_otp}</strong>
                </p>

                <div style="display:flex; gap:12px; justify-content:center; margin-bottom:25px;">
                    {(0..4).map(|i| view! {
                        <input
                            type="text"
                            maxlength="1"
                            prop:value=move || otp_inputs.get().get(i).unwrap_or(&"".to_string()).clone()
                            style="
                                width:60px; height:60px; text-align:center;
                                border:2px solid #b37b8c; border-radius:12px;
                                font-size:22px; font-weight:bold;
                                color:#5c1d3d;
                            "
                            on:input=move |ev| handle_input_change(i, event_target_value(&ev))
                        />
                    }).collect_view()}
                </div>

                {move || show_success.get().then_some(view! {
                    <div style="color:green; margin-bottom:20px; font-weight:bold;">
                        "✅ OTP Verified! Redirecting..."
                    </div>
                })}

                {move || show_error.get().then_some(view! {
                    <div style="color:red; margin-bottom:20px; font-weight:bold;">
                        "❌ Invalid OTP. Try again."
                    </div>
                })}

                <button
                    on:click=move |_| resend_otp()
                    style="
                        width:100%; padding:10px;
                        background:#a37a8b; color:white;
                        border:none; border-radius:10px;
                        font-size:14px; cursor:pointer;
                        margin-bottom:10px;
                    "
                >
                    "🔄 Generate New OTP"
                </button>

                <button
                    on:click=move |_| verify_otp()
                    style="
                        width:100%; padding:14px;
                        background:#5c1d3d; color:white;
                        border:none; border-radius:10px;
                        font-size:16px; font-weight:bold;
                        cursor:pointer;
                    "
                >
                    "Verify"
                </button>

                <p style="margin-top:25px; font-size:13px; color:#999;">
                    "For security reasons, do not share your OTP with anyone."
                </p>
            </div>
        </div>
    }
}

use leptos::prelude::*;

#[component]
pub fn StudentOtpVerification() -> impl IntoView {
    // Simple static OTP that changes based on a counter
    let (otp_counter, set_otp_counter) = signal(1u32);
    
    // Generate OTP based on counter (no system calls)
    let generated_otp = move || {
        let counter = otp_counter.get();
        let otp = ((counter * 1337 + 42) % 9000) + 1000;
        format!("{:04}", otp)
    };
    
    let (otp_inputs, set_otp_inputs) = signal(vec!["".to_string(); 4]);
    let (show_success, set_show_success) = signal(false);
    let (show_error, set_show_error) = signal(false);

    let verify_otp = move || {
        let entered_otp = otp_inputs.get().join("");
        let expected_otp = generated_otp();
        
        // Debug: Log the values
        web_sys::console::log_1(&format!("Entered OTP: '{}'", entered_otp).into());
        web_sys::console::log_1(&format!("Expected OTP: '{}'", expected_otp).into());
        web_sys::console::log_1(&format!("Match: {}", entered_otp == expected_otp).into());
        
        if entered_otp == expected_otp {
            set_show_success.set(true);
            set_show_error.set(false);
            
            // Show browser popup for verification success
            if let Some(window) = web_sys::window() {
                let _ = window.alert_with_message("✅ OTP Verified Successfully!");
                // Navigate after popup
                let _ = window.location().set_href("/student_login_page");
            }
        } else {
            set_show_error.set(true);
            set_show_success.set(false);
            
            // Show browser popup for invalid OTP
            if let Some(window) = web_sys::window() {
                let _ = window.alert_with_message("❌ Invalid OTP. Please try again.");
            }
        }
    };

    // Resend OTP - just increments counter
    let resend_otp = move || {
        set_otp_counter.set(otp_counter.get() + 1);
        set_otp_inputs.set(vec!["".to_string(); 4]);
        set_show_error.set(false);
        set_show_success.set(false);
    };

    // Handle OTP input change
    let handle_input_change = move |index: usize, value: String| {
        let mut inputs = otp_inputs.get();
        if let Some(input) = inputs.get_mut(index) {
            *input = value.chars().take(1).collect();
        }
        set_otp_inputs.set(inputs.clone());
        
        // Debug: Log current state
        web_sys::console::log_1(&format!("Input {}: '{}', All inputs: {:?}", index, value, inputs).into());
    };

    view! {
        <div style="
            width:100vw; height:100vh;
            display:flex; justify-content:center; align-items:center;
            background:#f0f0f0;
        ">
            <div style="
                width:100%;  max-width:390px; height:844px;
                background:white; padding:40px;
                border-radius:20px; text-align:center;
                box-shadow:0 4px 20px rgba(0,0,0,0.1);
                justify-content:center; display:flex; flex-direction:column;
            ">
                <h1 style="color:#5c1d3d; margin-bottom:20px;">"OTP Verification"</h1>
                
                <p style="margin-bottom:20px; color:#666;">
                    "Enter the 4-digit code: " <strong>{generated_otp}</strong>
                </p>

                // Debug: Show current input state
                <p style="margin-bottom:20px; color:#999; font-size:12px;">
                    "Debug - Current inputs: " {move || format!("[{}]", otp_inputs.get().join(", "))}
                </p>

                <div style="display:flex; gap:10px; justify-content:center; margin-bottom:20px;">
                    {(0..4).map(|i| view! {
                        <input
                            type="text"
                            maxlength="1"
                            prop:value=move || otp_inputs.get().get(i).unwrap_or(&"".to_string()).clone()
                            style="
                                width:50px; height:50px; text-align:center;
                                border:2px solid #ddd; border-radius:8px;
                                font-size:20px; font-weight:bold;
                            "
                            on:input=move |ev| {
                                handle_input_change(i, event_target_value(&ev));
                            }
                        />
                    }).collect_view()}
                </div>

                {move || show_success.get().then_some(view! {
                    <div style="color:green; margin-bottom:20px; font-weight:bold;">
                        "✅ Success! Redirecting..."
                    </div>
                })}

                {move || show_error.get().then_some(view! {
                    <div style="color:red; margin-bottom:20px; font-weight:bold;">
                        "❌ Invalid code. Try again."
                    </div>
                })}

                // Resend OTP button
                <button
                    on:click=move |_| {
                        resend_otp();
                        web_sys::console::log_1(&"New OTP generated!".into());
                    }
                    style="
                        width:100%; padding:10px; background:#888; margin-bottom:10px;
                        color:white; border:none; border-radius:10px;
                        font-size:14px; cursor:pointer;
                    "
                >
                    "🔄 Generate New OTP"
                </button>

                <button
                    on:click=move |_| {
                        web_sys::console::log_1(&"Verify button clicked!".into());
                        verify_otp();
                    }
                    style="
                        width:100%; padding:15px; background:#5c1d3d;
                        color:white; border:none; border-radius:10px;
                        font-size:16px; font-weight:bold; cursor:pointer;
                    "
                >
                    "Verify"
                </button>

                // Test button to force a successful verification
                <button
                    on:click=move |_| {
                        if let Some(window) = web_sys::window() {
                            let _ = window.alert_with_message("🧪 Test Alert Working!");
                        }
                    }
                    style="
                        width:100%; padding:10px; background:#666; margin-top:10px;
                        color:white; border:none; border-radius:10px;
                        font-size:14px; cursor:pointer;
                    "
                >
                    "🧪 Test Alert"
                </button>
            </div>
        </div>
    }
}
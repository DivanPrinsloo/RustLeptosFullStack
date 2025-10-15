use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

#[component]
pub fn LecturerOtpVerificationPage() -> impl IntoView {
    let params = use_params_map();
    let email = move || params.get().get("email").unwrap_or_default();
    
    // Generate OTP based on counter (no system calls)
    let (otp_counter, set_otp_counter) = signal(1u32);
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
                let _ = window.alert_with_message("✅ OTP Verified Successfully! Lecturer account created.");
                // Fixed: Navigate to the correct login page route
                let _ = window.location().set_href("/login");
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

    // OTP
    let resend_otp = move || {
        set_otp_counter.set(otp_counter.get() + 1);
        set_otp_inputs.set(vec!["".to_string(); 4]);
        set_show_error.set(false);
        set_show_success.set(false);
        web_sys::console::log_1(&"New OTP generated for lecturer!".into());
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
            width:100vw; height:100vh; position:fixed; top:0; left:0;
            background-image:url(/banner3.jpg); background-size:cover; background-position:center;
            box-shadow:0 20px 40px rgba(0,0,0,0.1); overflow:hidden;
        ">

            {/* Overlay to fade the background image */}
            <div style="position:absolute; top:0; left:0; width:100%; height:100%; 
                background:rgba(175, 175, 175, 0.38); z-index:1;"></div>

            // Logo
            <div style="position:absolute; top:60px; left:60px; display:flex; align-items:center; gap:12px; z-index:3;">
                <img 
                    src="/attendify_logo.png" 
                    alt="Attendify Logo"
                    style="width:120px; height:auto; filter:drop-shadow(0 4px 12px rgba(0,0,0,0.15));"
                />
            </div>

            // Welcome Header
            <div style="text-align:center; position:absolute; top:180px; left:50%; transform:translateX(-50%); z-index:3;">
                <h1 style="font-size:56px; font-weight:bold; color:#8b6914; margin:0; text-shadow:2px 2px 4px rgba(0,0,0,0.1);">
                    "Welcome to Attendify"
                </h1>
                <p style="font-size:22px; color:#333; margin-top:8px;">
                    "Map Your Way to Better Attendance"
                </p>
            </div>

            // OTP Card 
            <div style="
                position:absolute; 
                top:50%; left:50%; 
                transform:translate(-50%, -50%);
                background:rgba(255,255,255,0.98); 
                border-radius:24px; 
                padding:40px 50px;
                box-shadow:0 20px 60px rgba(0,0,0,0.2); 
                width:100%; 
                max-width:500px;
                z-index:4;
            ">
                
                // Title
                <h2 style="
                    font-size:24px; 
                    font-weight:600; 
                    color:#6d0026; 
                    text-align:center; 
                    margin:0 0 16px 0;
                ">
                    "Enter Your Verification code"
                </h2>

                // Subtitle with email and generated OTP for testing
                <p style="
                    font-size:16px; 
                    color:#333; 
                    text-align:center; 
                    margin:0 0 30px 0;
                ">
                    "We've sent a 4-digit OTP to " 
                    <strong>{move || if email().is_empty() { "your email".to_string() } else { email() }}</strong>
                </p>

                // Debug
                <p style="
                    font-size:14px; 
                    color:#999; 
                    text-align:center; 
                    margin:0 0 20px 0;
                    background:#f8f8f8;
                    padding:8px;
                    border-radius:8px;
                ">
                    "Test OTP: " <strong>{generated_otp}</strong>
                </p>

                // OTP Input Boxes
                <div style="display:flex; justify-content:center; gap:12px; margin-bottom:25px;">
                    {(0..4).map(|i| view! {
                        <input
                            type="text"
                            maxlength="1"
                            prop:value=move || otp_inputs.get().get(i).unwrap_or(&"".to_string()).clone()
                            style="
                                width:50px; height:50px; text-align:center; 
                                font-size:20px; font-weight:600;
                                border:2px solid #ddd; border-radius:8px; 
                                background:#f8f8f8;
                                outline:none; transition:border-color 0.3s;
                            "
                            on:input=move |ev| {
                                handle_input_change(i, event_target_value(&ev));
                            }
                        />
                    }).collect_view()}
                </div>

                // Success/Error messages
                {move || show_success.get().then_some(view! {
                    <div style="color:green; margin-bottom:20px; text-align:center; font-weight:600;">
                        "✅ Success! Redirecting to login page..."
                    </div>
                })}

                {move || show_error.get().then_some(view! {
                    <div style="color:red; margin-bottom:20px; text-align:center; font-weight:600;">
                        "❌ Invalid code. Please try again."
                    </div>
                })}

                // Resend OTP link 
                <div style="text-align:center; margin-bottom:30px;">
                    <span style="color:#999; font-size:14px;">
                        "Didn't you receive the OTP? "
                    </span>
                    <a 
                        href="#" 
                        on:click=move |e| {
                            e.prevent_default();
                            resend_otp(); // Silent operation - just generates new OTP
                        }
                        style="
                            color:#0066cc; 
                            font-size:14px; 
                            text-decoration:none; 
                            font-weight:500; 
                            cursor:pointer;
                            transition:color 0.2s;
                        "
                        onmouseover="this.style.color='#004499'"
                        onmouseout="this.style.color='#0066cc'"
                    >
                        "Resend OTP"
                    </a>
                </div>

                // Verify Button   
                <button
                    on:click=move |_| {
                        web_sys::console::log_1(&"Lecturer verify button clicked!".into());
                        verify_otp();
                    }
                    style="
                        width:100%; 
                        padding:14px; 
                        border:none; 
                        border-radius:12px; 
                        background:#6d0026; 
                        color:white; 
                        font-size:18px; 
                        font-weight:600; 
                        cursor:pointer; 
                        box-shadow:0 4px 12px rgba(109,0,38,0.3);
                    "
                >
                    "Verify"
                </button>
            </div>
        </div>
    }
}
use leptos::*;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;  // Add this import
use web_sys::{Event};
use leptos::wasm_bindgen::JsCast;

#[component]
pub fn TermsOfService() -> impl IntoView {
    let (has_scrolled_to_bottom, set_has_scrolled_to_bottom) = signal(false);
    let (accepted, set_accepted) = signal(false);

    // Add navigate function
    let navigate = use_navigate();

    let handle_scroll = move |event: Event| {
        if let Some(target) = event.target() {
            if let Ok(element) = target.dyn_into::<web_sys::Element>() {
                let scroll_top = element.scroll_top();
                let scroll_height = element.scroll_height();
                let client_height = element.client_height();
                
                // Check if scrolled to bottom (with small buffer for precision)
                if scroll_top + client_height >= scroll_height - 10 {
                    set_has_scrolled_to_bottom.set(true);
                }
            }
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
                // Header
                <div style="
                    padding:20px;
                    text-align:center;
                    border-bottom:1px solid #eee;
                    background:#f8f8f8;
                ">
                    <p style="color:#999; font-size:12px; margin:0;">"AGREEMENT"</p>
                    <h1 style="color:#333; font-size:24px; margin:5px 0; font-weight:600;">
                        "Terms of Service"
                    </h1>
                    <p style="color:#666; font-size:14px; margin:0;">
                        "Last updated on 5/12/2022"
                    </p>
                </div>

                // Scrollable content
                <div 
                    on:scroll=handle_scroll
                    style="
                        flex:1;
                        overflow-y:auto;
                        padding:20px;
                        line-height:1.6;
                    "
                >
                    <div style="margin-bottom:30px;">
                        <h3 style="color:#333; font-size:18px; font-weight:600; margin-bottom:15px;">
                            "Clause 1"
                        </h3>
                        <p style="color:#555; font-size:14px; margin-bottom:20px;">
                            "By using Attendify (\"the Website\"), you agree to the following terms and conditions. Attendify is designed to help universities track and verify student attendance through the use of geo-fencing and QR codes. The Website must only be used for its intended purpose, in line with university policies and applicable laws. Any misuse, such as attempting to falsify attendance records, is strictly prohibited."
                        </p>
                    </div>

                    <div style="margin-bottom:30px;">
                        <h3 style="color:#333; font-size:18px; font-weight:600; margin-bottom:15px;">
                            "Clause 2"
                        </h3>
                        <p style="color:#555; font-size:14px; margin-bottom:20px;">
                            "To provide its services, Attendify may collect certain personal information, including your name, student number, location data (for geo-fencing), and attendance records. This information is used exclusively for verifying attendance and will never be sold or shared with unauthorized third parties. By continuing to use the Website, you consent to the collection and use of this information as outlined here."
                        </p>
                    </div>

                    <div style="margin-bottom:30px;">
                        <h3 style="color:#333; font-size:18px; font-weight:600; margin-bottom:15px;">
                            "Clause 3"
                        </h3>
                        <p style="color:#555; font-size:14px; margin-bottom:20px;">
                            "Users are responsible for maintaining the confidentiality of their account credentials. Sharing login information or allowing unauthorized access to your account is prohibited. Any activity conducted under your account will be considered your responsibility."
                        </p>
                    </div>

                    <div style="margin-bottom:30px;">
                        <h3 style="color:#333; font-size:18px; font-weight:600; margin-bottom:15px;">
                            "Clause 4"
                        </h3>
                        <p style="color:#555; font-size:14px; margin-bottom:20px;">
                            "Attendify reserves the right to modify these terms at any time. Users will be notified of significant changes, and continued use of the service constitutes acceptance of the updated terms. If you do not agree with any modifications, you should discontinue use of the service immediately."
                        </p>
                    </div>

                    <div style="margin-bottom:50px;">
                        <h3 style="color:#333; font-size:18px; font-weight:600; margin-bottom:15px;">
                            "Clause 5"
                        </h3>
                        <p style="color:#555; font-size:14px; margin-bottom:20px;">
                            "The university and Attendify are not liable for any technical issues that may prevent attendance tracking, including but not limited to GPS errors, network connectivity problems, or device malfunctions. Students are advised to have alternative methods of confirming attendance when necessary."
                        </p>
                    </div>
                </div>

                // Footer with checkbox and buttons
                <div style="
                    padding:20px;
                    border-top:1px solid #eee;
                    background:#f8f8f8;
                ">
                    <div style="
                        display:flex;
                        align-items:center;
                        margin-bottom:20px;
                        gap:10px;
                    ">
                        <input 
                            type="checkbox"
                            disabled=move || !has_scrolled_to_bottom.get()
                            checked=move || accepted.get()
                            on:change=move |ev| {
                                set_accepted.set(event_target_checked(&ev));
                            }
                            style=move || format!(
                                "width:18px; height:18px; cursor:{}; opacity:{};",
                                if has_scrolled_to_bottom.get() { "pointer" } else { "not-allowed" },
                                if has_scrolled_to_bottom.get() { "1" } else { "0.5" }
                            )
                        />
                        <label style=move || format!(
                            "font-size:14px; color:#333; cursor:{}; opacity:{};",
                            if has_scrolled_to_bottom.get() { "pointer" } else { "not-allowed" },
                            if has_scrolled_to_bottom.get() { "1" } else { "0.5" }
                        )>
                            "I accept the Terms and Conditions"
                        </label>
                    </div>

                    {move || (!has_scrolled_to_bottom.get()).then(|| view! {
                        <p style="
                            color:#dc2626;
                            font-size:12px;
                            margin-bottom:15px;
                            text-align:center;
                        ">
                            "Please scroll to the bottom to accept terms"
                        </p>
                    })}

                    <div style="display:flex; gap:10px;">
                        <button 
                            on:click={
                                let navigate_back = navigate.clone();
                                move |_| {
                                    navigate_back("/student_create_account", Default::default());
                                }
                            }
                            style="
                                flex:1;
                                padding:12px;
                                border:2px solid #5c1d3d;
                                border-radius:25px;
                                background:white;
                                color:#5c1d3d;
                                font-size:16px;
                                font-weight:600;
                                cursor:pointer;
                            "
                        >
                            "Back"
                        </button>
                        
                        <button 
                            disabled=move || !accepted.get()
                            on:click={
                                let navigate_accept = navigate.clone();
                                move |_| {
                                    if accepted.get() {
                                        navigate_accept("/student_create_account?terms_accepted=true", Default::default());
                                    }
                                }
                            }
                            style=move || format!(
                                "flex:1; padding:12px; border:none; border-radius:25px; \
                                font-size:16px; font-weight:600; cursor:{}; \
                                background:{}; color:white;",
                                if accepted.get() { "pointer" } else { "not-allowed" },
                                if accepted.get() { "#5c1d3d" } else { "#ccc" }
                            )
                        >
                            "Accept & Continue"
                        </button>
                    </div>
                </div>
            </div>
        </div>
    }
}

use leptos::prelude::*;

#[component]
pub fn LecturerTermsAndConditionModal(
    on_agree: impl Fn() + 'static,
    on_cancel: impl Fn() + 'static,
) -> impl IntoView {
    let (can_agree, set_can_agree) = signal(false);
    let scroll_ref = NodeRef::<leptos::html::Div>::new();

    // Handle scroll event to check if user has scrolled to bottom
    let handle_scroll = move |_| {
        if let Some(element) = scroll_ref.get() {
            let scroll_top = element.scroll_top();
            let scroll_height = element.scroll_height();
            let client_height = element.client_height();
            
            // Enable agree button when scrolled near bottom (within 50px)
            let is_at_bottom = scroll_top + client_height >= scroll_height - 50;
            set_can_agree.set(is_at_bottom);
        }
    };

    view! {
        // Modal overlay
        <div style="
            width:100vw; height:100vh; position:fixed; top:0; left:0;
            background:rgba(0,0,0,0.5); 
            display:flex; align-items:center; justify-content:center; 
            padding:20px; z-index:10000;
        ">
            
            // Modal Card - matching your reference design
            <div style="
                background:white; 
                border-radius:20px; 
                width:100%; 
                max-width:600px; 
                max-height:90vh;
                box-shadow:0 20px 60px rgba(0,0,0,0.3); 
                overflow:hidden; 
                position:relative;
                display:flex;
                flex-direction:column;
            ">
                
                // Header with icons (matching your reference)
                <div style="
                    position:absolute; 
                    top:20px; 
                    right:20px; 
                    display:flex; 
                    gap:12px; 
                    z-index:10;
                ">
                    <div style="
                        width:36px; height:36px; 
                        border-radius:50%; 
                        background:#f0f0f0; 
                        display:flex; 
                        align-items:center; 
                        justify-content:center;
                        font-size:16px;
                    ">
                        
                    </div>
                    <div style="
                        width:36px; height:36px; 
                        border-radius:50%; 
                        background:#f0f0f0; 
                        display:flex; 
                        align-items:center; 
                        justify-content:center;
                        font-size:16px;
                    ">
                        
                    </div>
                </div>

                // Scrollable content area
                <div 
                    node_ref=scroll_ref
                    on:scroll=handle_scroll
                    style="
                        padding:60px 40px 20px 40px; 
                        overflow-y:auto; 
                        flex:1;
                        max-height:500px;
                    "
                >
                    
                    // Title - matching your reference
                    <h1 style="
                        font-size:28px; 
                        font-weight:600; 
                        color:#6d0026; 
                        margin:0 0 8px 0;
                    ">
                        "Terms and Conditions"
                    </h1>

                    // Subtitle - matching your reference
                    <h2 style="
                        font-size:20px; 
                        font-weight:500; 
                        color:#333; 
                        margin:0 0 30px 0;
                    ">
                        "Your Agreement"
                    </h2>

                    // Terms content - matching your text styling
                    <div style="
                        font-size:15px; 
                        color:#666; 
                        line-height:1.6;
                        text-align:justify;
                    ">
                        <p style="margin:0 0 16px 0; color:#999;">
                            <strong>"Last Revised: October 7, 2025"</strong>
                        </p>
                        
                        <p style="margin:0 0 16px 0;">
                            "Welcome to Attendify, the attendance management platform designed for educational institutions. As a lecturer using this service, you agree to the following terms and conditions. Please read them carefully as they contain important information about your rights and responsibilities."
                        </p>

                        <p style="margin:0 0 8px 0;">
                            <strong>"1. YOUR AGREEMENT"</strong>
                        </p>
                        <p style="margin:0 0 16px 0;">
                            "By using Attendify as a lecturer, you agree to be bound by these terms and conditions. You acknowledge that you are authorized by your educational institution to use this platform for attendance tracking and student management purposes."
                        </p>

                        <p style="margin:0 0 16px 0;">
                            "You understand that Attendify is designed to help track student attendance through location-based verification and that you are responsible for ensuring accurate attendance records for your courses."
                        </p>

                        <p style="margin:0 0 8px 0;">
                            <strong>"2. LECTURER RESPONSIBILITIES"</strong>
                        </p>
                        <p style="margin:0 0 16px 0;">
                            "As a lecturer using Attendify, you agree to: (a) Maintain accurate course information and schedules; (b) Verify attendance records for accuracy; (c) Protect student privacy and data; (d) Use the platform in accordance with your institution's policies; (e) Report any technical issues or discrepancies promptly."
                        </p>

                        <p style="margin:0 0 8px 0;">
                            <strong>"3. STUDENT DATA AND PRIVACY"</strong>
                        </p>
                        <p style="margin:0 0 16px 0;">
                            "You acknowledge that you will have access to student attendance data and personal information. You agree to handle this information in compliance with FERPA, GDPR, and other applicable privacy regulations. You will not share student data with unauthorized parties and will maintain confidentiality at all times."
                        </p>

                        <p style="margin:0 0 8px 0;">
                            <strong>"4. PLATFORM USAGE"</strong>
                        </p>
                        <p style="margin:0 0 16px 0;">
                            "Attendify uses GPS and location services to verify student attendance. You understand that the accuracy of location-based attendance depends on various factors including device capabilities and environmental conditions. You agree to use reasonable judgment when reviewing attendance records."
                        </p>

                        <p style="margin:0 0 16px 0;">
                            "You will not attempt to circumvent security measures, access unauthorized data, or use the platform for purposes other than legitimate educational attendance tracking."
                        </p>

                        <p style="margin:0 0 8px 0;">
                            <strong>"5. INSTITUTIONAL COMPLIANCE"</strong>
                        </p>
                        <p style="margin:0 0 16px 0;">
                            "You agree to use Attendify in compliance with your educational institution's policies, procedures, and academic regulations. Any conflicts between these terms and your institutional policies should be resolved in favor of your institution's requirements."
                        </p>

                        <p style="margin:0 0 8px 0;">
                            <strong>"6. LIMITATION OF LIABILITY"</strong>
                        </p>
                        <p style="margin:0 0 16px 0;">
                            "ATTENDIFY IS PROVIDED 'AS IS' WITHOUT WARRANTIES. WE ARE NOT RESPONSIBLE FOR ATTENDANCE DISCREPANCIES, TECHNICAL FAILURES, OR ISSUES ARISING FROM DEVICE LIMITATIONS. LECTURERS ARE RESPONSIBLE FOR MAINTAINING BACKUP ATTENDANCE RECORDS AND VERIFYING SYSTEM ACCURACY."
                        </p>

                        <p style="margin:0 0 8px 0;">
                            <strong>"7. MODIFICATIONS"</strong>
                        </p>
                        <p style="margin:0 0 16px 0;">
                            "We reserve the right to modify these terms at any time. Continued use of Attendify after modifications constitutes acceptance of the updated terms. We will notify users of significant changes through the platform or institutional communications."
                        </p>

                        <p style="margin:0 0 8px 0;">
                            <strong>"8. ADDITIONAL TERMS"</strong>
                        </p>
                        <p style="margin:0 0 16px 0;">
                            "This platform is designed to enhance the educational experience through accurate attendance tracking. Lecturers must ensure that students understand the location-based verification system and provide alternative attendance methods for students who may have technical difficulties."
                        </p>

                        <p style="margin:0 0 16px 0;">
                            "By clicking 'I Agree', you confirm that you have read, understood, and agree to be bound by these terms and conditions in your role as an educator using the Attendify platform."
                        </p>
                    </div>
                </div>

                // Buttons - matching your reference design
                <div style="
                    display:flex; 
                    justify-content:flex-end; 
                    gap:12px; 
                    padding:20px 40px 30px 40px;
                    border-top:1px solid #f0f0f0;
                    background:white;
                ">
                    <button
                        on:click=move |_| on_cancel()
                        style="
                            padding:12px 24px; 
                            border:none; 
                            border-radius:8px; 
                            background:#f8f8f8; 
                            color:#666; 
                            font-size:16px; 
                            font-weight:500; 
                            cursor:pointer;
                            transition:all 0.2s;
                        "
                    >
                        "Cancel"
                    </button>
                    <button
                        on:click=move |_| {
                            if can_agree.get() {
                                on_agree()
                            }
                        }
                        style=move || format!(
                            "padding:12px 24px; border:none; border-radius:8px; font-size:16px; font-weight:600; transition:all 0.2s; {}",
                            if can_agree.get() {
                                "background:#6d0026; color:white; cursor:pointer; box-shadow:0 4px 12px rgba(109,0,38,0.3);"
                            } else {
                                "background:#ccc; color:#999; cursor:not-allowed;"
                            }
                        )
                    >
                        "Agree"
                    </button>
                </div>

                // Scroll indicator (shows when not scrolled to bottom)
                {move || (!can_agree.get()).then_some(view! {
                    <div style="
                        position:absolute;
                        bottom:80px;
                        right:40px;
                        background:#6d0026;
                        color:white;
                        padding:8px 12px;
                        border-radius:20px;
                        font-size:12px;
                        font-weight:500;
                        box-shadow:0 4px 12px rgba(109,0,38,0.3);
                        animation:pulse 2s infinite;
                    ">
                        "Scroll to continue ↓"
                    </div>
                })}
            </div>
        </div>
    }
}
use leptos::prelude::*;

#[component]
pub fn StudentUploadNotePage() -> impl IntoView {
    // profile menu toggle
    let (show_menu, set_show_menu) = signal(false);

    view! {
        <div style="
            width:100vw;
            height:100vh;
            display:flex;
            justify-content:center;
            align-items:center;
            background:#f5f5f5;
        ">
            <div style="
                width:100%;
                max-width:390px;
                height:844px;
                border-radius:32px;
                background:white;
                box-shadow:0 4px 20px rgba(0,0,0,0.15);
                overflow-y:auto;
                display:flex;
                flex-direction:column;
                padding-bottom:40px;
            ">

                {/* --- Top Bar --- */}
                <div style="
                    display:flex;
                    justify-content:space-between;
                    align-items:center;
                    padding:20px;
                    position:relative;
                ">
                    {/* Back arrow */}
                    <span
                        style="font-size:22px; color:#5c1d3d; cursor:pointer;"
                        on:click=move |_| {
                            if let Some(window) = web_sys::window() {
                                let _ = window.location().set_href("/student_specific_module_page");
                            }
                        }
                    >
                        "←"
                    </span>

                    {/* Profile icon */}
                    <img
                        src="/33308.png"
                        alt="Profile"
                        style="width:45px; height:45px; border-radius:50%; cursor:pointer;"
                        on:click=move |_| set_show_menu.set(!show_menu.get())
                    />

                    {/* Dropdown */}
                    {move || if show_menu.get() {
                        Some(view! {
                            <div style="
                                position:absolute;
                                top:70px;
                                right:20px;
                                background:white;
                                border:1px solid #ddd;
                                border-radius:8px;
                                box-shadow:0 2px 8px rgba(0,0,0,0.15);
                                padding:8px;
                                z-index:100;
                            ">
                                <button
                                    on:click=move |_| {
                                        if let Some(window) = web_sys::window() {
                                            let _ = window.location().set_href("/student_profile_page");
                                        }
                                    }
                                    style="display:block; width:100%; text-align:left; padding:8px; background:none; border:none; cursor:pointer;"
                                >
                                    "Profile"
                                </button>
                                <button
                                    on:click=move |_| {
                                        if let Some(window) = web_sys::window() {
                                            let _ = window.location().set_href("/student_login_page");
                                        }
                                    }
                                    style="display:block; width:100%; text-align:left; padding:8px; background:none; border:none; cursor:pointer; color:red;"
                                >
                                    "Sign Out"
                                </button>
                            </div>
                        })
                    } else { None }}
                </div>

                {/* --- Header --- */}
                <div style="padding:0 22px; text-align:left;">
                    <h1 style="font-size:26px; font-weight:700; color:#5c1d3d; margin-bottom:5px;">
                        "Upload Absent Note"
                    </h1>
                    <p style="color:#555; font-size:15px; margin-top:0;">
                        "Select a class and upload your documentation"
                    </p>
                </div>

                {/* --- Step Indicator --- */}
                <div style="display:flex; align-items:center; margin:10px 22px 20px 22px;">
                    <div style="
                        width:30px; height:30px;
                        border-radius:50%;
                        background:#5c1d3d;
                        color:white;
                        display:flex;
                        align-items:center;
                        justify-content:center;
                        font-weight:bold;
                    ">
                        "1"
                    </div>
                    <div style="flex:1; height:2px; background:#ccc; margin:0 10px;"></div>
                    <div style="
                        width:30px; height:30px;
                        border-radius:50%;
                        background:#ddd;
                        color:#555;
                        display:flex;
                        align-items:center;
                        justify-content:center;
                        font-weight:bold;
                    ">
                        "2"
                    </div>
                </div>

                {/* --- Main content --- */}
                <div style="padding:0 22px; flex:1;">
                    <h2 style="margin-top:15px; color:#5c1d3d; font-size:18px; font-weight:700;">
                        "Select a class to mark absent:"
                    </h2>

                    {/* Upcoming Classes */}
                    <h3 style="color:#5c1d3d; font-size:16px; margin-top:18px;">"Upcoming Classes"</h3>

                    {render_class_card("Tuesday, Sep 03", "14:00 - 15:00 . Lecture . L23F2", "Upcoming", "#e6a315")}
                    {render_class_card("Monday, Sep 02", "15:00 - 17:00 . Tutorial . CS Lab 2", "Upcoming", "#e6a315")}

                    {/* Past Classes */}
                    <h3 style="color:#5c1d3d; font-size:16px; margin-top:25px;">"Past Classes (Missed)"</h3>

                    {render_class_card("Friday, Aug 30", "14:00 - 15:00 . Tutorial . CS Lab 2", "Missed", "red")}
                    {render_class_card("Thursday, Aug 29", "14:00 - 15:00 . Lecture . LT3A", "Missed", "red")}
                </div>
            </div>
        </div>
    }
}

// Fixed: Convert to owned strings to avoid lifetime issues
fn render_class_card(date: &str, details: &str, status: &str, status_color: &str) -> impl IntoView {
    // Convert to owned strings to avoid lifetime capture issues
    let date_owned = date.to_string();
    let details_owned = details.to_string();
    let status_owned = status.to_string();
    let status_color_owned = status_color.to_string();
    
    view! {
        <div
            on:click=move |_| {
                if let Some(window) = web_sys::window() {
                    let _ = window.location().set_href("/student_upload_class_page");
                }
            }
            style="
                border:1px solid #ccc;
                border-radius:12px;
                padding:18px;
                margin-top:10px;
                background:white;
                cursor:pointer;
                box-shadow:0 1px 4px rgba(0,0,0,0.1);
                transition:transform 0.1s ease-in-out;
            "
        >
            <h4 style="margin:0; color:#5c1d3d; font-size:15px;">{date_owned}</h4>
            <p style="margin:3px 0; color:#555; font-size:13px;">{details_owned}</p>
            <span style=format!(
                "background:{}20; color:{}; padding:6px 10px; border-radius:6px; font-size:13px; font-weight:600;",
                status_color_owned, status_color_owned
            )>
                {status_owned}
            </span>
        </div>
    }
}

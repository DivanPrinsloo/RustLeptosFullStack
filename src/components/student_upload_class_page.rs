use leptos::prelude::*;

#[component]
pub fn StudentUploadClassPage() -> impl IntoView {
    let (show_menu, set_show_menu) = signal(false);
    let (show_popup, set_show_popup) = signal(false);

    view! {
        <div style="
            width:100vw; height:100vh;
            display:flex; justify-content:center; align-items:center;
            background:#f5f5f5;
        ">
            <div style="
                width:100%; max-width:390px; height:844px;
                border-radius:32px; background:#fff;
                box-shadow:0 4px 20px rgba(0,0,0,0.15);
                display:flex; flex-direction:column;
                overflow:hidden; position:relative;
                padding:28px 20px;
            ">

                {/* Top Bar */}
                <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:30px;">
                    <button
                        on:click=move |_| {
                            web_sys::window()
                                .unwrap()
                                .location()
                                .set_href("/student_upload_note_page")
                                .unwrap();
                        }
                        style="background:none; border:none; font-size:22px; color:#5c1d3d; cursor:pointer;"
                    >
                        "←"
                    </button>

                    <div style="position:relative;">
                        <img
                            src="/33308.png"
                            alt="Profile"
                            style="width:45px; height:45px; border-radius:50%; cursor:pointer;"
                            on:click=move |_| set_show_menu.set(!show_menu.get())
                        />
                        {move || if show_menu.get() {
                            Some(view! {
                                <div style="
                                    position:absolute;
                                    top:55px; right:0;
                                    background:white;
                                    border:1px solid #ddd;
                                    border-radius:8px;
                                    box-shadow:0 2px 8px rgba(0,0,0,0.15);
                                    padding:8px;
                                    z-index:100;
                                ">
                                    <button
                                        on:click=move |_| {
                                            web_sys::window()
                                                .unwrap()
                                                .location()
                                                .set_href("/student_profile_page")
                                                .unwrap();
                                        }
                                        style="display:block; width:100%; text-align:left; padding:8px; background:none; border:none; cursor:pointer;"
                                    >
                                        "Profile"
                                    </button>
                                    <button
                                        on:click=move |_| {
                                            web_sys::window()
                                                .unwrap()
                                                .location()
                                                .set_href("/student_login_page")
                                                .unwrap();
                                        }
                                        style="display:block; width:100%; text-align:left; padding:8px; background:none; border:none; cursor:pointer; color:red;"
                                    >
                                        "Sign Out"
                                    </button>
                                </div>
                            })
                        } else { None }}
                    </div>
                </div>

                {/* Header */}
                <div style="margin-top:10px; margin-bottom:25px;">
                    <h1 style="font-size:28px; color:#5c1d3d; font-weight:800; margin-bottom:6px;">
                        "Upload Absence Note"
                    </h1>
                    <p style="font-size:15px; color:#666;">
                        "Select a file and submit your absence note"
                    </p>
                </div>

                {/* Upload Section */}
                <div style="flex:1; display:flex; flex-direction:column; align-items:center; gap:18px;">
                    <label for="fileUpload" style="
                        width:100%;
                        height:200px;
                        background:#f3e29b;
                        border:2px dashed #b18b00;
                        border-radius:12px;
                        display:flex;
                        flex-direction:column;
                        justify-content:center;
                        align-items:center;
                        color:#5c1d3d;
                        font-weight:700;
                        cursor:pointer;
                    ">
                        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24"
                            stroke-width="2.5" stroke="#5c1d3d" width="30" height="30" style="margin-bottom:6px;">
                            <path stroke-linecap="round" stroke-linejoin="round"
                                d="M4 16v2a2 2 0 002 2h12a2 2 0 002-2v-2M7 10l5-5m0 0l5 5m-5-5v12" />
                        </svg>
                        <p style="font-size:17px; font-weight:700; color:#5c1d3d; margin:0;">"Upload Absent Note"</p>
                        <p style="font-size:13px; color:#5c1d3d; margin-top:4px;">"Tap to select file"</p>
                    </label>

                    <input
                        type="file"
                        id="fileUpload"
                        style="display:none;"
                    />

                    <button
                        on:click=move |_| set_show_popup.set(true)
                        style="
                            width:100%;
                            padding:16px;
                            background:#6bbf59;
                            border:none;
                            border-radius:12px;
                            color:white;
                            font-size:18px;
                            font-weight:700;
                            margin-top:16px;
                            cursor:pointer;
                        "
                    >
                        "Submit Absence Note"
                    </button>
                </div>

                {/* Popup */}
                {move || show_popup.get().then_some(view! {
                    <div style="
                        position:absolute;
                        bottom:35px;
                        left:50%;
                        transform:translateX(-50%);
                        width:90%;
                        padding:18px;
                        background:#e6ffe6;
                        border:1px solid #4caf50;
                        border-radius:10px;
                        color:#2e7d32;
                        font-weight:600;
                        font-size:16px;
                        text-align:center;
                        box-shadow:0 4px 12px rgba(0,0,0,0.15);
                    ">
                        <button
                            on:click=move |_| {
                                set_show_popup.set(false);
                                web_sys::window()
                                    .unwrap()
                                    .location()
                                    .set_href("/student_specific_module_page")
                                    .unwrap();
                            }
                            style="
                                position:absolute;
                                top:6px; right:10px;
                                background:none; border:none;
                                font-size:18px;
                                cursor:pointer; color:#333;
                            "
                        >
                            "✖"
                        </button>
                        "✅ Submission Successful! Absence note uploaded."
                    </div>
                })}
            </div>
        </div>
    }
}

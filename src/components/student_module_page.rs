use leptos::prelude::*;

#[component]
pub fn StudentModulePage() -> impl IntoView {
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
                background:#fff;
                box-shadow:0 4px 20px rgba(0,0,0,0.15);
                display:flex;
                flex-direction:column;
                overflow:hidden;
            ">

                {/* Top bar with profile icon */}
                <div style="
                    display:flex; justify-content:flex-end; align-items:center;
                    padding:20px 20px 0 20px;
                    position:relative;
                ">
                    <img 
                        src="/33308.png" 
                        alt="Profile"
                        style="width:45px; height:45px; border-radius:50%; cursor:pointer;"
                        on:click=move |_| set_show_menu.set(!show_menu.get())
                    />

                    {/* Dropdown Menu */}
                    {move || if show_menu.get() {
                        Some(view! {
                            <div style="
                                position:absolute;
                                top:65px; right:20px;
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

                {/* Title */}
                <div style="text-align:center; margin:10px 0 20px 0;">
                    <h1 style="font-size:38px; font-weight:700; color:#5c1d3d; margin:0;">
                        "Modules"
                    </h1>
                </div>

                {/* Scrollable module list */}
                <div style="
                    flex:1; overflow-y:auto;
                    padding:0 20px 30px 20px;
                    display:flex; flex-direction:column; gap:16px;
                ">

                    {/* Module: Computer Science */}
                    <div
                        on:click=move |_| {
                            web_sys::window()
                                .unwrap()
                                .location()
                                .set_href("/student_specific_module_page")
                                .unwrap();
                        }
                        style="
                            display:flex; align-items:center; gap:16px;
                            background:white; border:2px solid #e6a315;
                            border-radius:12px; padding:16px 18px;
                            box-shadow:0 2px 6px rgba(0,0,0,0.1);
                            min-height:85px;
                            cursor:pointer;
                        "
                    >
                        <img src="/compsci.jpeg" alt="Computer Science"
                            style="width:58px; height:58px; border-radius:50%; object-fit:cover;" />
                        <div style="flex:1;">
                            <h2 style="margin:0; font-size:16px; color:#5c1d3d; font-weight:700;">
                                "CSC3002F"
                            </h2>
                            <p style="margin:4px 0; font-size:14px; color:#222; font-weight:500;">
                                "Application Development"
                            </p>
                            <p style="margin:0; font-size:13px; color:green; font-weight:600;">
                                "87% Attendance"
                            </p>
                        </div>
                        <span style="font-size:20px; color:#555;">"›"</span>
                    </div>

                    {/* Module: Maths */}
                    <div
                        on:click=move |_| {
                            web_sys::window()
                                .unwrap()
                                .location()
                                .set_href("/student_specific_module_page")
                                .unwrap();
                        }
                        style="
                            display:flex; align-items:center; gap:16px;
                            background:white; border:2px solid #e6a315;
                            border-radius:12px; padding:16px 18px;
                            box-shadow:0 2px 6px rgba(0,0,0,0.1);
                            min-height:85px;
                            cursor:pointer;
                        "
                    >
                        <img src="/Maths.jpg" alt="Maths"
                            style="width:58px; height:58px; border-radius:50%; object-fit:cover;" />
                        <div style="flex:1;">
                            <h2 style="margin:0; font-size:16px; color:#a04a00; font-weight:700;">
                                "MAM2000W"
                            </h2>
                            <p style="margin:4px 0; font-size:14px; color:#222; font-weight:500;">
                                "Linear Algebra"
                            </p>
                            <p style="margin:0; font-size:13px; color:orange; font-weight:600;">
                                "72% Attendance"
                            </p>
                        </div>
                        <span style="font-size:20px; color:#555;">"›"</span>
                    </div>

                    {/* Module: Psychology */}
                    <div
                        on:click=move |_| {
                            web_sys::window()
                                .unwrap()
                                .location()
                                .set_href("/student_specific_module_page")
                                .unwrap();
                        }
                        style="
                            display:flex; align-items:center; gap:16px;
                            background:white; border:2px solid #e6a315;
                            border-radius:12px; padding:16px 18px;
                            box-shadow:0 2px 6px rgba(0,0,0,0.1);
                            min-height:85px;
                            cursor:pointer;
                        "
                    >
                        <img src="/psy.jpg" alt="Psychology"
                            style="width:58px; height:58px; border-radius:50%; object-fit:cover;" />
                        <div style="flex:1;">
                            <h2 style="margin:0; font-size:16px; color:#8b3333; font-weight:700;">
                                "PHY2004F"
                            </h2>
                            <p style="margin:4px 0; font-size:14px; color:#222; font-weight:500;">
                                "Psychology: The Mind"
                            </p>
                            <p style="margin:0; font-size:13px; color:red; font-weight:600;">
                                "58% Attendance"
                            </p>
                        </div>
                        <span style="font-size:20px; color:#555;">"›"</span>
                    </div>

                    {/* Module: English */}
                    <div
                        on:click=move |_| {
                            web_sys::window()
                                .unwrap()
                                .location()
                                .set_href("/student_specific_module_page")
                                .unwrap();
                        }
                        style="
                            display:flex; align-items:center; gap:16px;
                            background:white; border:2px solid #e6a315;
                            border-radius:12px; padding:16px 18px;
                            box-shadow:0 2px 6px rgba(0,0,0,0.1);
                            min-height:85px;
                            cursor:pointer;
                        "
                    >
                        <img src="/english.jpg" alt="English"
                            style="width:58px; height:58px; border-radius:50%; object-fit:cover;" />
                        <div style="flex:1;">
                            <h2 style="margin:0; font-size:16px; color:#5c1d3d; font-weight:700;">
                                "ENG10005"
                            </h2>
                            <p style="margin:4px 0; font-size:14px; color:#222; font-weight:500;">
                                "Academic Literacy"
                            </p>
                            <p style="margin:0; font-size:13px; color:green; font-weight:600;">
                                "94% Attendance"
                            </p>
                        </div>
                        <span style="font-size:20px; color:#555;">"›"</span>
                    </div>

                    {/* Module: Statistics */}
                    <div
                        on:click=move |_| {
                            web_sys::window()
                                .unwrap()
                                .location()
                                .set_href("/student_specific_module_page")
                                .unwrap();
                        }
                        style="
                            display:flex; align-items:center; gap:16px;
                            background:white; border:2px solid #e6a315;
                            border-radius:12px; padding:16px 18px;
                            box-shadow:0 2px 6px rgba(0,0,0,0.1);
                            min-height:85px;
                            cursor:pointer;
                        "
                    >
                        <img src="/statistics.jpg" alt="Statistics"
                            style="width:58px; height:58px; border-radius:50%; object-fit:cover;" />
                        <div style="flex:1;">
                            <h2 style="margin:0; font-size:16px; color:#5c1d3d; font-weight:700;">
                                "STAT2004F"
                            </h2>
                            <p style="margin:4px 0; font-size:14px; color:#222; font-weight:500;">
                                "Probability & Inference"
                            </p>
                            <p style="margin:0; font-size:13px; color:green; font-weight:600;">
                                "87% Attendance"
                            </p>
                        </div>
                        <span style="font-size:20px; color:#555;">"›"</span>
                    </div>
                </div>
            </div>
        </div>
    }
}

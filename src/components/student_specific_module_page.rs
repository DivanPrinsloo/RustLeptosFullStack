use leptos::prelude::*;

#[component]
pub fn StudentSpecificModulePage() -> impl IntoView {
    let (show_menu, set_show_menu) = signal(false);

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
                overflow:auto;
            ">

                {/* Top bar with back arrow + profile icon */}
                <div style="
                    display:flex; justify-content:space-between; align-items:center;
                    padding:18px 18px 0 18px;
                    position:relative;
                ">
                    <span
                        on:click=move |_| {
                            web_sys::window()
                                .unwrap()
                                .location()
                                .set_href("/student_module_page")
                                .unwrap();
                        }
                        style="
                            font-size:26px;
                            color:#5c1d3d;
                            cursor:pointer;
                            font-weight:bold;
                            user-select:none;
                        "
                    >
                        "←"
                    </span>

                    <img 
                        src="/33308.png" 
                        alt="Profile"
                        style="width:43px; height:43px; border-radius:50%; cursor:pointer;"
                        on:click=move |_| set_show_menu.set(!show_menu.get())
                    />

                    {move || if show_menu.get() {
                        Some(view! {
                            <div style="
                                position:absolute;
                                top:60px; right:18px;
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
                                    style="display:block; width:100%; text-align:left; padding:7px; background:none; border:none; cursor:pointer; font-size:14px;"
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
                                    style="display:block; width:100%; text-align:left; padding:7px; background:none; border:none; cursor:pointer; color:red; font-size:14px;"
                                >
                                    "Sign Out"
                                </button>
                            </div>
                        })
                    } else { None }}
                </div>

                {/* Header Section */}
                <div style="
                    padding:18px;
                    display:flex;
                    flex-direction:column;
                    align-items:center;
                    text-align:center;
                ">
                    <img src="/compsci.jpeg" alt="Module Icon"
                        style="width:68px; height:68px; border-radius:50%; object-fit:cover; margin-bottom:10px;" />
                    <h2 style="color:#5c1d3d; font-size:19px; font-weight:700; margin:0;">
                        "Computer Science: Application Development"
                    </h2>
                    <p style="color:#666; font-size:13.5px; margin-top:4px;">"CSC3002F"</p>
                </div>

                {/* Stats Section */}
                <div style="
                    display:flex;
                    justify-content:space-around;
                    padding:0 15px;
                    margin-bottom:15px;
                ">
                    {stat_card("87%", "Current attendance", "#198754")}
                    {stat_card("26/30", "Classes attendance", "#b8860b")}
                    {stat_card("75%", "Minimum required", "#5c1d3d")}
                </div>

                {/* Upload Absent Note Button */}
                <div style="text-align:center; margin-bottom:18px;">
                    <button
                        on:click=move |_| {
                            web_sys::window()
                                .unwrap()
                                .location()
                                .set_href("/student_upload_note_page")
                                .unwrap();
                        }
                        style="
                            width:84%;
                            padding:13px;
                            border:none;
                            border-radius:12px;
                            background:#5c1d3d;
                            color:white;
                            font-size:15px;
                            font-weight:600;
                            cursor:pointer;
                        "
                    >
                        "Upload Absent Note"
                    </button>
                </div>

                {/* Upcoming Classes */}
                <div style="padding:0 18px;">
                    <h3 style="color:#5c1d3d; font-size:17px; font-weight:700; margin-bottom:8px;">
                        "Upcoming Classes"
                    </h3>

                    {class_card("Tuesday, Sep 02", "14:00 - 15:00", "Lecture", "Upcoming", "orange")}
                    {class_card("Monday, Sep 02", "15:00 - 17:00", "Tutorial", "Upcoming", "orange")}
                </div>

                {/* Previous Classes */}
                <div style="padding:0 18px; margin-top:15px;">
                    <h3 style="color:#5c1d3d; font-size:17px; font-weight:700; margin-bottom:8px;">
                        "Previous Classes"
                    </h3>

                    {class_card("Friday, Aug 30", "14:00 - 15:00", "Lecture", "Attended", "green")}
                    {class_card("Thursday, Aug 29", "14:00 - 15:00", "Lecture", "Missed", "red")}
                </div>
            </div>
        </div>
    }
}

fn stat_card<'a>(value: &'a str, label: &'a str, color: &'a str) -> impl IntoView + 'a {
    view! {
        <div style="
            flex:1;
            border:1px solid #e6a315;
            border-radius:9px;
            padding:9px 0;
            text-align:center;
            margin:0 4px;
            background:white;
            box-shadow:0 1px 3px rgba(0,0,0,0.05);
        ">
            <h3 style=format!("margin:0; color:{}; font-size:18px; font-weight:700;", color)>{value}</h3>
            <p style="margin:0; font-size:12px; color:#555;">{label}</p>
        </div>
    }
}

fn class_card<'a>(
    date: &'a str,
    time: &'a str,
    class_type: &'a str,
    status: &'a str,
    status_color: &'a str
) -> impl IntoView + 'a {
    view! {
        <div style="
            border:1px solid #ccc;
            border-radius:9px;
            padding:9px 13px;
            margin-bottom:9px;
            background:white;
            display:flex;
            flex-direction:column;
        ">
            <div style="display:flex; justify-content:space-between; align-items:center;">
                <div>
                    <h4 style="margin:0; color:#5c1d3d; font-size:14px;">{date}</h4>
                    <p style="margin:2px 0; color:#555; font-size:12px;">{time}</p>
                </div>
                <span style=format!("background:{}20; color:{}; padding:3px 8px; border-radius:6px; font-size:12px; font-weight:600;", status_color, status_color)>
                    {status}
                </span>
            </div>
            <p style=format!("margin:4px 0 0 0; font-size:12px; font-weight:600; color:{};", 
                if class_type == "Tutorial" { "green" } else { "#8b6914" }
            )>
                {class_type}
            </p>
        </div>
    }
}

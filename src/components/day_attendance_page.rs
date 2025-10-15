use leptos::prelude::*;
use leptos_router::{hooks::use_params_map, hooks::use_navigate};

use crate::components::NavBar;

#[component]
pub fn DayAttendancePage() -> impl IntoView {
    let params = use_params_map();
    let module_code = move || params.with(|p| p.get("module_code").unwrap_or_default());
    let date = move || params.with(|p| p.get("date").unwrap_or_default());

    let selected_time = RwSignal::new(None::<String>);
    let selected_status = RwSignal::new(None::<String>);
    let show_popup = RwSignal::new(false);

    let navigate = use_navigate();

    let times = vec!["11:00am", "14:00pm", "16:00pm"];
    let statuses = vec!["Present", "Missed", "Excused"];

    view! {
        // Background wrapper
         <div style="width:100vw; height:100vh; position:fixed; top:0; left:0;
        background-image:url(/banner3.jpg); background-size:cover; background-position:center;
        box-shadow:0 20px 40px rgba(0,0,0,0.1); overflow:hidden; ">

        {/* Overlay to fade the background image */}
        <div style="position:absolute; top:0; left:0; width:100%; height:100%; 
            background:rgba(175, 175, 175, 0.38); z-index:1;"></div>

        <div style="position:absolute; left:50px; top:50px; right:50px; bottom:50px;
            background:rgba(255,255,255,0.95); border-radius:16px; border-color: #e6a315ff; border-width: 2px; border-style: solid;
            box-shadow:0 8px 32px rgba(0,0,0,0.1); overflow:hidden; display:flex; flex-direction:column; z-index:2;">

                <div style="padding:24px; display:flex; flex-direction:column; gap:16px;">
                    <NavBar />

                    <section style="padding:2rem; display:flex; justify-content:center; align-items:center;">
                        <div style="
                            background:#f5f5f5;
                            padding:2rem;
                            border-radius:12px;
                            max-width:600px;
                            width:100%;
                            text-align:center;
                            box-shadow:0 4px 8px rgba(0,0,0,0.1);
                        ">
                            <h2 style="margin-bottom:1rem; color:#5c1d3d;">
                                {move || format!("Computer Science ({})", module_code())}
                            </h2>
                            <p><strong>"Selected Day: "</strong>{date}</p>

                            <h3 style="margin-top:1rem;">"Time:"</h3>
                            <div style="display:flex; gap:1rem; justify-content:center; margin-bottom:1rem;">
                                {times.into_iter().map(|time| {
                                    let t_for_click = time.to_string();
                                    let t_for_style = t_for_click.clone();

                                    view! {
                                        <button
                                            on:click=move |_| selected_time.set(Some(t_for_click.clone()))
                                            style=move || format!("
                                                padding:0.6rem 1.2rem;
                                                border-radius:20px;
                                                border:none;
                                                font-weight:500;
                                                background:{};
                                                color:{};
                                                cursor:pointer;
                                            ",
                                                if selected_time.get() == Some(t_for_style.clone()) { "#5c1d3d" } else { "#fff" },
                                                if selected_time.get() == Some(t_for_style.clone()) { "#fff" } else { "#5c1d3d" }
                                            )
                                        >
                                            {t_for_style.clone()}
                                        </button>
                                    }
                                }).collect::<Vec<_>>()}
                            </div>

                            <h3>"Mark Attendance as:"</h3>
                            <div style="display:flex; gap:1rem; justify-content:center; margin-bottom:1rem;">
                                {statuses.into_iter().map(|status| {
                                    let s_for_click = status.to_string();
                                    let s_for_style = s_for_click.clone();

                                    let (bg, color) = match status {
                                        "Present" => ("#2e7d32", "white"),
                                        "Missed" => ("#c62828", "white"),
                                        "Excused" => ("#f9a825", "white"),
                                        _ => ("#ccc", "black"),
                                    };

                                    view! {
                                        <button
                                            on:click=move |_| selected_status.set(Some(s_for_click.clone()))
                                            style=move || format!("
                                                padding:0.6rem 1.2rem;
                                                border-radius:30px;
                                                border:none;
                                                font-weight:bold;
                                                background:{};
                                                color:{};
                                                cursor:pointer;
                                            ",
                                                if selected_status.get() == Some(s_for_style.clone()) { bg } else { "#fff" },
                                                if selected_status.get() == Some(s_for_style.clone()) { color } else { "#5c1d3d" }
                                            )
                                        >
                                            {s_for_style.clone()}
                                        </button>
                                    }
                                }).collect::<Vec<_>>()}
                            </div>

                            <button
                                on:click=move |_| {
                                    show_popup.set(true);
                                }
                                style="
                                    margin-top:1rem;
                                    padding:0.7rem 1.5rem;
                                    border-radius:8px;
                                    border:none;
                                    background:#5c1d3d;
                                    color:white;
                                    cursor:pointer;
                                "
                            >
                                "Save"
                            </button>

                            // Success popup
                            {move || {
                                let navigate = navigate.clone();
                                show_popup.get().then(move || view! {
                                    <div style="
                                        margin-top:1.5rem;
                                        padding:1rem;
                                        background:#e6ffed;
                                        border:1px solid #4caf50;
                                        border-radius:8px;
                                        color:#2e7d32;
                                        font-weight:bold;
                                        position:relative;
                                    ">
                                        <button
                                            on:click=move |_| {
                                                navigate(&format!("/attendance/{}/student/123456", module_code()), Default::default());
                                            }
                                            style="
                                                position:absolute;
                                                top:5px;
                                                right:10px;
                                                background:none;
                                                border:none;
                                                font-size:16px;
                                                cursor:pointer;
                                                color:#333;
                                            "
                                        >
                                            "✖"
                                        </button>
                                        "✅ Change Successful: Attendance has been adjusted."
                                    </div>
                                })
                            }}
                        </div>
                    </section>
                </div>
            </div>
        </div>
    }
}

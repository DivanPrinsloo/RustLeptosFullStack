use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

#[component]
pub fn Calendar2() -> impl IntoView {
    let params = use_params_map();
    let module_code = move || params.with(|p| p.get("module_code").unwrap_or_default());

    // Define special days
    let special_days = vec![
        (2, "attended"),
        (3, "missed"),
        (5, "attended"),
        (9, "attended"),
        (10, "excused"),
        (12, "excused"),
        (16, "attended"),
        (17, "missed"),
        (18, "today"),
    ];

    let weekdays = vec!["M", "T", "W", "T", "F", "S", "S"];

    view! {
    <section style="padding:0.5rem;">
        <h3 style="
            text-align:center;
            color:#5c1d3d;
            margin-bottom:0.4rem;   /* tighter spacing */
            font-size:1rem;
        ">
            {"Attendance Calendar for "} {module_code}
        </h3>

        {/* Calendar wrapper */}
        <div style="
            background:#fff;
            border:1px solid #ccc;
            border-radius:8px;
            padding:1rem 0.8rem;   /* more breathing room */
            min-height:280px;      /* keeps it taller to match chart */
            display:flex;
            flex-direction:column;
            justify-content:flex-start;
        ">

            {/* Weekday headers */}
            <div style="
                display:grid;
                grid-template-columns:repeat(7, 1fr);
                text-align:center;
                margin-bottom:0.5rem;
                font-weight:bold;
                font-size:0.8rem;
                color:#555;
            ">
                {weekdays.into_iter().map(|day| view! {
                    <div>{day}</div>
                }).collect_view()}
            </div>

            {/* Calendar grid */}
            <div style="
                display:grid;
                grid-template-columns:repeat(7, 1fr);
                gap:0.3rem;
                text-align:center;
                flex:1;
                align-items:start;
            ">
                {
                    (1..=31).map(|day| {
                        let status = special_days.iter().find(|(d, _)| *d == day).map(|(_, s)| *s);
                        let color = match status {
                            Some("attended") => "green",
                            Some("missed") => "red",
                            Some("excused") => "goldenrod",
                            Some("today") => "blue",
                            _ => "#ccc",
                        };

                        let date = format!("2025-05-{:02}", day);
                        let href = format!("/attendance/{}/day/{}", module_code(), date);

                        view! {
                            <a href=href style="text-decoration:none; color:inherit;">
                                <div style=format!("
                                    display:flex;
                                    justify-content:center;
                                    align-items:center;
                                    width:28px; height:28px;
                                    border-radius:50%;
                                    background:{};
                                    color:white;
                                    font-weight:bold;
                                    font-size:0.8rem;
                                    margin:auto;
                                    cursor:pointer;
                                ", color)>
                                    {day}
                                </div>
                            </a>
                        }
                    }).collect_view()
                }
            </div>
        </div>
    </section>
}

}

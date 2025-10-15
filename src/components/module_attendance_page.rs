use leptos::prelude::*;
use leptos_router::{components::A, hooks::use_params_map};
use crate::components::NavBar;
use crate::routes::auth::{
    get_students_by_module, get_module_attendance_stats,
    StudentInfo, ModuleAttendanceStats
};

#[component]
pub fn ModuleAttendancePage() -> impl IntoView {
    // URL param: module_code
    let params = use_params_map();
    let module_code = move || params.with(|p| p.get("module_code").unwrap_or_default());

    // Signals
    let (students, set_students) = signal(Vec::<StudentInfo>::new());
    let (loading, set_loading) = signal(true);
    let (search, set_search) = signal(String::new());
    let (sort_key, set_sort_key) = signal(String::new());
    let (sort_order, set_sort_order) = signal(1); // 1 = asc, -1 = desc
    let (stats, set_stats) = signal(Option::<ModuleAttendanceStats>::None);

    // Fetch students + stats for this module
    #[cfg(target_arch = "wasm32")]
    {
        let module_code_value = module_code();
        leptos::task::spawn_local(async move {
            leptos::logging::log!("📚 Fetching students for module: {}", module_code_value);
            match get_students_by_module(module_code_value.clone()).await {
                Ok(list) => {
                    leptos::logging::log!("✅ Found {} students for {}", list.len(), module_code_value);
                    set_students.set(list);
                }
                Err(e) => leptos::logging::log!("⚠️ Error fetching students: {:?}", e),
            }
            set_loading.set(false);
        });

        let module_code_value = module_code();
        leptos::task::spawn_local(async move {
            match get_module_attendance_stats(module_code_value.clone()).await {
                Ok(data) => set_stats.set(Some(data)),
                Err(e) => leptos::logging::log!("⚠️ Error fetching module stats: {:?}", e),
            }
        });
    }

    // Filter + sort students
    let filtered_students = move || {
        let mut list = students.get();
        let query = search.get().to_lowercase();

        if !query.is_empty() {
            list = list
                .into_iter()
                .filter(|s| {
                    s.first_name.to_lowercase().contains(&query)
                        || s.surname.to_lowercase().contains(&query)
                        || s.student_number.to_lowercase().contains(&query)
                        || s.student_email.to_lowercase().contains(&query)
                })
                .collect();
        }

        match sort_key.get().as_str() {
            "id" => list.sort_by(|a, b| {
                if sort_order.get() == 1 {
                    a.student_number.cmp(&b.student_number)
                } else {
                    b.student_number.cmp(&a.student_number)
                }
            }),
            "name" => list.sort_by(|a, b| {
                let a_name = format!("{} {}", a.first_name, a.surname);
                let b_name = format!("{} {}", b.first_name, b.surname);
                if sort_order.get() == 1 {
                    a_name.cmp(&b_name)
                } else {
                    b_name.cmp(&a_name)
                }
            }),
            _ => {}
        }

        list
    };

    //  View
    view! {
       <div class="modules-container">
            <div class="modules-overlay"></div>

            <div class="modules-main-content">
                <div class="modules-inner">
                    <NavBar />

                    {/*  Back Button  */}
                <a href="/attendance" style="
                    position:absolute;
                    top:175px;
                    left:40px;
                    background:#5c1d3d;
                    color:white;
                    padding:12px 24px;
                    border-radius:12px;
                    text-decoration:none;
                    font-size:16px;
                    font-weight:600;
                    font-family:'Inter', sans-serif;
                    cursor:pointer;
                    box-shadow:0 4px 12px rgba(92,29,61,0.3);
                    transition:background 0.2s, transform 0.1s;
                "
                onmouseover="this.style.background='#7a2450'"
                onmouseout="this.style.background='#5c1d3d'"
                onmousedown="this.style.transform='scale(0.98)'"
                onmouseup="this.style.transform='scale(1)'">
                    "← Back"
                </a>

                    <section style="padding:1.2rem;">
                        <h1 style="text-align:center; color:#5c1d3d; margin-bottom:1.2rem; font-size:1.8rem;">
                            {"Module Attendance: "} {module_code}
                        </h1>

                        <div style="
                            display:flex;
                            gap:1.2rem;
                            flex-wrap:wrap;
                            justify-content:center;
                            align-items:stretch;
                        ">

                            {/* Dynamic Pie Chart */}
                            <Show
                                when=move || stats.get().is_some()
                                fallback=move || view! { <p style="text-align:center;">"Loading stats..."</p> }
                            >
                                {move || {
                                    view! {
                                        <div>
                                            {if let Some(s) = stats.get() {
                                                let percentage = s.percentage;
                                                let present_color = "#5c1d3d";
                                                let absent_color = "#d3c9a5";
                                                view! {
                                                    <div style="
                                                        flex:1;
                                                        min-width:280px;
                                                        max-width:420px;
                                                        min-height:480px;
                                                        border:1px solid #ccc;
                                                        border-radius:8px;
                                                        background:white;
                                                        display:flex;
                                                        flex-direction:column;
                                                        align-items:center;
                                                        justify-content:center;
                                                        padding:1rem;
                                                    ">
                                                        <h2 style="margin-bottom:0.5rem; color:#5c1d3d;">"Average Attendance"</h2>
                                                        <div style=format!(
                                                            "width:240px; height:240px; border-radius:50%;
                                                            background:conic-gradient({} 0% {}%, {} {}% 100%);
                                                            display:flex; align-items:center; justify-content:center;
                                                            position:relative;",
                                                            present_color, percentage, absent_color, percentage
                                                        )>
                                                            <div style="width:120px; height:120px; border-radius:50%; background:white;"></div>
                                                        </div>
                                                        <p style="margin-top:0.5rem; font-weight:bold; color:#5c1d3d;">
                                                            {format!("{:.0}% Attendance", percentage)}
                                                        </p>
                                                        <p style="color:#777;">{format!("{} of {} sessions attended", s.attended, s.total)}</p>
                                                    </div>
                                                }
                                            } else {
                                                view! {
                                                    <div style="flex:1; display:flex; justify-content:center; align-items:center;">
                                                        <p style="color:#777;">"No stats available."</p>
                                                    </div>
                                                }
                                            }}
                                        </div>
                                    }

                                }}
                            </Show>

                            {/*  Student List */}
                            <div style="
                                flex:2;
                                min-width:320px;
                                max-width:600px;
                                border:1px solid #ccc;
                                border-radius:8px;
                                background:white;
                                padding:1rem;
                                display:flex;
                                flex-direction:column;
                            ">
                                <h2 style="color:#5c1d3d; margin-bottom:0.8rem;">{"Student Attendance List"}</h2>

                                {/* Search + Sort */}
                                <div style="display:flex; gap:0.5rem; margin-bottom:1rem;">
                                    <input
                                        type="text"
                                        placeholder="Search students..."
                                        style="flex:1; padding:0.5rem; border:1px solid #ccc; border-radius:6px;"
                                        on:input=move |ev| set_search.set(event_target_value(&ev))
                                    />

                                    <button
                                        style="padding:0.4rem 0.7rem; border:1px solid #5c1d3d; border-radius:6px;
                                            background:#fff; color:#5c1d3d; cursor:pointer; font-weight:500;"
                                        on:click=move |_| {
                                            if sort_key.get() == "id" {
                                                set_sort_order.set(-sort_order.get());
                                            } else {
                                                set_sort_key.set("id".to_string());
                                                set_sort_order.set(1);
                                            }
                                        }
                                    >
                                        {"Student Number "}
                                        {move || {
                                            if sort_key.get() == "id" {
                                                if sort_order.get() == 1 { "▲" } else { "▼" }
                                            } else { "" }
                                        }}
                                    </button>

                                    <button
                                        style="padding:0.4rem 0.7rem; border:1px solid #5c1d3d; border-radius:6px;
                                            background:#fff; color:#5c1d3d; cursor:pointer; font-weight:500;"
                                        on:click=move |_| {
                                            if sort_key.get() == "name" {
                                                set_sort_order.set(-sort_order.get());
                                            } else {
                                                set_sort_key.set("name".to_string());
                                                set_sort_order.set(1);
                                            }
                                        }
                                    >
                                        {"Name "}
                                        {move || {
                                            if sort_key.get() == "name" {
                                                if sort_order.get() == 1 { "▲" } else { "▼" }
                                            } else { "" }
                                        }}
                                    </button>
                                </div>

                                {/* Scrollable Student List */}
                                <Show
                                    when=move || !loading.get()
                                    fallback=move || view! { <p style="text-align:center;">"Loading students..."</p> }
                                >
                                    <ul style="list-style:none; padding:0; margin:0; max-height:340px; overflow-y:auto;">
                                        {move || filtered_students().into_iter().enumerate().map(|(i, student)| {
                                            let href = format!(
                                                "/attendance/{}/student/{}",
                                                module_code(),
                                                student.student_number
                                            );
                                            let bg = if i % 2 == 0 { "#fafafa" } else { "#fff" };
                                            view! {
                                                <li style=format!(
                                                    "background:{}; padding:0.8rem; border-bottom:1px solid #eee; display:flex; align-items:center; gap:0.7rem;",
                                                    bg
                                                )>
                                                    <div style="width:38px; height:38px; border-radius:50%; background:#ccc;"></div>
                                                    <div style="flex:1;">
                                                        <A href=href>
                                                            <div style="text-decoration:none; color:inherit;">
                                                                <span style="font-size:1rem; font-weight:bold; color:#5c1d3d;">
                                                                    {format!("{} {}", student.first_name, student.surname)}
                                                                </span>
                                                               
                                                            </div>
                                                        </A>
                                                    </div>
                                                </li>
                                            }
                                        }).collect_view()}
                                    </ul>

                                </Show>
                            </div>
                        </div>
                    </section>
                </div>
            </div>
        </div>
    }
}

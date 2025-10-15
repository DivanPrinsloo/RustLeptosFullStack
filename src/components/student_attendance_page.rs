use crate::components::{AttendanceChart, Calendar2, NavBar};
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use crate::routes::auth::{
    get_students_by_module,
    get_student_attendance_summary,
    StudentInfo,
    StudentAttendanceSummary,
};

#[component]
pub fn StudentAttendancePage() -> impl IntoView {
    let params = use_params_map();
    let module_code = move || params.with(|p| p.get("module_code").unwrap_or_default());
    let student_id = move || params.with(|p| p.get("student_id").unwrap_or_default());

    // signals
    let (student, set_student) = signal(Option::<StudentInfo>::None);
    let (stats, set_stats) = signal(Option::<StudentAttendanceSummary>::None);
    let (loading, set_loading) = signal(true);

    //  Fetch student + dynamic attendance stats
    #[cfg(target_arch = "wasm32")]
    {
        let module_code_value = module_code();
        let student_id_value = student_id();

        leptos::task::spawn_local(async move {
            leptos::logging::log!("🎓 Fetching student {} for module {}", student_id_value, module_code_value);

            if let Ok(list) = get_students_by_module(module_code_value.clone()).await {
                if let Some(stu) = list.into_iter().find(|s| s.student_number == student_id_value) {
                    leptos::logging::log!("✅ Found student {}", stu.first_name);
                    set_student.set(Some(stu.clone()));

                    // Fetch attendance summary for this student + module
                    match get_student_attendance_summary(stu.student_number.clone(), module_code_value.clone()).await {
                        Ok(summary) => set_stats.set(Some(summary)),
                        Err(e) => leptos::logging::log!("⚠️ Error fetching stats: {:?}", e),
                    }
                }
            }

            set_loading.set(false);
        });
    }

    view! {
        <div class="modules-container">
            <div class="modules-overlay"></div>

            <div class="modules-main-content">
                <div class="modules-inner">
                    <NavBar />

                    <Show
                        when=move || !loading.get()
                        fallback=move || view! { <p style="text-align:center;">"Loading student details..."</p> }
                    >
                        {move || match (student.get(), stats.get()) {
                            (Some(stu), Some(stat)) => view! {
                                <section style="padding:1rem;">
                                    {/* ===== Header ===== */}
                                    <div style="
                                        background:#5c1d3d;
                                        color:white;
                                        padding:1rem;
                                        border-radius:8px;
                                        margin-bottom:1rem;
                                        display:flex;
                                        align-items:center;
                                        gap:1rem;
                                        font-size:0.85rem;
                                    ">
                                        <div style="width:50px; height:50px; border-radius:50%; background:#ccc;"></div>

                                        <div>
                                            <h3 style="margin:0; font-size:1rem;">{format!("{} {}", stu.first_name, stu.surname)}</h3>
                                            <p style="margin:0.2rem 0;">{format!("Email: {}", stu.student_email)}</p>
                                            <p style="margin:0.2rem 0;">{format!("Student ID: {}", stu.student_number)}</p>
                                            <p style="margin:0.2rem 0;">"Last attendance: Today, 10:05am"</p>
                                        </div>

                                       
                                    </div>

                                    {/* ===== Dynamic Stat Boxes ===== */}
                                    <div style="display:flex; gap:0.5rem; margin-bottom:1rem; font-size:0.8rem;">
                                        {stat_box(format!("{:.0}%", stat.percentage), "Overall".into(), "#fafafa".into(), "#5c1d3d".into())}
                                        {stat_box(format!("{}", stat.attended), format!("Attended ({}/{})", stat.attended, stat.total), "#e6f7ec".into(), "#1a7f37".into())}
                                        {stat_box(stat.missed.to_string(), "Missed".into(), "#fdeaea".into(), "#b22222".into())}
                                        {stat_box(stat.streak.to_string(), "Streak".into(), "#fff7e6".into(), "#a67c00".into())}
                                    </div>

                                    {/* ===== Chart + Calendar ===== */}
                                    <div style="display:flex; gap:1rem; align-items:stretch; height:280px;">
                                        <div style="
                                            flex:1;
                                            min-height:360px;
                                            background:#fff;
                                            border:1px solid #ccc;
                                            border-radius:12px;
                                            padding:0.8rem;
                                            display:flex;
                                            flex-direction:column;
                                            align-items:center;
                                            justify-content:center;
                                            position:relative;
                                        ">
                                            <span style="
                                                position:absolute;
                                                left:8px;
                                                top:50%;
                                                transform:rotate(-90deg) translateY(-50%);
                                                font-size:0.75rem;
                                                color:#333;
                                            ">
                                                % Attendance
                                            </span>
                                            <div style="flex:1; width:90%; display:flex; align-items:center; justify-content:center;">
                                                <AttendanceChart />
                                            </div>
                                            <span style="margin-top:4px; font-size:0.75rem; color:#333;">{"Weeks →"}</span>
                                        </div>

                                        <div style="
                                            flex:1;
                                            min-height:360px;
                                            background:#fff;
                                            border:1px solid #ccc;
                                            border-radius:12px;
                                            padding:1rem;
                                            display:flex;
                                            flex-direction:column;
                                            justify-content:flex-start;
                                        ">
                                            <Calendar2 />

                                            <div style="display:flex; justify-content:center; gap:1rem; margin-top:0.8rem; font-size:0.8rem;">
                                                <span><span style="display:inline-block; width:10px; height:10px; border-radius:50%; background:green; margin-right:4px;"></span>Attended</span>
                                                <span><span style="display:inline-block; width:10px; height:10px; border-radius:50%; background:red; margin-right:4px;"></span>Missed</span>
                                                <span><span style="display:inline-block; width:10px; height:10px; border-radius:50%; background:goldenrod; margin-right:4px;"></span>Excused</span>
                                                <span><span style="display:inline-block; width:10px; height:10px; border-radius:50%; background:blue; margin-right:4px;"></span>Today</span>
                                            </div>
                                        </div>
                                    </div>
                                </section>
                            },
                            _ => view! {
                                <section style="padding:1rem;">
                                    <p style="text-align:center;">"No student information available."</p>
                                </section>
                            }
                        }}
                    </Show>
                </div>
            </div>
        </div>
    }
}

fn stat_box(value: String, label: String, bg: String, color: String) -> impl IntoView {
    view! {
        <div style=format!("flex:1; background:{}; padding:0.5rem; border-radius:6px; text-align:center; border:1px solid #ddd;", bg)>
            <h4 style=format!("margin:0; color:{}; font-size:1rem;", color)>{value}</h4>
            <p style="margin:0; font-size:0.75rem;">{label}</p>
        </div>
    }
}

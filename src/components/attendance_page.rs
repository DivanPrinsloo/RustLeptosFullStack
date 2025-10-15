use leptos::prelude::*;
use web_sys::window;
use crate::components::NavBar;
use crate::routes::auth::{
    get_modules_by_lecturer,
    get_students_by_module,
    get_module_attendance_stats,
    LecturerModule,
    ModuleAttendanceStats,
};

#[component]
pub fn AttendancePage() -> impl IntoView {
    let (modules, set_modules) = signal(Vec::<LecturerModule>::new());
    let (student_counts, set_student_counts) = signal(Vec::<(String, usize)>::new());
    let (attendance_stats, set_attendance_stats) = signal(Vec::<ModuleAttendanceStats>::new());
    let (loading, set_loading) = signal(true);

    //  Fetch modules, student counts, and attendance stats
    #[cfg(target_arch = "wasm32")]
    {
        leptos::task::spawn_local(async move {
            if let Some(win) = window() {
                if let Ok(Some(storage)) = win.local_storage() {
                    if let Ok(Some(name)) = storage.get_item("user_name") {
                        leptos::logging::log!("📚 Fetching modules for lecturer: {}", name);

                        match get_modules_by_lecturer(name.clone()).await {
                            Ok(mods) => {
                                let mut counts = Vec::new();
                                let mut stats = Vec::new();

                                for m in &mods {
                                    let code = m.module_code.clone();

                                    //  Fetch student list
                                    match get_students_by_module(code.clone()).await {
                                        Ok(students) => {
                                            leptos::logging::log!(
                                                "✅ {} students found for {}",
                                                students.len(),
                                                code
                                            );
                                            counts.push((code.clone(), students.len()));
                                        }
                                        Err(e) => {
                                            leptos::logging::log!(
                                                "⚠️ Error fetching students for {}: {:?}",
                                                code,
                                                e
                                            );
                                            counts.push((code.clone(), 0));
                                        }
                                    }

                                    //  Fetch attendance stats per module
                                    match get_module_attendance_stats(code.clone()).await {
                                        Ok(stat) => {
                                            leptos::logging::log!(
                                                "📊 Attendance for {} = {:.1}% ({}/{} sessions)",
                                                code,
                                                stat.percentage,
                                                stat.attended,
                                                stat.total
                                            );
                                            stats.push(stat);
                                        }
                                        Err(e) => {
                                            leptos::logging::log!(
                                                "⚠️ Error fetching attendance stats for {}: {:?}",
                                                code,
                                                e
                                            );
                                            stats.push(ModuleAttendanceStats {
                                                module_code: code.clone(),
                                                attended: 0,
                                                total: 0,
                                                percentage: 0.0,
                                            });
                                        }
                                    }
                                }

                                set_modules.set(mods);
                                set_student_counts.set(counts);
                                set_attendance_stats.set(stats);
                            }
                            Err(e) => leptos::logging::log!("⚠️ Error fetching modules: {:?}", e),
                        }
                    }
                }
            }
            set_loading.set(false);
        });
    }

    //  UI rendering
    view! {
        <div class="modules-container">
            <div class="modules-overlay"></div>

            <div class="modules-main-content">
                <div class="modules-inner">
                    <NavBar />

                    <section style="padding:0.6rem 1.2rem 1.2rem 1.2rem;">
                        <h1 style="text-align:center; color:#5c1d3d; margin:0.6rem 0 1rem 0; font-size:2rem;">
                            "Attendance Overview"
                        </h1>

                        <Show
                            when=move || !loading.get()
                            fallback=move || view! { <p style="text-align:center;">"Loading modules..."</p> }
                        >
                            <div style="
                                display:grid;
                                grid-template-columns: repeat(2, 1fr);
                                gap:1rem;
                            ">
                                {
                                    move || {
                                        modules.get().into_iter().map(|m| {
                                            let name = m.module_title.clone().unwrap_or("Untitled Module".into());
                                            let code = m.module_code.clone();

                                            //  Student count
                                            let student_count = student_counts
                                                .get()
                                                .iter()
                                                .find(|(c, _)| *c == code)
                                                .map(|(_, count)| *count)
                                                .unwrap_or(0);

                                            //  Attendance stat
                                            let stat = attendance_stats
                                                .get()
                                                .iter()
                                                .find(|s| s.module_code == code)
                                                .cloned()
                                                .unwrap_or(ModuleAttendanceStats {
                                                    module_code: code.clone(),
                                                    attended: 0,
                                                    total: 0,
                                                    percentage: 0.0,
                                                });

                                            let percentage = stat.percentage;
                                            let attended = stat.attended as u32;
                                            let total = stat.total as u32;
                                            let absent = total.saturating_sub(attended);

                                            course_card(
                                                name,
                                                code,
                                                percentage.round() as u8,
                                                student_count as u32,
                                                total,
                                                attended,
                                                absent,
                                                "Mar 6, 09:00".to_string(),
                                                format!("{:.0}%", percentage),
                                            )
                                        }).collect_view()
                                    }
                                }
                            </div>
                        </Show>
                    </section>
                </div>
            </div>
        </div>
    }
}

// ========================================
//  Helper components
// ========================================

fn course_card(
    name: String,
    code: String,
    avg_attendance: u8,
    students: u32,
    classes: u32,
    present: u32,
    absent: u32,
    last_class: String,
    progress: String,
) -> impl IntoView {
    view! {
        <a href=format!("/attendance/{}", code) style="text-decoration:none; color:inherit;">
            <div style="
                border:1.5px solid #bfa64b;
                border-radius:10px;
                padding:0.8rem;
                background:#faf9f6;
                box-shadow:0 3px 6px rgba(0,0,0,0.05);
                display:flex;
                flex-direction:column;
                justify-content:space-between;
                height:auto;
            ">
                <h2 style="margin:0; font-size:1rem; font-weight:bold; color:#5c1d3d; margin-bottom:0.3rem;">
                    {name.clone()}
                </h2>
                <span style="
                    display:inline-block;
                    background:#eee5c9;
                    color:#a67c00;
                    font-weight:bold;
                    padding:0.1rem 0.5rem;
                    border-radius:16px;
                    font-size:0.75rem;
                    margin-bottom:0.5rem;
                ">
                    {code.clone()}
                </span>

                <div style="
                    background:#f5f2ec;
                    border:1px solid #bfa64b;
                    border-radius:6px;
                    padding:0.5rem;
                    margin-bottom:0.5rem;
                    display:flex;
                    justify-content:space-between;
                    align-items:center;
                ">
                    <p style="margin:0; font-size:1rem; font-weight:bold; color:#5c1d3d;">
                        {avg_attendance.to_string()} "% Avg"
                    </p>
                    <button style="
                        background:#5c1d3d;
                        color:white;
                        border:1.5px solid #bfa64b;
                        border-radius:6px;
                        padding:0.25rem 0.5rem;
                        cursor:pointer;
                        font-size:0.75rem;
                    ">
                        "Download"
                    </button>
                </div>

                <div style="
                    display:flex;
                    justify-content:space-around;
                    gap:0.4rem;
                    margin-bottom:0.5rem;
                ">
                    {stat_box(students, "Students")}
                    {stat_box(classes, "Classes")}
                    {stat_box(present, "Present")}
                    {stat_box(absent, "Absent")}
                </div>

                <div style="
                    background:#f5f2ec;
                    border:1px solid #bfa64b;
                    border-radius:8px;
                    padding:0.6rem 0.8rem;
                    display:flex;
                    justify-content:space-between;
                    align-items:center;
                    font-size:0.8rem;
                ">
                    <div style="flex:1;">
                        <p style="margin:0; color:#333; font-size:0.8rem;">
                            "Last Class: " {last_class.clone()}
                            <br/>
                            {format!("{} out of {} students attended", present, students)}
                        </p>
                    </div>

                    <div style="
                        background:#a67c00;
                        color:white;
                        padding:0.25rem 0.6rem;
                        border-radius:20px;
                        font-weight:bold;
                        font-size:0.8rem;
                        margin-left:0.8rem;
                        white-space:nowrap;
                    ">
                        {progress.clone()}
                    </div>
                </div>
            </div>
        </a>
    }
}

fn stat_box(value: u32, label: &str) -> impl IntoView {
    view! {
        <div style="
            flex:1;
            background:#f5f2ec;
            border:1px solid #bfa64b;
            border-radius:6px;
            padding:0.3rem;
            text-align:center;
        ">
            <strong style="font-size:0.9rem; color:#5c1d3d;">{value}</strong>
            <br/>
            <span style="font-size:0.7rem; color:#333;">{label}</span>
        </div>
    }
}

use leptos::prelude::*;
use crate::components::NavBar;
use qrcode::QrCode;
use qrcode::render::svg;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as Base64;
use leptos_router::hooks::use_params_map;
use crate::routes::auth::{get_session_by_id, get_students_by_module, LecturerSession, StudentInfo};
use leptos::task::spawn_local;

#[component]
pub fn UpComing() -> impl IntoView {
    // Signals
    let (show_qr, set_show_qr) = signal(false);
    let (qr_data_url, set_qr_data_url) = signal(String::new());
    let (all_students, set_all_students) = signal(Vec::<StudentInfo>::new());
    let (filtered_students, set_filtered_students) = signal(Vec::<StudentInfo>::new());

    let (session_details, set_session_details) = signal(None::<LecturerSession>);

    let params = use_params_map();
    let session_id = move || params.with(|p| p.get("session_id").unwrap_or_default());

    #[cfg(target_arch = "wasm32")]
    {
        spawn_local(async move {
            let id = session_id();
           if !id.is_empty() {
            match get_session_by_id(id.clone()).await {
                Ok(s) => {
                    leptos::logging::log!("🎓 Session fetched successfully: {:?}", s);

                    //  Use module_code instead of module_title
                    let module_code = s.module_code.clone().unwrap_or_default();
                    leptos::logging::log!("🎯 Using module_code = {}", module_code);

                    set_session_details.set(Some(s.clone()));

                    if !module_code.is_empty() {
                        leptos::logging::log!("📚 Fetching students for {}", module_code);
                        match get_students_by_module(module_code.clone()).await {
                        Ok(studs) => {
                            leptos::logging::log!(
                                "✅ Loaded {} students for {}",
                                studs.len(),
                                module_code
                            );
                            set_all_students.set(studs.clone());
                            set_filtered_students.set(studs);
                        }
                        Err(e) => {
                            leptos::logging::log!("⚠️ Failed to load students: {:?}", e);
                        }
                    }

                    } else {
                        leptos::logging::log!("⚠️ Module code is empty, skipping student fetch");
                    }
                }
                Err(e) => {
                    leptos::logging::log!("⚠️ Error fetching session: {:?}", e);
                }
            }
        }
    });
    }
    

            
    // Generate QR dynamically
    let handle_generate_qr = move |_| {
        let host = web_sys::window()
            .and_then(|w| w.location().host().ok())
            .map(|h| {
                if h.contains("127.0.0.1") || h.contains("localhost") {
                    "172.20.10.2:4000".to_string() // replace with your hotspot IP
                } else {
                    h
                }
            })
            .unwrap_or_else(|| "172.20.10.2:4000".to_string());

        let qr_url = format!("http://{}", host);
        let code = QrCode::new(qr_url.as_bytes()).unwrap();
        let svg = code
            .render::<svg::Color>()
            .min_dimensions(300, 300)
            .dark_color(svg::Color("#000000"))
            .light_color(svg::Color("#ffffff"))
            .build();

        let svg_base64 = Base64.encode(svg.as_bytes());
        let qr_data = format!("data:image/svg+xml;base64,{}", svg_base64);
        set_qr_data_url.set(qr_data);
        set_show_qr.set(true);
    };

    view! {
        <div style="width:100vw; height:100vh; position:fixed; top:0; left:0;
            background:linear-gradient(to bottom, #C9AE7C 0%, #E6DDC4 50%, #9E6767 100%);
            overflow:hidden; font-family:'Inter', sans-serif;">

            {/* Decorative overlay shape */}
            <div style="position:absolute; bottom:-100px; right:-100px; width:400px; height:400px;
                background:rgba(201, 174, 124, 0.15); transform:rotate(45deg); border-radius:30px; z-index:0;"></div>

            <div style="position:absolute; left:50px; top:50px; right:50px; bottom:50px;
                background:rgba(255,255,255,0.95); border-radius:16px; border:2px solid #C9AE7C;
                box-shadow:0 8px 32px rgba(0,0,0,0.1); overflow:hidden; display:flex; flex-direction:column; z-index:2;">

                <div style="padding:40px;">
                    <NavBar />
                </div>

                {/* Back Button - Updated to match navbar color */}
                <a href="/modules" style="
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

                {/* Main Content */}
                <div style="flex:1; display:flex; flex-direction:row; justify-content:space-between; align-items:flex-start; padding:0px 60px; gap:40px; overflow-y:auto;">

                    {/* Left Section */}
                    <div style="flex:1; display:flex; flex-direction:column; gap:20px; text-align:center;">
                        <h1 style="font-size:2rem; color:#5c1d3d; font-weight:700; font-family:'Inter', sans-serif; margin:0;">
                            {move || session_details.get().as_ref().map(|s| s.module_title.clone().unwrap_or_default()).unwrap_or("Unknown".into())}
                        </h1>

                        <p style="margin:0; font-size:1.5rem; color:#333; font-family:'Inter', sans-serif; font-weight:500;">
                            "Monday 03 September 2025"
                        </p>
                        <p style="margin:0; font-size:1.25rem; color:#555; font-family:'Inter', sans-serif;">
                            "Van Der Ster 2005"
                        </p>

                        {/* Stats Cards */}
                        <div style="display:flex; gap:16px; flex-wrap:wrap; justify-content:center;">
                            {/* ✅ Card 1 — Updated to navbar color */}
                            <div style="flex:1; min-width:250px; height:320px; background:#5c1d3d; border-radius:12px;
                                border:1px solid #C9AE7C; padding:20px; display:flex; flex-direction:column; gap:10px;
                                box-shadow:0 4px 12px rgba(0,0,0,0.1);">
                                <div style="width:65px; height:65px; align-items:center; justify-content:center;
                                    background-color:rgba(201, 174, 124, 0.3); border-radius:12px; border:1px solid rgba(255,255,255,0.2);
                                    padding:5px; display:flex; margin-left:auto;">
                                    <img src="/33308.png" style="width:40px; height:40px;" />
                                </div>
                                <span style="font-size:1.5rem; color:#eee; font-family:'Inter', sans-serif; font-weight:500;">
                                    "Enrolled Students"
                                </span>
                                <h3 style="font-size:2rem; margin:0; color:white; font-family:'Inter', sans-serif; font-weight:700;">
                                    {move || format!("{}", all_students.get().len())}
                                </h3>
                            </div>

                            {/*  Card 2 — Updated to navbar color */}
                            <div style="flex:1; min-width:250px; height:320px; background:#5c1d3d; border-radius:12px;
                                border:1px solid #C9AE7C; padding:20px; display:flex; flex-direction:column; gap:10px;
                                box-shadow:0 4px 12px rgba(0,0,0,0.1);">
                                <div style="width:65px; height:65px; align-items:center; justify-content:center;
                                    background-color:rgba(201, 174, 124, 0.3); border-radius:12px; border:1px solid rgba(255,255,255,0.2);
                                    padding:5px; display:flex; margin-left:auto;">
                                    <img src="/33308.png" style="width:40px; height:40px;" />
                                </div>

                                <span style="font-size:1.5rem; color:#eee; font-family:'Inter', sans-serif; font-weight:500;">
                                    "Student List"
                                </span>

                                {/* Search Bar */}
                                <input
                                type="text"
                                placeholder="Search students..."
                                on:input=move |ev| {
                                    let query = event_target_value(&ev).to_lowercase();

                                    if query.is_empty() {
                                        set_filtered_students.set(all_students.get());
                                    } else {
                                        let filtered = all_students
                                            .get()
                                            .into_iter()
                                            .filter(|s| {
                                                s.first_name.to_lowercase().contains(&query)
                                                    || s.surname.to_lowercase().contains(&query)
                                                    || s.student_number.to_lowercase().contains(&query)
                                            })
                                            .collect::<Vec<_>>();
                                        set_filtered_students.set(filtered);
                                    }
                                }
                                style="width:100%; padding:8px 12px; margin-top:5px; border:none; border-radius:8px; 
                                    background:rgba(255,255,255,0.9); color:#333; font-size:14px; font-family:'Inter', sans-serif;
                                    transition:background 0.2s;"
                                onfocus="this.style.background='rgba(255,255,255,1)'"
                                onblur="this.style.background='rgba(255,255,255,0.9)'"
                            />

                                {/* Scrollable Student List */}
                                <div style="flex:1; overflow-y:auto; background:rgba(255,255,255,0.08); border-radius:8px; padding:8px; margin-top:8px;">
                                    {move || {
                                        let list = filtered_students.get();

                                        if list.is_empty() {
                                            view! {
                                                <p style="color:white; font-size:16px; text-align:center; font-family:'Inter', sans-serif;">
                                                    "No students found."
                                                </p>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <ul style="list-style:none; padding:0; margin:0;">
                                                    {list.iter().map(|s| view! {
                                                        <li style="
                                                            color:white;
                                                            font-size:14px;
                                                            font-family:'Inter', sans-serif;
                                                            border-bottom:1px solid rgba(255,255,255,0.2);
                                                            padding:6px 4px;
                                                            text-align:left;
                                                        ">
                                                            {format!("{} {} ({})", s.first_name, s.surname, s.student_number)}
                                                        </li>
                                                    }).collect_view()}
                                                </ul>
                                            }.into_any()
                                        }
                                    }}
                          </div>
                            </div>

                        </div>
                    </div>

                    {/* Right Section */}
                    <div style="
                        width:340px;
                        display:flex;
                        flex-direction:column;
                        align-items:center;
                        justify-content:flex-start;
                        gap:20px;
                    ">
                        {/*  Generate QR Button - Updated to gold color */}
                        <button
                            style=move || format!(
                                "width:100%; background:#D4AF37; color:white; border:none;
                                border-radius:12px; padding:14px; font-size:18px; font-weight:600; 
                                font-family:'Inter', sans-serif; cursor:pointer;
                                display:flex; align-items:center; justify-content:center; gap:8px;
                                box-shadow:0 4px 12px rgba(212,175,55,0.4); transition:all 0.2s;
                                opacity:{};",
                                if show_qr.get() { "0.6" } else { "1.0" }
                            )
                            on:click=handle_generate_qr
                            onmouseover="if(this.style.opacity === '1') this.style.background='#B8941F'"
                            onmouseout="this.style.background='#D4AF37'"
                        >
                            <img src="/qe.png" style="width:38px; height:38px;" />
                            "Generate QR"
                        </button>

                        {move || if show_qr.get() {
                            view! {
                                <div style="background:white; border-radius:12px; border:1px solid #C9AE7C;
                                    padding:20px; display:flex; flex-direction:column; align-items:center; gap:12px;
                                    box-shadow:0 4px 12px rgba(0,0,0,0.1);">
                                    <img src={qr_data_url.get()} alt="QR Code" 
                                        style="width:280px; height:280px; border-radius:12px; border:1px solid #C9AE7C;" />
                                    <span style="font-size:16px; font-weight:600; font-family:'Inter', sans-serif; color:#333;">
                                        "5:00"
                                    </span>
                                    <div style="display:flex; gap:10px; width:100%; justify-content:space-between;">
                                        {/* ✅ Expand Button - Updated to navbar color */}
                                        <a href="/qr_bigger" style="flex:1; height:40px; display:flex; align-items:center; justify-content:center;
                                            background-color:#5c1d3d; border-radius:10px; text-decoration:none; color:white;
                                            font-size:14px; font-weight:600; font-family:'Inter', sans-serif;
                                            transition:background 0.2s; box-shadow:0 2px 8px rgba(92,29,61,0.3);"
                                            onmouseover="this.style.background='#7a2450'"
                                            onmouseout="this.style.background='#5c1d3d'">
                                            "Expand"
                                        </a>
                                        <button style="flex:1; height:40px; display:flex; align-items:center; justify-content:center;
                                            background-color:#dc3545; border-radius:10px; border:none; color:white; 
                                            font-size:14px; font-weight:600; font-family:'Inter', sans-serif; cursor:pointer;
                                            transition:background 0.2s; box-shadow:0 2px 8px rgba(220,53,69,0.3);"
                                            on:click=move |_| set_show_qr.set(false)
                                            onmouseover="this.style.background='#c82333'"
                                            onmouseout="this.style.background='#dc3545'"
                                        >
                                            "Hide"
                                        </button>
                                    </div>
                                </div>
                            }.into_any()
                        } else {
                            view! {}.into_any()
                        }}
                    </div>
                </div>
            </div>
        </div>
  
    }
}
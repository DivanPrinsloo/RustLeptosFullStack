use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use crate::components::NavBar;
use crate::routes::auth::{get_module_by_code, update_module_details};
use gloo_timers::future::TimeoutFuture;

#[component]
pub fn EditModulePage() -> impl IntoView {
    let params = use_params_map();
    let module_code = move || params.with(|p| p.get("module_code").unwrap_or_default());

    // Signals for form fields
    let (module_title, set_module_title) = signal(String::new());
    let (schedule, set_schedule) = signal(String::new());
    let (building, set_building) = signal(String::new());
    let (room, set_room) = signal(String::new());
    let (credits, set_credits) = signal(String::new());

    //  Toast notification signals
    let (notification, set_notification) = signal(Option::<String>::None);
    let (is_success, set_is_success) = signal(false);

    //  Fetch current module details when page loads
    #[cfg(target_arch = "wasm32")]
    {
        let module_code = module_code();
        leptos::task::spawn_local(async move {
            match get_module_by_code(module_code.clone()).await {
                Ok(module) => {
                    set_module_title.set(module.module_title.unwrap_or_default());
                    set_schedule.set(module.next_session_date.unwrap_or_default());
                    set_building.set(module.building_name.unwrap_or_default());
                    set_room.set(module.room_number.unwrap_or_default());
                    set_credits.set(module.credits.map(|c| c.to_string()).unwrap_or_default());
                }
                Err(e) => {
                    leptos::logging::log!("⚠️ Failed to fetch module: {:?}", e);
                }
            }
        });
    }

    //  Save handler
    let handle_save = move |_| {
        let code = module_code();
        let title = module_title.get();
        let sched = schedule.get();
        let build = building.get();
        let room_num = room.get();
        let creds = credits.get().parse::<i32>().unwrap_or(0); // convert credits to integer

        let set_notification = set_notification.clone();
        let set_is_success = set_is_success.clone();

        leptos::task::spawn_local(async move {
            match update_module_details(code.clone(), title, sched, build, room_num, creds).await {
                Ok(_) => {
                    leptos::logging::log!("✅ Module updated successfully!");
                    set_is_success.set(true);
                    set_notification.set(Some("Module updated successfully!".to_string()));
                }
                Err(e) => {
                    leptos::logging::log!("⚠️ Error updating module: {:?}", e);
                    set_is_success.set(false);
                    set_notification.set(Some("Failed to update module.".to_string()));
                }
            }

            // Auto-hide notification after 3 seconds
            let set_notification_clone = set_notification.clone();
            leptos::task::spawn_local(async move {
                TimeoutFuture::new(3000).await;
                set_notification_clone.set(None);
            });
        });
    };

    //  View
    view! {
        <div style="width:100vw; height:100vh; position:fixed; top:0; left:0;
            background:linear-gradient(to bottom, #C9AE7C 0%, #E6DDC4 50%, #9E6767 100%); 
            overflow:hidden; font-family:'Inter', sans-serif;">
            
            {/* Decorative overlay shape */}
            <div style="position:absolute; bottom:-100px; right:-100px; width:400px; height:400px;
                background:rgba(201, 174, 124, 0.15); transform:rotate(45deg); border-radius:30px; z-index:0;"></div>

            <div style="position:absolute; left:50px; top:50px; right:50px; bottom:50px;
                background:rgba(255,255,255,0.95); border-radius:16px; border:2px solid #C9AE7C;
                box-shadow:0 8px 32px rgba(0,0,0,0.1); display:flex; flex-direction:column; z-index:2;">
                
                <div style="padding:40px;">
                    <NavBar />
                </div>

                {/*  Back Button  */}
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

                {/*  Heading  */}
                <h1 style="
                    position:absolute;
                    top:175px;
                    left:200px;
                    right:40px;
                    text-align:center; 
                    font-size:2rem; 
                    color:#5c1d3d; 
                    font-weight:700; 
                    font-family:'Inter', sans-serif; 
                    margin:0;
                    display:flex;
                    align-items:center;
                    justify-content:center;
                    height:48px;
                ">
                    {format!("Edit Module: {}", module_code())}
                </h1>

                <div style="padding:20px 40px 40px 40px; display:flex; flex-direction:column; gap:24px; overflow-y:auto; margin-top:120px;">
                    
                    <div style="display:flex; gap:40px; justify-content:center; align-items:flex-start; flex-wrap:wrap;">
                        <img src="/computer-image-660.jpg" 
                            style="width:200px; height:200px; border-radius:50%; border:3px solid #C9AE7C; 
                                object-fit:cover; box-shadow:0 4px 12px rgba(0,0,0,0.1);" />

                        <div style="flex:1; display:flex; flex-direction:column; gap:16px; max-width:600px; min-width:300px;">
                            <input type="text"
                                prop:value=module_title
                                on:input=move |ev| set_module_title.set(event_target_value(&ev))
                                placeholder="Module Title"
                                style="padding:14px 16px; border-radius:12px; border:2px solid #ddd; 
                                    font-size:16px; font-family:'Inter', sans-serif; background:#f8f8f8;
                                    transition:border-color 0.2s, background 0.2s;"
                                onfocus="this.style.borderColor='#5c1d3d'; this.style.background='#fff';"
                                onblur="this.style.borderColor='#ddd'; this.style.background='#f8f8f8';" />

                            <input type="text"
                                prop:value=schedule
                                on:input=move |ev| set_schedule.set(event_target_value(&ev))
                                placeholder="Days (e.g., Tue/Thu)"
                                style="padding:14px 16px; border-radius:12px; border:2px solid #ddd; 
                                    font-size:16px; font-family:'Inter', sans-serif; background:#f8f8f8;
                                    transition:border-color 0.2s, background 0.2s;"
                                onfocus="this.style.borderColor='#5c1d3d'; this.style.background='#fff';"
                                onblur="this.style.borderColor='#ddd'; this.style.background='#f8f8f8';" />

                            <input type="text"
                                prop:value=building
                                on:input=move |ev| set_building.set(event_target_value(&ev))
                                placeholder="Building"
                                style="padding:14px 16px; border-radius:12px; border:2px solid #ddd; 
                                    font-size:16px; font-family:'Inter', sans-serif; background:#f8f8f8;
                                    transition:border-color 0.2s, background 0.2s;"
                                onfocus="this.style.borderColor='#5c1d3d'; this.style.background='#fff';"
                                onblur="this.style.borderColor='#ddd'; this.style.background='#f8f8f8';" />

                            <input type="text"
                                prop:value=room
                                on:input=move |ev| set_room.set(event_target_value(&ev))
                                placeholder="Room Number"
                                style="padding:14px 16px; border-radius:12px; border:2px solid #ddd; 
                                    font-size:16px; font-family:'Inter', sans-serif; background:#f8f8f8;
                                    transition:border-color 0.2s, background 0.2s;"
                                onfocus="this.style.borderColor='#5c1d3d'; this.style.background='#fff';"
                                onblur="this.style.borderColor='#ddd'; this.style.background='#f8f8f8';" />

                            {/*  Credits input */}
                            <input type="number"
                                prop:value=credits
                                on:input=move |ev| set_credits.set(event_target_value(&ev))
                                placeholder="Module Credits"
                                style="padding:14px 16px; border-radius:12px; border:2px solid #ddd; 
                                    font-size:16px; font-family:'Inter', sans-serif; background:#f8f8f8;
                                    transition:border-color 0.2s, background 0.2s;"
                                onfocus="this.style.borderColor='#5c1d3d'; this.style.background='#fff';"
                                onblur="this.style.borderColor='#ddd'; this.style.background='#f8f8f8';" />

                            <button on:click=handle_save
                                style="margin-top:10px; padding:16px; border:none; border-radius:12px;
                                    background:#5c1d3d; color:white; font-size:18px; font-weight:700; 
                                    cursor:pointer; font-family:'Inter', sans-serif;
                                    box-shadow:0 4px 12px rgba(92,29,61,0.3); transition:background 0.2s, transform 0.1s;"
                                onmouseover="this.style.background='#7a2450'"
                                onmouseout="this.style.background='#5c1d3d'"
                                onmousedown="this.style.transform='scale(0.98)'"
                                onmouseup="this.style.transform='scale(1)'">
                                "Save"
                            </button>
                        </div>
                    </div>
                </div>
            </div>

            {/*  Notification Popup */}
            <Show when=move || notification.get().is_some()>
                <div style=move || format!(
                    "position:fixed; bottom:30px; right:30px; padding:16px 24px;
                     border-radius:12px; color:white; font-size:16px; font-weight:600;
                     font-family:'Inter', sans-serif;
                     background:{}; box-shadow:0 6px 20px rgba(0,0,0,0.3);
                     transition:opacity 0.3s; z-index:9999; animation:slideIn 0.3s ease-out;",
                    if is_success.get() { "#28a745" } else { "#dc3545" }
                )>
                    {move || notification.get().unwrap_or_default()}
                </div>
            </Show>

            <style>
                "@keyframes slideIn {
                    from { transform: translateX(400px); opacity: 0; }
                    to { transform: translateX(0); opacity: 1; }
                }"
            </style>
        </div>
    }
}
use leptos::prelude::*;
use crate::components::NavBar;
use crate::routes::auth::{get_modules_by_lecturer, get_sessions_by_lecturer, LecturerSession, LecturerModule};

use web_sys::window;

#[component]
pub fn ModulePage() -> impl IntoView {
    // Signals to hold fetched modules
  let (modules, set_modules) = signal(Vec::<LecturerModule>::new());


    let (loading, set_loading) = signal(true);

    // Fetch lecturer modules using their email from localStorage
    #[cfg(target_arch = "wasm32")]
    {
        leptos::task::spawn_local(async move {
            if let Some(win) = window() {
                if let Ok(Some(storage)) = win.local_storage() {
                   if let Ok(Some(name)) = storage.get_item("user_name") {
                        leptos::logging::log!("📚 Fetching modules for lecturer: {}", name);
                        match get_modules_by_lecturer(name.clone()).await {

                            Ok(mods) => {
                              set_modules.set(mods);

                            }
                            Err(e) => leptos::logging::log!("⚠️ Error fetching modules: {:?}", e),
                        }
                    }
                }
            }
            set_loading.set(false);
        });
    }

    let (sessions, set_sessions) = signal(Vec::<LecturerSession>::new());

        //  Fetch lecturer sessions using their name from localStorage
        #[cfg(target_arch = "wasm32")]
        {
            leptos::task::spawn_local(async move {
                if let Some(win) = window() {
                    if let Ok(Some(storage)) = win.local_storage() {
                        if let Ok(Some(name)) = storage.get_item("user_name") {
                            leptos::logging::log!("📅 Fetching sessions for lecturer: {}", name);
                            match get_sessions_by_lecturer(name.clone()).await {
                                Ok(s) => set_sessions.set(s),
                                Err(e) => leptos::logging::log!("⚠️ Error fetching sessions: {:?}", e),
                            }
                        }
                    }
                }
            });
        }

    //  View
    view! {
        <div class="modules-container">
            <div class="modules-overlay"></div>

            <div class="modules-main-content">
                <div class="modules-inner">
                    <NavBar />

                    <h1 class="modules-page-title">"Module Overview"</h1>

                    <div class="modules-layout">
                        {/*  LEFT GRID - 4 PANELS */}
                        <div class="modules-grid">
                            <Show
                                when=move || !loading.get()
                                fallback=move || view! {
                                    <p style="font-size:18px;color:#555;">"Loading modules..."</p>
                                }
                            >
                                {
                                    move || {
                                        let mods = modules.get();
                                        // Always display 4 slots — fill missing ones with placeholders
                                        let filled = (0..4).map(|i| mods.get(i).cloned()).collect::<Vec<_>>();

                                        filled.into_iter().map(|slot| {
                                          match slot {
                                                Some(m) => view! {
                                                    <a href={format!("/edit_module/{}", m.module_code)} class="module-card">

                                                        <img src="/compsci.jpeg" alt="Module Image" class="module-icon" />
                                                        <h3 class="module-title">{m.module_title.clone().unwrap_or("Untitled".into())}</h3>

                                                        <div class="module-info">
                                                            <img src="/Cal.png" class="module-info-icon" />
                                                            <span>{m.next_session_date.clone().unwrap_or("No upcoming date".into())}</span>
                                                        </div>

                                                        <div class="module-info">
                                                            <img src="/loc.png" class="module-info-icon-small" />
                                                            <span>{format!(
                                                                "{} {}",
                                                                m.building_name.clone().unwrap_or("—".into()),
                                                                m.room_number.clone().unwrap_or("".into())
                                                            )}</span>
                                                        </div>

                                                        <div class="module-footer">
                                                            <span class="module-code">{format!("({})", m.module_code)}</span>
                                                            <span>{m.credits.map(|c| c.to_string()).unwrap_or_else(|| "—".into())}</span>
                                                        </div>

                                                    </a>
                                                }.into_any(),

                                                None => view! {
                                                    <div class="module-card empty-card">
                                                        <h3 class="module-title">"No Module"</h3>
                                                        <p style="color:#888;">"—"</p>
                                                    </div>
                                                }.into_any(),
                                            }

                                        }).collect::<Vec<_>>()
                                    }
                                }
                            </Show>
                        </div>

                        {/*  RIGHT PANEL */}
                        <div class="upcoming-list">
                            <Show
                                when=move || !sessions.get().is_empty()
                                fallback=move || view! {
                                    <p style="color:#777;">"No upcoming sessions scheduled."</p>
                                }
                            >
                                {
                                    move || sessions.get().into_iter().map(|s| {
                                        view! {
                                            <a
                                                href={format!("/up_coming/{}", s.id.map(|x| x.to_string()).unwrap_or_default())}
                                                class="upcoming-card"
                                            >
                                                <strong class="upcoming-card-title">{s.module_title.unwrap_or("Untitled Module".into())}</strong>
                                                <span class="upcoming-card-code">{s.session_name.unwrap_or("-".into())}</span>
                                                <span class="upcoming-card-time">
                                                    {format!(
                                                        "{} • {} - {}",
                                                        s.session_date.clone().unwrap_or("-".into()),
                                                        s.start_time.clone().unwrap_or("-".into()),
                                                        s.end_time.clone().unwrap_or("-".into())
                                                    )}
                                                </span>
                                                <span class="upcoming-card-location">
                                                    {format!(
                                                        "{} {}",
                                                        s.building_name.clone().unwrap_or("-".into()),
                                                        s.room_number.clone().unwrap_or("-".into())
                                                    )}
                                                </span>
                                            </a>
                                        }
                                    }).collect::<Vec<_>>()
                                }
                            </Show>
                        </div>

                    </div>
                </div>
            </div>
        </div>
    }
}
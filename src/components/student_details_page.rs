use leptos::*;
use leptos::prelude::*;
use web_sys::window;
use crate::routes::auth::get_student_by_number; //  import server function

#[component]
pub fn StudentDetailsPage() -> impl IntoView {
    let (student_email, set_student_email) = signal(String::new());
    let (student_number, set_student_number) = signal(String::new());
    let (error, set_error) = signal(String::new());
    let (loading, set_loading) = signal(false);

    view! {
        <div style="
            width:100vw;
            height:100vh;
            display:flex;
            justify-content:center;
            align-items:center;
            background:#e5e5e5;
        ">
            <div style="
                width:100%;
                max-width:390px;
                height:844px;
                border-radius:32px;
                background:#f5f5f5;
                box-shadow:0 4px 20px rgba(0,0,0,0.15);
                display:flex;
                flex-direction:column;
                justify-content:center;
                align-items:center;
                padding:24px;
                text-align:center;
            ">
                <div style="
                    width:75%;
                    background:white;
                    border-radius:24px;
                    padding:30px 20px;
                    box-shadow:0 8px 32px rgba(0,0,0,0.1);
                    display:flex;
                    flex-direction:column;
                    align-items:center;
                ">
                    <h2 style="color:#333; font-size:22px; margin-bottom:30px; font-weight:600;">
                        "Enter Email and Student Number"
                    </h2>

                    <input 
                        type="text"
                        placeholder="Student Email"
                        on:input=move |ev| {
                            set_student_email.set(event_target_value(&ev));
                            set_error.set(String::new());
                        }
                        style="
                            width:90%;
                            padding:16px;
                            margin-bottom:16px;
                            border:none;
                            border-radius:25px;
                            background:#f0f0f0;
                            font-size:16px;
                            outline:none;
                            box-sizing:border-box;
                        "
                    />

                    <input
                        type="text"
                        placeholder="Student Number"
                        on:input=move |ev| {
                            set_student_number.set(event_target_value(&ev));
                            set_error.set(String::new());
                        }
                        style="
                            width:90%;
                            padding:16px;
                            margin-bottom:30px;
                            border:none;
                            border-radius:25px;
                            background:#f0f0f0;
                            font-size:16px;
                            outline:none;
                            box-sizing:border-box;
                        "
                    />

                    <button
                        on:click=move |_| {
                            let email = student_email.get();
                            let number = student_number.get();

                            if email.trim().is_empty() || number.trim().is_empty() {
                                set_error.set("Please enter both fields.".to_string());
                                return;
                            }

                            set_loading.set(true);
                            leptos::task::spawn_local(async move {
                                match get_student_by_number(number.clone(), email.clone()).await {
                                    Ok(response) => {
                                        if response.success {
                                            if let Some(win) = window() {
                                                if let Ok(Some(storage)) = win.local_storage() {
                                                    let _ = storage.set_item("student_email", &email);
                                                    let _ = storage.set_item("student_number", &number);
                                                }
                                            }
                                            let _ = window().unwrap().location().set_href("/student_details_confirmation");
                                        } else {
                                            set_error.set(response.message);
                                        }
                                    }
                                    Err(e) => {
                                        set_error.set(format!("Error: {:?}", e));
                                    }
                                }
                                set_loading.set(false);
                            });
                        }
                        style="
                            width:80%;
                            padding:14px;
                            border:none;
                            border-radius:25px;
                            background:#5c1d3d;
                            color:white;
                            font-size:16px;
                            font-weight:600;
                            cursor:pointer;
                        "
                    >
                        {move || if loading.get() { "Checking..." } else { "Submit" }}
                    </button>

                    {move || (!error.get().is_empty()).then(|| view! {
                        <p style="
                            color:#dc2626;
                            font-size:14px;
                            margin-top:16px;
                            text-align:center;
                            font-weight:500;
                        ">
                            {error.get()}
                        </p>
                    })}
                </div>
            </div>
        </div>
    }
}

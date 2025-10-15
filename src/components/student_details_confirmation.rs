use leptos::prelude::*;
use chrono::Local; // ⏰ chrono gives local time directly

#[component]
pub fn StudentDetailsConfirmation() -> impl IntoView {
    // Get local time immediately when the component loads
    let now = Local::now();
    let formatted_time = now.format("%I:%M%p on %b %d, %Y").to_string(); 
    // Example output: "02:34PM on Oct 6, 2025"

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
                    width:150px;
                    height:150px;
                    background:#4CAF50;
                    border-radius:50%;
                    display:flex;
                    justify-content:center;
                    align-items:center;
                    margin-bottom:30px;
                ">
                    <div style="
                        width:60px;
                        height:30px;
                        border-left:4px solid white;
                        border-bottom:4px solid white;
                        transform:rotate(-45deg);
                        margin-top:-10px;
                        margin-left:10px;
                    "></div>
                </div>

                <h2 style="
                    color:#333; 
                    font-size:24px; 
                    margin-bottom:30px; 
                    font-weight:600;
                    line-height:1.2;
                    max-width:320px;
                ">
                    "Hooray! You have successfully logged your attendance."
                </h2>

                <p style="
                    color:#666; 
                    font-size:14px; 
                    margin-bottom:8px;
                    font-weight:500;
                ">
                    {format!("Attendance logged at {}", formatted_time)}
                </p>

                <p style="
                    color:#666; 
                    font-size:14px; 
                    margin-bottom:50px;
                    font-weight:500;
                ">
                    "Location: Van Der Stel, Room 2005"
                </p>

                <button 
                    on:click=move |_| {
                        web_sys::window()
                            .unwrap()
                            .location()
                            .set_href("/student_login_page")
                            .unwrap();
                    }
                    style="
                        width:60%;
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
                    "Login"
                </button>
            </div>
        </div>
    }
}

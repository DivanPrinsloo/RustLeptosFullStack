use leptos::*;
use leptos::prelude::ElementChild;
use leptos::prelude::StyleAttribute;
use leptos::prelude::OnAttribute;

#[component]
pub fn LandingPage() -> impl IntoView {
    view! {
        <div style="
            width:100vw; 
            height:100vh; 
            display:flex; 
            justify-content:center; 
            align-items:center; 
            background:#f5f5f5;
        ">
            <div style="
                width:100%; 
                max-width:390px;   
                height:844px;      
                border-radius:32px; 
                background:white;
                box-shadow:0 4px 20px rgba(0,0,0,0.15);
                display:flex;
                flex-direction:column;
                justify-content:space-between;  /* Changed from center */
                align-items:center;
                padding:24px;
                text-align:center;
        ">
                <div style="flex:1; display:flex; flex-direction:column; justify-content:center; align-items:center;">
                    <img 
                        src="/attendify_logo.png" 
                        alt="Attendify Logo" 
                        style="width:220px; height:180px; margin-bottom:20px;"
                    />
                    
                    <p style="color:#555; font-size:15px; margin-bottom:40px; line-height:1.4;">
                        "Welcome! Please verify your location to mark attendance."
                    </p>
                </div>

                <button 
                    style="
                        width:85%; 
                        padding:14px; 
                        border:none; 
                        border-radius:10px; 
                        background:#5c1d3d; 
                        color:white; 
                        font-size:16px; 
                        font-weight:600; 
                        cursor:pointer;
                        margin-top:auto;
                        margin-bottom:40px;
                    "
                     on:click=move |_| {
                        web_sys::window()
                            .unwrap()
                            .location()
                            .set_href("/location_permission_page")
                            .unwrap();
    }
                >
                    "Get Started"
                </button>
            </div>
        </div>
    }
}
use leptos::prelude::*;


#[component]
pub fn Button() -> impl IntoView {
    view! {
  {/* Right: Form Fields */}
        <div style="flex:1; display:flex; flex-direction:column; gap:16px; max-width:800px;">
            <button
                style="
                    position:absolute;
                    right:32px;
                    bottom:32px;
                    padding:16px 32px;
                    border:none;
                    border-radius:8px;
                    background: #7e274b;
                    color:white;
                    font-size:18px;
                    font-weight:bold;
                    box-shadow:0 2px 8px rgba(0,0,0,0.08);
                    cursor:pointer;
                ">
                "Save Changes"
            </button>
        </div>
    }
}
        
                    
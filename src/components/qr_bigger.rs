use leptos::prelude::*;
use crate::components::NavBar;
use qrcode::QrCode;
use qrcode::render::svg;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as Base64;

#[component]
pub fn QrBigger() -> impl IntoView {
    //  Dynamically determine host or fallback to your LAN IP
    let host = web_sys::window()
        .and_then(|w| w.location().host().ok())
        .map(|h| {
            if h.contains("127.0.0.1") || h.contains("localhost") {
                "172.20.10.2:4000".to_string() //  fallback to hotspot IP
            } else {
                h
            }
        })
        .unwrap_or_else(|| "172.20.10.2:4000".to_string());

    //  Build full URL using detected host
    let url = format!("http://{}", host);
    let code = QrCode::new(&url).unwrap();
    let svg = code
        .render::<svg::Color>()
        .min_dimensions(350, 350)
        .dark_color(svg::Color("#000000"))
        .light_color(svg::Color("#ffffff"))
        .build();

    // Encode SVG to base64
    let svg_base64 = Base64.encode(svg.as_bytes());
    let qr_data_url = format!("data:image/svg+xml;base64,{}", svg_base64);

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

                {/* Back Button */}
                <a href="/up_coming" style="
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

                {/*  QR Card aligned with back button */}
                <div style="position:absolute; top:175px; right:40px; left:200px; bottom:40px; 
                    display:flex; align-items:center; justify-content:center;">
                    
                    <div style="background:white; border-radius:16px; border:2px solid #C9AE7C; 
                        padding:24px; box-shadow:0 6px 20px rgba(0,0,0,0.15); display:flex; flex-direction:column; 
                        align-items:center; gap:20px; width:100%; max-width:450px;">
                        
                        <img src={qr_data_url} alt="QR Code" 
                            style="width:100%; max-width:350px; height:auto; border-radius:12px; border:1px solid #C9AE7C;" />

                        <h3 style="font-size:1.75rem; color:#5c1d3d; font-weight:700; 
                            font-family:'Inter', sans-serif; margin:0; text-align:center;">
                            "Scan to Attend"
                        </h3>

                        <p style="font-size:1rem; color:#555; font-family:'Inter', sans-serif; 
                            margin:0; text-align:center; line-height:1.5;">
                            "Point your camera at the QR code to mark attendance"
                        </p>
                    </div>
                </div>
            </div>
        </div>
    }
}
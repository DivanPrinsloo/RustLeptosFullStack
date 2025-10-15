use leptos::prelude::*;

#[component]
pub fn StudentProfilePage() -> impl IntoView {
    let (is_editing, set_is_editing) = signal(false);
    let (show_popup, set_show_popup) = signal(false);

    // Example signals for fields
    let (full_name, set_full_name) = signal("John Doe".to_string());
    let (email, set_email) = signal("johndoe@student.ac.za".to_string());
    let (password, set_password) = signal("xxxxxxxxxxxxxxxxxxxx".to_string());
    let (phone, set_phone) = signal("+27 23-456-7890".to_string());
    let (country, set_country) = signal("South Africa".to_string());
    let (gender, set_gender) = signal("Male".to_string());
    let (university, set_university) = signal("Stellenbosch University".to_string());

    // Event handlers
    let edit_click = move |_| set_is_editing.set(true);
    let cancel_click = move |_| set_is_editing.set(false);
    let save_click = move |_| {
        set_is_editing.set(false);
        set_show_popup.set(true);
        // Auto-hide popup after 3 seconds
        set_timeout(
            move || set_show_popup.set(false),
            std::time::Duration::from_millis(3000),
        );
    };
    let logout_click = move |_| {
        if let Some(window) = web_sys::window() {
            let _ = window.location().set_href("/student_login_page");
        }
    };

    //  Full list of countries
    let countries = vec![
        "Afghanistan", "Albania", "Algeria", "Andorra", "Angola", "Antigua and Barbuda", "Argentina", "Armenia",
        "Australia", "Austria", "Azerbaijan", "Bahamas", "Bahrain", "Bangladesh", "Barbados", "Belarus", "Belgium",
        "Belize", "Benin", "Bhutan", "Bolivia", "Bosnia and Herzegovina", "Botswana", "Brazil", "Brunei", "Bulgaria",
        "Burkina Faso", "Burundi", "Cambodia", "Cameroon", "Canada", "Cape Verde", "Central African Republic", "Chad",
        "Chile", "China", "Colombia", "Comoros", "Congo", "Costa Rica", "Croatia", "Cuba", "Cyprus", "Czech Republic",
        "Democratic Republic of the Congo", "Denmark", "Djibouti", "Dominica", "Dominican Republic", "Ecuador", "Egypt",
        "El Salvador", "Equatorial Guinea", "Eritrea", "Estonia", "Eswatini", "Ethiopia", "Fiji", "Finland", "France",
        "Gabon", "Gambia", "Georgia", "Germany", "Ghana", "Greece", "Grenada", "Guatemala", "Guinea", "Guinea-Bissau",
        "Guyana", "Haiti", "Honduras", "Hungary", "Iceland", "India", "Indonesia", "Iran", "Iraq", "Ireland", "Israel",
        "Italy", "Ivory Coast", "Jamaica", "Japan", "Jordan", "Kazakhstan", "Kenya", "Kiribati", "Kuwait", "Kyrgyzstan",
        "Laos", "Latvia", "Lebanon", "Lesotho", "Liberia", "Libya", "Liechtenstein", "Lithuania", "Luxembourg",
        "Madagascar", "Malawi", "Malaysia", "Maldives", "Mali", "Malta", "Marshall Islands", "Mauritania", "Mauritius",
        "Mexico", "Micronesia", "Moldova", "Monaco", "Mongolia", "Montenegro", "Morocco", "Mozambique", "Myanmar",
        "Namibia", "Nauru", "Nepal", "Netherlands", "New Zealand", "Nicaragua", "Niger", "Nigeria", "North Korea",
        "North Macedonia", "Norway", "Oman", "Pakistan", "Palau", "Palestine", "Panama", "Papua New Guinea", "Paraguay",
        "Peru", "Philippines", "Poland", "Portugal", "Qatar", "Romania", "Russia", "Rwanda", "Saint Kitts and Nevis",
        "Saint Lucia", "Saint Vincent and the Grenadines", "Samoa", "San Marino", "Sao Tome and Principe", "Saudi Arabia",
        "Senegal", "Serbia", "Seychelles", "Sierra Leone", "Singapore", "Slovakia", "Slovenia", "Solomon Islands",
        "Somalia", "South Africa", "South Korea", "South Sudan", "Spain", "Sri Lanka", "Sudan", "Suriname", "Sweden",
        "Switzerland", "Syria", "Taiwan", "Tajikistan", "Tanzania", "Thailand", "Togo", "Tonga", "Trinidad and Tobago",
        "Tunisia", "Turkey", "Turkmenistan", "Tuvalu", "Uganda", "Ukraine", "United Arab Emirates", "United Kingdom",
        "United States", "Uruguay", "Uzbekistan", "Vanuatu", "Vatican City", "Venezuela", "Vietnam", "Yemen", "Zambia",
        "Zimbabwe"
    ];

    view! {
        <div style="width:100vw; height:100vh; position:fixed; top:0; left:0;
            background:#f5f5f5; display:flex; justify-content:center; align-items:center;">
            
            <div style="width:100%; max-width:420px; height:860px; border-radius:28px;
                background:#fff; box-shadow:0 4px 20px rgba(0,0,0,0.12);
                display:flex; flex-direction:column; overflow:auto; position:relative;">
                
                {/* Header */}
                <div style="padding:14px 16px; border-bottom:1px solid #ddd; display:flex; align-items:center;">
                    <button
                        on:click=move |_| {
                            if let Some(window) = web_sys::window() {
                                let _ = window.location().set_href("/student_module_page");
                            }
                        }
                        style="
                            background:none;
                            border:none;
                            color:#5c1d3d;
                            font-size:1.1rem;
                            font-weight:600;
                            cursor:pointer;
                            margin-right:8px;
                        "
                    >
                        "←"
                    </button>
                    <h1 style="flex:1; text-align:center; color:#5c1d3d; font-size:28px; font-weight:700; margin:0;">
                        {move || if is_editing.get() { "Edit Profile" } else { "Profile" }}
                    </h1>
                </div>

                // Profile header - only show when not editing
                {move || (!is_editing.get()).then_some(view! {
                    <div style="display:flex; flex-direction:column; align-items:center; padding:22px;">
                        <div style="width:105px; height:105px; border-radius:50%; background:#ddd;"></div>
                        <h2 style="margin:0.6rem 0 0 0; font-size:1.25rem; font-weight:bold; color:#333;">
                            {full_name.get()}
                        </h2>
                        <p style="margin:0.25rem 0; font-size:0.95rem; color:#555;">
                            {email.get()} " | " {phone.get()}
                        </p>
                    </div>
                })}

                // Editable form
                <div style="flex:1; padding:20px; display:flex; flex-direction:column; gap:0.8rem;">
                    <input type="text"
                        prop:value=move || full_name.get()
                        on:input=move |ev| set_full_name.set(event_target_value(&ev))
                        disabled=move || !is_editing.get()
                        style="padding:0.7rem; border:1px solid #ccc; border-radius:8px; font-size:0.95rem;" />

                    <input type="email"
                        prop:value=move || email.get()
                        on:input=move |ev| set_email.set(event_target_value(&ev))
                        disabled=move || !is_editing.get()
                        style="padding:0.7rem; border:1px solid #ccc; border-radius:8px; font-size:0.95rem;" />

                    <input type="password"
                        prop:value=move || password.get()
                        on:input=move |ev| set_password.set(event_target_value(&ev))
                        disabled=move || !is_editing.get()
                        style="padding:0.7rem; border:1px solid #ccc; border-radius:8px; font-size:0.95rem;" />

                    <input type="text"
                        prop:value=move || phone.get()
                        on:input=move |ev| set_phone.set(event_target_value(&ev))
                        disabled=move || !is_editing.get()
                        style="padding:0.7rem; border:1px solid #ccc; border-radius:8px; font-size:0.95rem;" />

                    {/* Country Dropdown */}
                    <select
                        on:change=move |ev| set_country.set(event_target_value(&ev))
                        disabled=move || !is_editing.get()
                        style="padding:0.7rem; border:1px solid #ccc; border-radius:8px; font-size:0.95rem;"
                    >
                        {countries.iter().map(|c| view! {
                            <option value={c.to_string()} selected={country.get() == *c}>
                                {*c}
                            </option>
                        }).collect_view()}
                    </select>

                    {/* Gender Dropdown */}
                    <select
                        on:change=move |ev| set_gender.set(event_target_value(&ev))
                        disabled=move || !is_editing.get()
                        style="padding:0.7rem; border:1px solid #ccc; border-radius:8px; font-size:0.95rem;"
                    >
                        <option value="Male" selected={gender.get() == "Male"}>"Male"</option>
                        <option value="Female" selected={gender.get() == "Female"}>"Female"</option>
                        <option value="Other" selected={gender.get() == "Other"}>"Other"</option>
                    </select>

                    <input type="text"
                        prop:value=move || university.get()
                        on:input=move |ev| set_university.set(event_target_value(&ev))
                        disabled=move || !is_editing.get()
                        style="padding:0.7rem; border:1px solid #ccc; border-radius:8px; font-size:0.95rem;" />
                </div>

                // Buttons - Fixed with .into_any()
                <div style="padding:18px; display:flex; gap:10px;">
                    {move || if is_editing.get() {
                        view! {
                            <div style="display:flex; gap:10px; width:100%;">
                                <button
                                    on:click=cancel_click
                                    style="flex:1; background:#b23b3b; color:white; padding:0.7rem; border:none; border-radius:8px; font-size:0.95rem; font-weight:bold;">
                                    "Cancel"
                                </button>
                                <button
                                    on:click=save_click
                                    style="flex:1; background:#5c1d3d; color:white; padding:0.7rem; border:none; border-radius:8px; font-size:0.95rem; font-weight:bold;">
                                    "Save Changes"
                                </button>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <div style="display:flex; gap:10px; width:100%;">
                                <button
                                    on:click=logout_click
                                    style="flex:1; background:#b23b3b; color:white; padding:0.7rem; border:none; border-radius:8px; font-size:0.95rem; font-weight:bold;">
                                    "Sign Out"
                                </button>
                                <button
                                    on:click=edit_click
                                    style="flex:1; background:#5c1d3d; color:white; padding:0.7rem; border:none; border-radius:8px; font-size:0.95rem; font-weight:bold;">
                                    "Edit ✏"
                                </button>
                            </div>
                        }.into_any()
                    }}
                </div>

                // Popup
                {move || show_popup.get().then_some(view! {
                    <div style="
                        position:absolute;
                        bottom:80px;
                        left:50%;
                        transform:translateX(-50%);
                        width:90%;
                        padding:1rem;
                        background:#e6ffed;
                        border:1px solid #4caf50;
                        border-radius:8px;
                        color:#2e7d32;
                        font-weight:bold;
                        font-size:1.5rem;
                        box-shadow:0 2px 10px rgba(0,0,0,0.15);
                    ">
                        <button
                            on:click=move |_| set_show_popup.set(false)
                            style="
                                position:absolute;
                                top:6px;
                                right:10px;
                                background:none;
                                border:none;
                                font-size:16px;
                                cursor:pointer;
                                color:#333;
                            "
                        >
                            "✖"
                        </button>
                        "✅ Profile updated successfully."
                    </div>
                })}
            </div>
        </div>
    }
}
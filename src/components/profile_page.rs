use leptos::prelude::*;

use crate::components::NavBar;

#[component]
pub fn ProfilePage() -> impl IntoView {
    let (is_editing, set_is_editing) = signal(false);
    let (show_popup, set_show_popup) = signal(false);

    // Example signals for fields
    let (full_name, set_full_name) = signal("Robert Brown".to_string());
    let (email, set_email) = signal("dr.brown@university.ac.za".to_string());
    let (password, set_password) = signal("xxxxxxxxxxxxxxxxxxxx".to_string());
    let (phone, set_phone) = signal("+27 23-456-7890".to_string());
    let (country, set_country) = signal("South Africa".to_string());
    let (gender, set_gender) = signal("Male".to_string());
    let (university, set_university) = signal("Stellenbosch University".to_string());

    view! {
        <div class="modules-container">
            <div class="modules-overlay"></div>

            <div class="modules-main-content">
                <div class="modules-inner">
                    <NavBar />

                    <section style="padding:1rem; display:flex; justify-content:center;">
                        <div style="
                            width:100%;
                            max-width:650px;
                            background:white;
                            border-radius:10px;
                            padding:1.5rem;
                            margin-top:1rem;
                        ">
                            <h1 style="text-align:center; color:#5c1d3d; font-size:1.6rem; margin-bottom:1.2rem;">
                                {move || if is_editing.get() { "Edit Profile" } else { "Profile" }}
                            </h1>

                            {/* Profile picture + name */}
                            {move || if !is_editing.get() {
                                view! {
                                    <div style="display:flex; flex-direction:column; align-items:center; margin-bottom:1rem;">
                                        <div style="width:90px; height:90px; border-radius:50%; background:#ddd;"></div>
                                        <h2 style="margin:0.5rem 0 0 0; font-size:1.2rem; font-weight:bold; color:#333;">
                                            {full_name.get()}
                                        </h2>
                                        <p style="margin:0.2rem 0; font-size:0.9rem; color:#555;">
                                            {email.get()} " | " {phone.get()}
                                        </p>
                                    </div>
                                }
                            } else {
                                view! {
                                    <div style="display:flex; flex-direction:column; align-items:center; margin-bottom:1rem;">
                                        <span style="display:none;"></span>
                                    </div>
                                }
                            }}

                            {/* Editable Form */}
<div style="display:flex; flex-direction:column; gap:0.8rem; width:100%;">
    <input
        type="text"
        value=full_name.get()
        on:input=move |ev| set_full_name.set(event_target_value(&ev))
        disabled=move || !is_editing.get()
        style="width:100%; padding:0.6rem; border:1px solid #ccc; border-radius:8px;"
    />
    <input
        type="text"
        value=email.get()
        on:input=move |ev| set_email.set(event_target_value(&ev))
        disabled=move || !is_editing.get()
        style="width:100%; padding:0.6rem; border:1px solid #ccc; border-radius:8px;"
    />
    <input
        type="password"
        value=password.get()
        on:input=move |ev| set_password.set(event_target_value(&ev))
        disabled=move || !is_editing.get()
        style="width:100%; padding:0.6rem; border:1px solid #ccc; border-radius:8px;"
    />
    <input
        type="text"
        value=phone.get()
        on:input=move |ev| set_phone.set(event_target_value(&ev))
        disabled=move || !is_editing.get()
        style="width:100%; padding:0.6rem; border:1px solid #ccc; border-radius:8px;"
    />
    
    {/* Country + Gender row */}
    <div style="display:flex; gap:0.8rem; width:100%;">
        <input
            type="text"
            value=country.get()
            on:input=move |ev| set_country.set(event_target_value(&ev))
            disabled=move || !is_editing.get()
            style="flex:1; padding:0.6rem; border:1px solid #ccc; border-radius:8px;"
        />
        <input
            type="text"
            value=gender.get()
            on:input=move |ev| set_gender.set(event_target_value(&ev))
            disabled=move || !is_editing.get()
            style="flex:1; padding:0.6rem; border:1px solid #ccc; border-radius:8px;"
        />
    </div>

    <input
        type="text"
        value=university.get()
        on:input=move |ev| set_university.set(event_target_value(&ev))
        disabled=move || !is_editing.get()
        style="width:100%; padding:0.6rem; border:1px solid #ccc; border-radius:8px;"
    />
</div>


                            {/* Buttons */}
                            <div style="display:flex; justify-content:space-between; margin-top:1.2rem;">
                                {move || if is_editing.get() {
                                    view! {
                                        <>
                                            <button
                                                on:click=move |_| set_is_editing.set(false)
                                                style="flex:1; margin-right:0.5rem; background:#b23b3b; color:white;
                                                       padding:0.6rem 1.2rem; border:none; border-radius:8px; font-weight:bold; cursor:pointer;">
                                                "Cancel"
                                            </button>
                                            <button
                                                on:click=move |_| {
                                                    set_is_editing.set(false);
                                                    set_show_popup.set(true);
                                                }
                                                style="flex:1; margin-left:0.5rem; background:#5c1d3d; color:white;
                                                       padding:0.6rem 1.2rem; border:none; border-radius:8px; font-weight:bold; cursor:pointer;">
                                                "Save Changes"
                                            </button>
                                        </>
                                    }
                                } else {
                                    view! {
                                        <>
                                            <button
                                                on:click=move |_| { /* handle logout */ }
                                                style="flex:1; margin-right:0.5rem; background:#b23b3b; color:white;
                                                       padding:0.6rem 1.2rem; border:none; border-radius:8px; font-weight:bold; cursor:pointer;">
                                                "Sign Out"
                                            </button>
                                            <button
                                                on:click=move |_| set_is_editing.set(true)
                                                style="flex:1; margin-left:0.5rem; background:#5c1d3d; color:white;
                                                       padding:0.6rem 1.2rem; border:none; border-radius:8px; font-weight:bold; cursor:pointer;">
                                                "Edit ✏️"
                                            </button>
                                        </>
                                    }
                                }}
                            </div>

                            {/* Popup */}
                            {move || show_popup.get().then(move || view! {
                                <div style="
                                    margin-top:1.5rem;
                                    padding:1rem;
                                    background:#e6ffed;
                                    border:1px solid #4caf50;
                                    border-radius:8px;
                                    color:#2e7d32;
                                    font-weight:bold;
                                    position:relative;
                                ">
                                    <button
                                        on:click=move |_| {
                                            set_show_popup.set(false);
                                        }
                                        style="
                                            position:absolute;
                                            top:5px;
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
                    </section>
                </div>
                </div>
            </div>
    
    }
}
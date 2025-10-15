use leptos::prelude::*;
use leptos::web_sys;
use chrono::NaiveDate;
use crate::components::NavBar;

/// Simple event struct for lecturer classes
#[derive(Clone, Debug)]
pub struct ClassEvent {
    pub id: usize,
    pub date: String,
    pub time: String,
    pub module_: String,
    pub venue: String,
    pub notes: Option<String>,
    pub class_type: String,
    pub status: String,
    pub recurring: bool,
}

#[component]
pub fn LecturerAgenda() -> impl IntoView {
    // main state: vector of events + id counter
    let events = RwSignal::new(Vec::<ClassEvent>::new());
    let next_id = RwSignal::new(1usize);

    // add-form state
    let date = RwSignal::new(String::new());
    let time = RwSignal::new(String::new());
    let module_ = RwSignal::new(String::new());
    let venue = RwSignal::new(String::new());
    let notes = RwSignal::new(String::new());
    let class_type = RwSignal::new("Lecture".to_string());
    let recurring = RwSignal::new(false);

    // editing state
    let editing = RwSignal::new(None::<usize>);
    let edit_date = RwSignal::new(String::new());
    let edit_time = RwSignal::new(String::new());
    let edit_module = RwSignal::new(String::new());
    let edit_venue = RwSignal::new(String::new());
    let edit_notes = RwSignal::new(String::new());
    let edit_class_type = RwSignal::new(String::new());
    let edit_status = RwSignal::new(String::new());
    let edit_recurring = RwSignal::new(false);

    // Add a new event
    let add_event = {
        let events = events.clone();
        let next_id = next_id.clone();
        let date = date.clone();
        let time = time.clone();
        let module_ = module_.clone();
        let venue = venue.clone();
        let notes = notes.clone();
        let class_type = class_type.clone();
        let recurring = recurring.clone();

        move || {
            let d = date.get();
            let m = module_.get();

            if d.trim().is_empty() || m.trim().is_empty() {
                return;
            }

            let id = next_id.get();
            events.update(move |vec| {
                vec.push(ClassEvent {
                    id,
                    date: d.clone(),
                    time: time.get(),
                    module_: m.clone(),
                    venue: venue.get(),
                    notes: if notes.get().trim().is_empty() {
                        None
                    } else {
                        Some(notes.get())
                    },
                    class_type: class_type.get(),
                    status: "Scheduled".to_string(),
                    recurring: recurring.get(),
                })
            });
            next_id.set(id + 1);

            // Clear form
            date.set(String::new());
            time.set(String::new());
            module_.set(String::new());
            venue.set(String::new());
            notes.set(String::new());
        }
    };

    // Start editing an event
    let start_edit = {
        let editing = editing.clone();
        let edit_date = edit_date.clone();
        let edit_time = edit_time.clone();
        let edit_module = edit_module.clone();
        let edit_venue = edit_venue.clone();
        let edit_notes = edit_notes.clone();
        let events = events.clone();

        move |id: usize| {
            if let Some(ev) = events.get().iter().find(|e| e.id == id).cloned() {
                edit_date.set(ev.date);
                edit_time.set(ev.time);
                edit_module.set(ev.module_.clone());
                edit_venue.set(ev.venue.clone());
                edit_notes.set(ev.notes.unwrap_or_default());
                edit_class_type.set(ev.class_type.clone());
                edit_status.set(ev.status.clone());
                edit_recurring.set(ev.recurring);
                editing.set(Some(id));
            }
        }
    };

    // Save current edit
    let save_edit = {
        let editing = editing.clone();
        let edit_date = edit_date.clone();
        let edit_time = edit_time.clone();
        let edit_module = edit_module.clone();
        let edit_venue = edit_venue.clone();
        let edit_notes = edit_notes.clone();
        let events = events.clone();
        let edit_class_type = edit_class_type.clone();
        let edit_status = edit_status.clone();
        let edit_recurring = edit_recurring.clone();

        move || {
            if let Some(id) = editing.get() {
                let d = edit_date.get();
                let t = edit_time.get();
                let m = edit_module.get();
                let v = edit_venue.get();
                let n = edit_notes.get();

                events.update(move |vec| {
                    if let Some(ev) = vec.iter_mut().find(|e| e.id == id) {
                        ev.date = d.clone();
                        ev.time = t.clone();
                        ev.module_ = m.clone();
                        ev.venue = v.clone();
                        ev.notes = if n.trim().is_empty() {
                            None
                        } else {
                            Some(n.clone())
                        };
                        ev.class_type = edit_class_type.get();
                        ev.status = edit_status.get();
                        ev.recurring = edit_recurring.get();
                    }
                });

                editing.set(None);
            }
        }
    };

    // Cancel editing
    let cancel_edit = {
        let editing = editing.clone();
        move || editing.set(None)
    };

    // Delete an event
    let delete_event = {
        let events = events.clone();
        move |id: usize| {
            let confirm = web_sys::window()
                .and_then(|w| w.confirm_with_message("Delete this class?").ok())
                .unwrap_or(false);
            if confirm {
                events.update(move |vec| {
                    vec.retain(|e| e.id != id);
                });
            }
        }
    };

    view! {
        <style>
            ".lecturer-agenda-container {
                width: 100vw;
                height: 100vh;
                position: fixed;
                top: 0;
                left: 0;
                background-image: url(/banner3.jpg);
                background-size: cover;
                background-position: center;
                overflow: hidden;
            }

            .lecturer-agenda-overlay {
                position: absolute;
                top: 0;
                left: 0;
                width: 100%;
                height: 100%;
                background: rgba(175, 175, 175, 0.38);
                z-index: 1;
            }

            .lecturer-agenda-main {
                position: absolute;
                left: 50px;
                top: 50px;
                right: 50px;
                bottom: 50px;
                background: rgba(255, 255, 255, 0.95);
                border-radius: 16px;
                border: 2px solid #e6a315;
                box-shadow: 0 8px 32px rgba(0, 0, 0, 0.1);
                overflow: hidden;
                display: flex;
                flex-direction: column;
                z-index: 2;
            }

            .lecturer-agenda-header {
                font-size: 2.5rem;
                font-weight: 700;
                color: #5c1d3d;
                margin: 0 0 2rem 0;
                text-align: center;
                padding: 1rem 0;
                border-bottom: 3px solid #e6a315;
                background: linear-gradient(135deg, #f8f9fa 0%, #e9ecef 100%);
            }

            .lecturer-agenda-content {
                padding: 2rem;
                overflow-y: auto;
                flex: 1;
            }

            .lecturer-form-card {
                background: white;
                border-radius: 16px;
                padding: 2rem;
                margin-bottom: 2rem;
                box-shadow: 0 4px 20px rgba(0, 0, 0, 0.1);
                border: 1px solid #e6a315;
            }

            .lecturer-form-title {
                font-size: 1.5rem;
                font-weight: 600;
                color: #5c1d3d;
                margin-bottom: 1.5rem;
                display: flex;
                align-items: center;
                gap: 0.5rem;
            }

            .lecturer-form-grid {
                display: grid;
                grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
                gap: 1rem;
                margin-bottom: 1.5rem;
            }

            .lecturer-input {
                padding: 0.75rem;
                border: 2px solid #e9ecef;
                border-radius: 8px;
                font-size: 1rem;
                transition: all 0.3s ease;
                background: white;
            }

            .lecturer-input:focus {
                outline: none;
                border-color: #e6a315;
                box-shadow: 0 0 0 3px rgba(230, 163, 21, 0.1);
            }

            .lecturer-input-wide {
                grid-column: 1 / -1;
            }

            .lecturer-select {
                padding: 0.75rem;
                border: 2px solid #e9ecef;
                border-radius: 8px;
                font-size: 1rem;
                background: white;
                cursor: pointer;
                transition: all 0.3s ease;
            }

            .lecturer-select:focus {
                outline: none;
                border-color: #e6a315;
                box-shadow: 0 0 0 3px rgba(230, 163, 21, 0.1);
            }

            .lecturer-checkbox-container {
                display: flex;
                align-items: center;
                gap: 0.5rem;
                padding: 0.75rem;
                background: #f8f9fa;
                border-radius: 8px;
                border: 2px solid #e9ecef;
                transition: all 0.3s ease;
            }

            .lecturer-checkbox-container:hover {
                border-color: #e6a315;
            }

            .lecturer-checkbox {
                width: 18px;
                height: 18px;
                cursor: pointer;
            }

            .lecturer-checkbox-label {
                font-weight: 500;
                color: #5c1d3d;
                cursor: pointer;
            }

            .lecturer-form-actions {
                display: flex;
                align-items: center;
                justify-content: space-between;
                flex-wrap: wrap;
                gap: 1rem;
            }

            .lecturer-btn-add {
                background: linear-gradient(135deg, #5c1d3d 0%, #8b2942 100%);
                color: white;
                padding: 0.75rem 2rem;
                border: none;
                border-radius: 25px;
                font-size: 1rem;
                font-weight: 600;
                cursor: pointer;
                transition: all 0.3s ease;
                box-shadow: 0 4px 15px rgba(92, 29, 61, 0.3);
            }

            .lecturer-btn-add:hover {
                transform: translateY(-2px);
                box-shadow: 0 6px 20px rgba(92, 29, 61, 0.4);
            }

            .lecturer-help-text {
                color: #6c757d;
                font-size: 0.875rem;
                font-style: italic;
            }

            .lecturer-edit-card {
                background: #fff3cd;
                border: 2px solid #e6a315;
                border-radius: 16px;
                padding: 1.5rem;
                margin-bottom: 2rem;
                box-shadow: 0 4px 15px rgba(230, 163, 21, 0.2);
            }

            .lecturer-edit-header {
                display: flex;
                justify-content: space-between;
                align-items: center;
                margin-bottom: 1rem;
                flex-wrap: wrap;
                gap: 1rem;
            }

            .lecturer-edit-title {
                font-size: 1.25rem;
                font-weight: 600;
                color: #5c1d3d;
            }

            .lecturer-edit-actions {
                display: flex;
                gap: 0.5rem;
            }

            .lecturer-btn-cancel {
                background: #6c757d;
                color: white;
                padding: 0.5rem 1rem;
                border: none;
                border-radius: 20px;
                font-size: 0.875rem;
                cursor: pointer;
                transition: all 0.3s ease;
            }

            .lecturer-btn-cancel:hover {
                background: #5a6268;
            }

            .lecturer-btn-save {
                background: #28a745;
                color: white;
                padding: 0.5rem 1rem;
                border: none;
                border-radius: 20px;
                font-size: 0.875rem;
                cursor: pointer;
                transition: all 0.3s ease;
            }

            .lecturer-btn-save:hover {
                background: #218838;
            }

            .lecturer-events-container {
                display: grid;
                gap: 1rem;
                grid-template-columns: repeat(auto-fit, minmax(400px, 1fr));
            }

            .lecturer-event-card {
                background: white;
                border-radius: 12px;
                padding: 1.5rem;
                box-shadow: 0 4px 15px rgba(0, 0, 0, 0.1);
                border-left: 5px solid #e6a315;
                transition: all 0.3s ease;
                position: relative;
                overflow: hidden;
            }

            .lecturer-event-card:hover {
                transform: translateY(-3px);
                box-shadow: 0 6px 25px rgba(0, 0, 0, 0.15);
            }

            .lecturer-event-card::before {
                content: '';
                position: absolute;
                top: 0;
                right: 0;
                width: 0;
                height: 0;
                border-style: solid;
                border-width: 0 30px 30px 0;
                border-color: transparent #f8f9fa transparent transparent;
            }

            .lecturer-event-main {
                display: flex;
                justify-content: space-between;
                align-items: flex-start;
                gap: 1rem;
            }

            .lecturer-event-info {
                flex: 1;
            }

            .lecturer-event-datetime {
                font-size: 1.1rem;
                font-weight: 600;
                color: #5c1d3d;
                margin-bottom: 0.5rem;
            }

            .lecturer-event-type-module {
                display: flex;
                gap: 1rem;
                margin-bottom: 0.5rem;
                flex-wrap: wrap;
            }

            .lecturer-event-type {
                background: #e6a315;
                color: white;
                padding: 0.25rem 0.75rem;
                border-radius: 15px;
                font-size: 0.875rem;
                font-weight: 500;
            }

            .lecturer-event-module {
                background: #5c1d3d;
                color: white;
                padding: 0.25rem 0.75rem;
                border-radius: 15px;
                font-size: 0.875rem;
                font-weight: 500;
            }

            .lecturer-event-venue {
                color: #495057;
                font-size: 0.95rem;
                margin-bottom: 0.75rem;
                font-weight: 500;
            }

            .lecturer-event-status-container {
                display: flex;
                align-items: center;
                gap: 0.5rem;
                margin-bottom: 0.75rem;
                flex-wrap: wrap;
            }

            .lecturer-status-scheduled {
                background: #007bff;
                color: white;
                padding: 0.25rem 0.75rem;
                border-radius: 12px;
                font-size: 0.75rem;
                font-weight: 500;
            }

            .lecturer-status-completed {
                background: #28a745;
                color: white;
                padding: 0.25rem 0.75rem;
                border-radius: 12px;
                font-size: 0.75rem;
                font-weight: 500;
            }

            .lecturer-status-cancelled {
                background: #dc3545;
                color: white;
                padding: 0.25rem 0.75rem;
                border-radius: 12px;
                font-size: 0.75rem;
                font-weight: 500;
            }

            .lecturer-recurring-badge {
                background: #17a2b8;
                color: white;
                padding: 0.25rem 0.75rem;
                border-radius: 12px;
                font-size: 0.75rem;
                font-weight: 500;
            }

            .lecturer-event-notes {
                background: #f8f9fa;
                padding: 0.75rem;
                border-radius: 8px;
                color: #495057;
                font-size: 0.875rem;
                font-style: italic;
                border-left: 3px solid #e6a315;
            }

            .lecturer-event-actions {
                display: flex;
                flex-direction: column;
                gap: 0.5rem;
            }

            .lecturer-btn-edit {
                background: #007bff;
                color: white;
                padding: 0.5rem 1rem;
                border: none;
                border-radius: 20px;
                font-size: 0.875rem;
                cursor: pointer;
                transition: all 0.3s ease;
                white-space: nowrap;
            }

            .lecturer-btn-edit:hover {
                background: #0056b3;
            }

            .lecturer-btn-delete {
                background: #dc3545;
                color: white;
                padding: 0.5rem 1rem;
                border: none;
                border-radius: 20px;
                font-size: 0.875rem;
                cursor: pointer;
                transition: all 0.3s ease;
                white-space: nowrap;
            }

            .lecturer-btn-delete:hover {
                background: #c82333;
            }

            @keyframes fadeIn {
                from { opacity: 0; transform: translateY(10px); }
                to { opacity: 1; transform: translateY(0); }
            }

            .lecturer-fade-in {
                animation: fadeIn 0.3s ease-out;
            }

            @media (max-width: 768px) {
                .lecturer-agenda-main {
                    left: 20px;
                    top: 20px;
                    right: 20px;
                    bottom: 20px;
                }

                .lecturer-agenda-content {
                    padding: 1rem;
                }

                .lecturer-form-grid {
                    grid-template-columns: 1fr;
                }

                .lecturer-events-container {
                    grid-template-columns: 1fr;
                }

                .lecturer-event-main {
                    flex-direction: column;
                }

                .lecturer-event-actions {
                    flex-direction: row;
                    justify-content: space-between;
                }
            }"
        </style>

        <div class="modules-container">
            <div class="modules-overlay"></div>

            <div class="modules-main-content">
                <div class="modules-inner">
                    <NavBar />
                
                <div class="lecturer-agenda-content">
                    <h1 class="lecturer-agenda-header">
                        "Lecturer Class Schedule"
                    </h1>

                    // Add form
                    <div class="lecturer-form-card">
                        <form on:submit=move |ev| { ev.prevent_default(); add_event(); }>
                            <div class="lecturer-form-grid">
                                <input 
                                    type="date"
                                    bind:value=date
                                    class="lecturer-input"
                                    required
                                />
                                <input 
                                    type="time"
                                    prop:value=time
                                    on:input=move |ev| time.set(event_target_value(&ev))
                                    class="lecturer-input"
                                />

                                <select
                                    bind:value=class_type
                                    class="lecturer-select"
                                >
                                    <option value="Lecture">"Lecture"</option>
                                    <option value="Tutorial">"Tutorial"</option>
                                    <option value="Lab">"Lab"</option>
                                    <option value="Practical">"Practical"</option>
                                </select>

                                <input
                                    bind:value=module_
                                    placeholder="Module Code"
                                    class="lecturer-input"
                                    required
                                />
                                
                                <input
                                    bind:value=venue
                                    placeholder="Venue"
                                    class="lecturer-input"
                                />

                                <div class="lecturer-checkbox-container">
                                    <input
                                        type="checkbox"
                                        prop:checked=recurring
                                        on:input=move |ev| recurring.set(event_target_checked(&ev))
                                        class="lecturer-checkbox"
                                    />
                                    <label class="lecturer-checkbox-label">"Recurring Class"</label>
                                </div>

                                <input
                                    prop:value=notes
                                    on:input=move |ev| notes.set(event_target_value(&ev))
                                    placeholder="Notes (optional)"
                                    class="lecturer-input lecturer-input-wide"
                                />
                            </div>

                            <div class="lecturer-form-actions">
                                <button type="submit" class="lecturer-btn-add">
                                    "Add Class"
                                </button>
                                <span class="lecturer-help-text">
                                    "* Date and Module are required"
                                </span>
                            </div>
                        </form>
                    </div>

                    // Edit panel
                    <Show when=move || editing.get().is_some() fallback=|| ()>
                        {move || {
                            let id = editing.get().unwrap();
                            view! {
                                <div class="lecturer-edit-card lecturer-fade-in">
                                    <div class="lecturer-edit-header">
                                        <div class="lecturer-edit-title">
                                            {format!("Editing Class #{}", id)}
                                        </div>
                                        <div class="lecturer-edit-actions">
                                            <button class="lecturer-btn-cancel" on:click=move |_| cancel_edit()>
                                                "Cancel"
                                            </button>
                                            <button class="lecturer-btn-save" on:click=move |_| save_edit()>
                                                "Save Changes"
                                            </button>
                                        </div>
                                    </div>

                                    <div class="lecturer-form-grid">
                                        <input 
                                            type="date" 
                                            prop:value=edit_date 
                                            on:input=move |ev| edit_date.set(event_target_value(&ev)) 
                                            class="lecturer-input" 
                                        />
                                        <input 
                                            type="time" 
                                            prop:value=edit_time 
                                            on:input=move |ev| edit_time.set(event_target_value(&ev)) 
                                            class="lecturer-input"  
                                        />

                                        <select 
                                            prop:value=edit_class_type 
                                            on:input=move |ev| edit_class_type.set(event_target_value(&ev)) 
                                            class="lecturer-select"
                                        >
                                            <option value="Lecture">"Lecture"</option>
                                            <option value="Tutorial">"Tutorial"</option>
                                            <option value="Lab">"Lab"</option>
                                            <option value="Practical">"Practical"</option>
                                        </select>

                                        <input 
                                            prop:value=edit_module 
                                            on:input=move |ev| edit_module.set(event_target_value(&ev)) 
                                            placeholder="Module" 
                                            class="lecturer-input" 
                                        />
                                        
                                        <input 
                                            prop:value=edit_venue 
                                            on:input=move |ev| edit_venue.set(event_target_value(&ev)) 
                                            placeholder="Venue" 
                                            class="lecturer-input" 
                                        />

                                        <select 
                                            prop:value=edit_status 
                                            on:input=move |ev| edit_status.set(event_target_value(&ev)) 
                                            class="lecturer-select"
                                        >
                                            <option value="Scheduled">"Scheduled"</option>
                                            <option value="Completed">"Completed"</option>
                                            <option value="Cancelled">"Cancelled"</option>
                                        </select>

                                        <input 
                                            prop:value=edit_notes 
                                            on:input=move |ev| edit_notes.set(event_target_value(&ev)) 
                                            placeholder="Notes" 
                                            class="lecturer-input lecturer-input-wide" 
                                        />
                                    </div>
                                </div>
                            }
                        }}
                    </Show>

                    // Event list
                    <div class="lecturer-events-container">
                        { move || {
                            let mut list = events.get();
                            list.sort_by(|a, b| {
                                a.date.cmp(&b.date).then(a.time.cmp(&b.time))
                            });

                            list.into_iter().map(|ev| {
                                let id = ev.id;
                                let notes_view = ev.notes.clone().unwrap_or_default();
                                let notes_for_check = notes_view.clone();

                                // Format date for display
                                let display_date = match NaiveDate::parse_from_str(&ev.date, "%Y-%m-%d") {
                                    Ok(d) => d.format("%b %d, %Y").to_string(),
                                    Err(_) => ev.date.clone(),
                                };

                                let status_class = format!("lecturer-status-{}", ev.status.to_lowercase());

                                view! {
                                    <div class="lecturer-event-card lecturer-fade-in">
                                        <div class="lecturer-event-main">
                                            <div class="lecturer-event-info">
                                                <div class="lecturer-event-datetime">
                                                    {display_date} " " {ev.time.clone()}
                                                </div>

                                                <div class="lecturer-event-type-module">
                                                    <span class="lecturer-event-type">{ev.class_type.clone()}</span>
                                                    <span class="lecturer-event-module">{ev.module_.clone()}</span>
                                                </div>

                                                <div class="lecturer-event-venue">
                                                    {ev.venue.clone()}
                                                </div>

                                                <div class="lecturer-event-status-container">
                                                    <span class=status_class>{ev.status.clone()}</span>
                                                    { move || if ev.recurring {
                                                        view!{ <span class="lecturer-recurring-badge">"Recurring"</span> }.into_any()
                                                    } else { ().into_any() } }
                                                </div>

                                                <Show when=move || !notes_for_check.is_empty() fallback=|| ()>
                                                    <div class="lecturer-event-notes">
                                                        {notes_view.clone()}
                                                    </div>
                                                </Show>
                                            </div>

                                            <div class="lecturer-event-actions">
                                                <button 
                                                    type="button" 
                                                    class="lecturer-btn-edit" 
                                                    on:click=move |_| start_edit(id)
                                                >
                                                    "Edit"
                                                </button>
                                                <button 
                                                    type="button" 
                                                    class="lecturer-btn-delete" 
                                                    on:click=move |_| delete_event(id)
                                                >
                                                    "Delete"
                                                </button>
                                            </div>
                                        </div>
                                    </div>
                                }.into_view()
                            }).collect::<Vec<_>>()
                        }}
                    </div>
                </div>
            </div>
        </div>
        </div>
    }
}

// use leptos::prelude::*;
// use leptos_router::components::A;
// use leptos_router::hooks::use_location;

// #[component]
// pub fn Breadcrumbs() -> impl IntoView {
//     // Get current location
//     let location = use_location();

//     view! {
//         <div style="display:flex; align-items:center; gap:8px; font-size:14px; margin-bottom:16px;">
//             {move || {
//                 let path = location.pathname.get(); // e.g. "/computer_sci/edit"
//                 let segments: Vec<&str> = path
//                     .split('/')
//                     .filter(|s| !s.is_empty())
//                     .collect();

//                 if segments.is_empty() {
//                     return view! { <span>"Home"</span> }.into_view();
//                 }

//                 let mut crumbs = vec![
//                     view! {
//                         <A href="/" style="text-decoration:none; color:#6d0026; font-weight:bold;">
//                             "Home"
//                         </A>
//                     }.into_view()
//                 ];

//                 let mut current_path = String::new();
//                 for (i, seg) in segments.iter().enumerate() {
//                     current_path.push('/');
//                     current_path.push_str(seg);

//                     // Capitalize first letter for display
//                     let label = format!(
//                         "{}{}",
//                         seg.chars().next().unwrap().to_ascii_uppercase(),
//                         &seg[1..]
//                     );

//                     // If it's the last segment, show plain text (active page)
//                     if i == segments.len() - 1 {
//                         crumbs.push(view! {
//                             <span style="color:#555;">{label}</span>
//                         }.into_view());
//                     } else {
//                         crumbs.push(view! {
//                             <A href={current_path.clone()} style="text-decoration:none; color:#6d0026;">
//                                 {label}
//                             </A>
//                         }.into_view());
//                     }
//                 }

//                 // Add separators
//                 let mut separated = Vec::new();
//                 for (i, crumb) in crumbs.into_iter().enumerate() {
//                     separated.push(crumb);
//                     if i < segments.len() { // Don't add after last
//                         separated.push(view! { <span style="color:#999;">"&gt;"</span> }.into_view());
//                     }
//                 }

//                 view! { {separated} }.into_view()
//             }}
//         </div>
//     }
// }

use leptos::prelude::*;


#[component]
pub fn AttendanceChart() -> impl IntoView {
    // Example weekly percentages
    let data = vec![20, 35, 90, 30, 60, 80, 65];
    let max = 100.0;

    // Convert to SVG points
    let points: String = data.iter()
        .enumerate()
        .map(|(i, v)| {
            let x = i as f64 * 50.0 + 30.0;   // spacing between weeks
            let y = 200.0 - (*v as f64 / max * 200.0); // normalize
            format!("{},{} ", x, y)
        })
        .collect();

    view! {
            <svg width="500" height="280" style="background:#fafafa; border-radius:8px;">
                <line x1="20" y1="200" x2="400" y2="200" stroke="#999" stroke-width="1" />
                <line x1="20" y1="0" x2="20" y2="200" stroke="#999" stroke-width="1" />

                <polyline
                    fill="none"
                    stroke="#5c1d3d"
                    stroke-width="3"
                    points=points
                />

                {data.iter().enumerate().map(|(i, v)| {
                    let x = i as f64 * 50.0 + 30.0;
                    let y = 200.0 - (*v as f64 / max * 200.0);
                    view! {
                        <circle cx={x.to_string()} cy={y.to_string()} r="4" fill="#5c1d3d" />
                    }
                }).collect::<Vec<_>>()}
            </svg>

    }
}

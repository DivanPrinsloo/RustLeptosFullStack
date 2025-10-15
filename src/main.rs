#[cfg(feature = "ssr")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use axum::Router;
    use leptos::logging::log;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes, file_and_error_handler};
    use dev_rust_project::app::*;
    use dev_rust_project::database::init_db_pool;
    use tokio::task::LocalSet;

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;

    // Return the result of block_on so errors propagate correctly
    rt.block_on(async {
        let local = LocalSet::new();
        local.run_until(async {
            let conf = get_configuration(None).unwrap();
            let addr = conf.leptos_options.site_addr;
            let leptos_options = conf.leptos_options;
            // Generate the list of routes in your Leptos App
            let routes = generate_route_list(App);

            let app = Router::new()
                .leptos_routes(&leptos_options, routes, {
                    let leptos_options = leptos_options.clone();
                    move || shell(leptos_options.clone())
                })
                // This fallback ensures all unknown routes (including /login, /) serve the shell
                .fallback(file_and_error_handler(shell))
                .with_state(leptos_options);

            let pool = init_db_pool().await?;

            // Step 2: Run migrations automatically
            println!("🚀 Running database migrations...");
            sqlx::migrate!("./migrations").run(&pool).await?;
            println!("✅ Migrations completed!");

            // If you have a populate_default_data function, uncomment this:
            // if let Err(e) = populate_default_data(&pool).await {
            //     println!("⚠️ Data population failed: {}", e);
            // } else {
            //     println!("📦 Default data populated successfully!");
            // }


            // run our app with hyper
            // `axum::Server` is a re-export of `hyper::Server`
            log!("listening on http://{}", &addr);
            let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
            axum::serve(listener, app.into_make_service())
                .await
                .unwrap();

            Ok(())
        }).await
    })
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // no client-side main function
    // unless we want this to work with e.g., Trunk for pure client-side testing
    // see lib.rs for hydration function instead
}


use warp::Filter;
mod handlers;
mod models;
mod routes;
mod utils;

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok(); // Load environment variables

    // Initialize database pool
    let connect = utils::db::init_connection().unwrap();;

    // Setup routes
    let routes = routes::inventory_routes::get_routes(connect);

    // Start the warp server
    warp::serve(routes).run(([0, 0, 0, 0], 3030)).await;
}
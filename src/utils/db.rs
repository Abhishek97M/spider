use rusqlite::{Connection, Result};
use warp::Filter;
use std::sync::{Arc, Mutex};

#[derive(Debug)]
pub struct DbError;

impl warp::reject::Reject for DbError {}

/// Initialize the SQLite database connection
pub fn init_connection() -> Result<Arc<Mutex<Connection>>> {
    let database_url = "db.sqlite"; // Path to your SQLite database file
    let conn = Connection::open(database_url)?;
    Ok(Arc::new(Mutex::new(conn)))
}

/// Create a warp filter that extracts the SQLite connection
pub fn with_db(conn: Arc<Mutex<Connection>>) -> impl Filter<Extract = (Arc<Mutex<Connection>>,), Error = warp::Rejection> + Clone {
    warp::any().map(move || conn.clone()).boxed()
}

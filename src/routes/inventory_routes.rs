use warp::Filter;
use rusqlite::{Connection, Result};
use crate::handlers::inventory::{get_inventory, execute_ansible_playbook , add_inventory, remove_inventory};
use crate::utils::db::with_db;
use std::sync::{Arc, Mutex};
use crate::models::inventory::{InstallRequest, QueryParams};
use warp::ws::{WebSocket, Message};

const INSTALL_KUBERNETES: &str = "/home/kevs97/spider/spider/ansible_playbooks/kubernetes/install_kubernetes_dependencies.yml";
const SETUP_KUBERNETES: &str = "/home/kevs97/spider/spider/ansible_playbooks/kubernetes/setup-kubernetes.yml"; 

pub fn get_routes(conn: Arc<Mutex<Connection>>) -> impl Filter<Extract = impl warp::Reply, Error = warp::Rejection> + Clone {
    let get_inventory_route = warp::path!("inventory")
    .and(warp::get())
    .and(with_db(conn.clone()))
    .and_then(get_inventory);

    let add_inventory_route = warp::path!("inventory" / "add")
    .and(warp::post())
    .and(warp::body::json())
    .and(with_db(conn.clone()))
    .and_then(add_inventory);

    let remove_inventory_route = warp::path!("inventory" / "remove")
    .and(warp::post())
    .and(warp::body::json())
    .and(with_db(conn.clone()))
    .and_then(remove_inventory);

    let install_K8_dependencies = warp::path!("kubernetes" / "install-dependencies")
    .and(warp::ws())
    .and(with_db(conn.clone())) 
    .map(|ws: warp::ws::Ws,_ | {
        ws.on_upgrade(move |socket| install_kubernetes_dependencies(socket))
    });

    let setup_kubernetes_arm = warp::path!("kubernetes" / "setup-kubernetes" / "arm")
    .and(warp::ws())
    .and(with_db(conn.clone())) 
    .map(|ws: warp::ws::Ws,_ | {
        ws.on_upgrade(move |socket| kubernetes_config_arm(socket))
    });

    get_inventory_route.or(install_K8_dependencies).or(setup_kubernetes_arm).or(add_inventory_route).or(remove_inventory_route)
}




async fn install_kubernetes_dependencies(ws: WebSocket) {
    use futures_util::{StreamExt, SinkExt};
    use tokio_tungstenite::tungstenite::protocol::Message;

    let (mut tx, mut rx) = ws.split();

    // Wait for the JSON payload from the client
    if let Some(Ok(msg)) = rx.next().await {
        if let Ok(text) = msg.to_str() {
            if let Ok(body) = serde_json::from_str::<InstallRequest>(text) {
                // Call install_data_exporters with the payload and WebSocket sender
                if let Err(e) = execute_ansible_playbook(body, tx, INSTALL_KUBERNETES).await {
                    eprintln!("Error during installation: {:?}", e);
                }
            }
        }
    }
}

async fn kubernetes_config_arm(ws: WebSocket) {
    use futures_util::{StreamExt, SinkExt};
    use tokio_tungstenite::tungstenite::protocol::Message;

    let (mut tx, mut rx) = ws.split();

    // Wait for the JSON payload from the client
    if let Some(Ok(msg)) = rx.next().await {
        if let Ok(text) = msg.to_str() {
            if let Ok(body) = serde_json::from_str::<InstallRequest>(text) {
                // Call install_data_exporters with the payload and WebSocket sender
                if let Err(e) = execute_ansible_playbook(body, tx, SETUP_KUBERNETES).await {
                    eprintln!("Error during installation: {:?}", e);
                }
            }
        }
    }
}
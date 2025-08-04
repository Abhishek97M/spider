use warp::http::StatusCode;
use crate::models::inventory::{InventoryResponse, NodeResponse, InstallRequest ,InventoryRequest, RemoveInventoryRequest};
use warp::{Rejection, Reply};
use crate::utils::db::DbError;
use rusqlite::{Connection, Result};
use std::sync::{Arc, Mutex};
use futures_util::stream::SplitSink;
use warp::ws::{WebSocket, Message};
use tokio::process::Command;
use std::process::Stdio;
use tokio::io::{BufReader, AsyncBufReadExt};
use futures_util::sink::SinkExt;



// Function to handle the GET request
pub async fn get_inventory(conn: Arc<Mutex<Connection>>) -> Result<impl warp::Reply, Rejection> {
    // Lock the connection to access it safely
    let conn = conn.lock().map_err(|_| warp::reject::custom(DbError))?;

    // Prepare and execute the query
    let mut stmt = conn.prepare("SELECT NodeName, IP FROM inventory")
        .map_err(|_| warp::reject::not_found())?;

    let inventory_iter = stmt.query_map([], |row| {
        Ok(NodeResponse {
            NodeName: row.get(0)?,
            IP: row.get(1)?,
        })
    }).map_err(|_| warp::reject::not_found())?;

    let nodes: Vec<NodeResponse> = inventory_iter.collect::<Result<_, _>>()
        .map_err(|_| warp::reject::not_found())?;

    // Create the response object
    let response = InventoryResponse { nodes };
    
    Ok(warp::reply::json(&response))
}


pub async fn add_inventory(
    body: InventoryRequest, 
    conn: Arc<Mutex<Connection>>
) -> Result<impl Reply, Rejection> {
    let conn = conn.lock().map_err(|_| warp::reject::custom(DbError))?;
    
    for node in body.Nodes {
        let mut stmt = conn.prepare(
            "INSERT INTO inventory (NodeName, IP, NodeType) VALUES (?, ?, ?)"
        ).map_err(|_| warp::reject::not_found())?;
        
        stmt.execute(rusqlite::params![
            node.NodeName,
            node.IP,
            node.NodeType
        ]).map_err(|_| warp::reject::not_found())?;
    }
    
    Ok(warp::reply::with_status("Nodes added successfully".to_string(), StatusCode::OK))
}

pub async fn remove_inventory(
    body: RemoveInventoryRequest, 
    conn: Arc<Mutex<Connection>>
) -> Result<impl Reply, Rejection> {
    let conn = conn.lock().map_err(|_| warp::reject::custom(DbError))?;
    
    for node in body.Nodes {
        let mut stmt = conn.prepare(
            "DELETE FROM inventory WHERE NodeName = ?"
        ).map_err(|_| warp::reject::not_found())?;
        
        stmt.execute(rusqlite::params![
            node.NodeName
        ]).map_err(|_| warp::reject::not_found())?;
    }
    
    Ok(warp::reply::with_status("Nodes removed successfully".to_string(), StatusCode::OK))
}

pub async fn execute_ansible_playbook(
    body: InstallRequest,
    mut ws_tx: SplitSink<WebSocket, Message>, // WebSocket sender
    playbook_path: &str, // Path to the selected Ansible playbook
) -> Result<(), Rejection> {
    let node_names: Vec<&str> = body.Nodes.iter().map(|node| node.NodeName.as_str()).collect();

    if node_names.is_empty() {
        return Err(warp::reject::custom(DbError)); // No nodes supplied
    }

    let nodes_arg = format!("{}{}", node_names.join(","), ",");

    // Start the ansible-playbook command
    let mut cmd = Command::new("ansible-playbook")
        .arg("-i")
        .arg(&nodes_arg)
        .arg(playbook_path) // Use the provided playbook path
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| {
            eprintln!("Failed to start ansible-playbook: {:?}", e);
            warp::reject::custom(DbError)
        })?;

    let stdout = cmd.stdout.take().ok_or_else(|| warp::reject::custom(DbError))?;
    let reader = BufReader::new(stdout);
    let mut lines = reader.lines();

    // Stream the Ansible output to the WebSocket client
    while let Ok(Some(line)) = lines.next_line().await {
        if let Err(e) = ws_tx.send(Message::text(line)).await {
            eprintln!("Failed to send WebSocket message: {:?}", e);
            break;
        }
    }

    // Wait for the ansible-playbook command to finish
    let status = cmd.wait().await.map_err(|e| {
        eprintln!("Error waiting for ansible-playbook: {:?}", e);
        warp::reject::custom(DbError)
    })?;

    let message = if status.success() {
        format!("{} executed successfully.", playbook_path)
    } else {
        format!("Execution of {} failed.", playbook_path)
    };

    // Send the final message through WebSocket
    ws_tx.send(Message::text(message))
        .await
        .map_err(|e| warp::reject::custom(DbError))?;

    Ok(())
}

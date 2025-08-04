use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Node {
    pub NodeName: String,
    pub IP: String,
    pub NodeType: String,
    
}

#[derive(Debug, Deserialize)]
pub struct InventoryRequest {
    pub Nodes: Vec<Node>,
}

#[derive(Debug, Serialize)]
pub struct InventoryResponse {
    pub nodes: Vec<NodeResponse>,
}

#[derive(Debug, Serialize)]
pub struct NodeResponse {
    pub NodeName: String,
    pub IP: String,
}

#[derive(Debug, Deserialize)]
pub struct RemoveInventoryRequest {
    pub Nodes: Vec<NodeRemoval>,
}

#[derive(Debug, Deserialize)]
pub struct NodeRemoval {
    pub NodeName: String,
}

#[derive(Debug, Deserialize)]
pub struct InstallRequest {
    pub Nodes: Vec<NodeRemoval>,
}


#[derive(Deserialize)]
pub struct QueryParams {
    pub NodeName: String,
}
use serde::{Serialize, Deserialize};

#[derive(Deserialize)]
pub struct CreateTaskRequest {
    pub text: String,
    pub number: u8
}

#[derive(Serialize)] 
pub struct CreateTaskResponse {
    pub status: String,
    pub text: String
}
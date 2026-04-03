mod habitica;

use crate::habitica::HabiticaClient;
use crate::habitica::habitica_models::HabiticaTaskCreate;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>{
    let user_id = std::env::var("HABITICA_USER_ID").expect("HABITICA_USER_ID not set");
    let api_token = std::env::var("HABITICA_API_TOKEN").expect("HABITICA_API_TOKEN not set");
    println!("Creating Client");
    let client = HabiticaClient::new(&user_id, &api_token)?;
    // client.get_user().await?;
    client.get_user_todo().await?;

    // Create a new Task
    let task = HabiticaTaskCreate::new("Create a new Task", "todo")
        .notes("Create a new task using the API!")
        .priority(0.1);
    let new_task = client.create_user_task(task).await?;
    println!("DEBUG NEW TASK: {:?}", new_task);
    Ok(())
}

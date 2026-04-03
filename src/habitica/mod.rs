use reqwest::header;
use reqwest::Response;

pub mod habitica_models;
pub use habitica_models::*;

pub struct HabiticaClient {
    pub user_id: String,
    pub client: reqwest::Client,
    api_base_url: String,
}


impl HabiticaClient {
    pub fn new(user_id: &str, api_token: &str) -> Result<Self, HabiticaClientError> {
        let mut headers = header::HeaderMap::new();
        headers.insert("X-Client", header::HeaderValue::from_static("rubberduckdev-habiticarustapp"));
        headers.insert("x-api-user", header::HeaderValue::from_str(user_id)?);
        headers.insert("x-api-key", header::HeaderValue::from_str(api_token)?);
        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()?;
        let api_base_url = "https://habitica.com/api/v3/".to_string();
        Ok(HabiticaClient {
            user_id: user_id.to_string(),
            client,
            api_base_url,
        })
    }
    async fn send_request(&self,url: &str) -> Result<Response, HabiticaClientError> {
        let url = format!("{}{}", &self.api_base_url, url);

        let response = self.client.get(&url).send().await?;
        // Inspect rate limit headers
        if let Some(limit) = response.headers().get("X-RateLimit-Limit") {
            println!("Rate limit: {:?}", limit);
        }
        if let Some(remaining) = response.headers().get("X-RateLimit-Remaining") {
            println!("Remaining: {:?}", remaining);
        }
        if let Some(reset) = response.headers().get("X-RateLimit-Reset") {
            println!("Resets at: {:?}", reset);
        }

        Ok(response)
    }

    pub async fn login(&self, username: &str, password: &str) -> Result<(), HabiticaClientError> {
        println!("Getting User Info");
        let url = format!("{}user/auth/local/login", &self.api_base_url);
        todo!("Login is not implemented")

    }

    pub async fn get_user(&self) -> Result<HabiticaUser, HabiticaClientError> {
        println!("Getting User Info");
        let response = self.send_request("user").await?;

        let user_data = response.json::<HabiticaResponse<HabiticaUser>>().await?;
        println!("Debug: {:?}", user_data);
        Ok(user_data.data)
    }
    pub async fn get_user_todo(&self) -> Result<Vec<HabiticaTask>, HabiticaClientError> {
        println!("Getting the users Todo List");
        
        let task_type = vec![TaskType::Todos];
        
        let task_data = self.get_user_tasks(task_type).await?;
        println!("Debug Tasks: {:?}", task_data);
        Ok(task_data)
    }

    pub async fn get_user_dailys(&self) -> Result<Vec<HabiticaTask>, HabiticaClientError> {
        println!("Getting the users Todo List");
        
        let task_type = vec![TaskType::Dailys];
        
        let task_data = self.get_user_tasks(task_type).await?;
        println!("Debug Tasks: {:?}", task_data);
        Ok(task_data)
    }

    pub async fn get_user_tasks(&self, task_types: Vec<TaskType>) -> Result<Vec<HabiticaTask>, HabiticaClientError> {
        let url = format!("{}tasks/user", &self.api_base_url);
        let mut request = self.client.get(&url);
        let query: Vec<(String, String)> = task_types.into_iter()
            .map(|task| ("type".to_string(), task.as_str().to_string()))
            .collect();
        println!("Debug Query: {:?}", query);
        request = request.query(&query);
        let response = request.send().await?;
        if let Some(limit) = response.headers().get("X-RateLimit-Limit") {
            println!("Rate limit: {:?}", limit);
        }
        if let Some(remaining) = response.headers().get("X-RateLimit-Remaining") {
            println!("Remaining: {:?}", remaining);
        }
        if let Some(reset) = response.headers().get("X-RateLimit-Reset") {
            println!("Resets at: {:?}", reset);
        }
        let task_data = response.json::<HabiticaResponse<Vec<HabiticaTask>>>().await?;
        println!("Debug Tasks: {:?}", task_data);
        Ok(task_data.data)
    }

    pub async fn create_user_task(&self, task: HabiticaTaskCreate) -> Result<HabiticaTask, HabiticaClientError> {
        println!("Creating a new task!");
        let url = format!("{}tasks/user", &self.api_base_url);
        let request_body = serde_json::to_string(&task)?;
        println!("DEBUG RequestBody: {:?}", &request_body);
        let request = self.client.post(&url).json(&task);

        let response = request.send().await?;
        if !response.status().is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(HabiticaClientError {
                message: format!("API error: {}", body),
            });
        }
        Ok(response.json::<HabiticaResponse<HabiticaTask>>().await?.data)
    }
}

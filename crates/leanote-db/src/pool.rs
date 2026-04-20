use mongodb::{Client, Database};
use std::env;

#[derive(Clone)]
pub struct MongoPool {
    pub client: Client,
    pub db: Database,
}

impl MongoPool {
    pub async fn new() -> Result<Self, mongodb::error::Error> {
        let url = env::var("MONGODB_URL").unwrap_or_else(|_| "mongodb://127.0.0.1:27017".into());
        let db_name = env::var("MONGODB_DB").unwrap_or_else(|_| "leanote".into());

        let mut client_options = mongodb::options::ClientOptions::parse(&url).await?;
        client_options.max_pool_size = Some(50);

        let client = Client::with_options(client_options)?;
        let db = client.database(&db_name);

        Ok(Self { client, db })
    }

    pub fn db(&self) -> &Database {
        &self.db
    }
}
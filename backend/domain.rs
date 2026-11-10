use bon::Builder;
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Builder, Debug, Clone)]
pub struct Action {
    #[builder(default = Uuid::now_v7())]
    pub id: Uuid,
    #[builder(into)]
    pub action: String,
    #[builder(default = Utc::now())]
    pub created_at: DateTime<Utc>,
    #[builder(default = Utc::now())]
    pub updated_at: DateTime<Utc>,
}

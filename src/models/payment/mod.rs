use serde::{Deserialize, Serialize};
use chrono::{NaiveDateTime, Utc};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Payment {
    pub id: String,
    pub user_id: String,
    pub amount: f64,
    pub currency: String,
    pub status: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NewPayment {
    pub user_id: String,
    pub amount: f64,
    pub currency: String,
}

impl NewPayment {
    pub fn to_payment(self) -> Payment {
        let now = Utc::now().naive_utc();
        Payment {
            id: uuid::Uuid::new_v4().to_string(),
            user_id: self.user_id,
            amount: self.amount,
            currency: self.currency,
            status: "pending".to_string(),
            created_at: now,
            updated_at: now,
        }
    }
}

use crate::models::payment::Payment;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub trait PaymentRepository: Send + Sync + 'static {
    fn create_payment(&self, payment: Payment) -> Result<Payment, String>;
    fn get_payment_by_id(&self, id: &str) -> Result<Payment, String>;
    fn update_payment_status(&self, id: &str, status: &str) -> Result<Payment, String>;
    fn get_payments_by_user_id(&self, user_id: &str) -> Result<Vec<Payment>, String>;
    fn get_all_payments(&self) -> Result<Vec<Payment>, String>;
}

#[derive(Clone)]
pub struct InMemoryPaymentRepository {
    payments: Arc<Mutex<HashMap<String, Payment>>>,
}

impl InMemoryPaymentRepository {
    pub fn new() -> Self {
        InMemoryPaymentRepository {
            payments: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl PaymentRepository for InMemoryPaymentRepository {
    fn create_payment(&self, payment: Payment) -> Result<Payment, String> {
        let mut payments = self.payments.lock().unwrap();
        payments.insert(payment.id.clone(), payment.clone());
        Ok(payment)
    }

    fn get_payment_by_id(&self, id: &str) -> Result<Payment, String> {
        let payments = self.payments.lock().unwrap();
        payments.get(id).cloned().ok_or_else(|| "Payment not found".to_string())
    }

    fn update_payment_status(&self, id: &str, status: &str) -> Result<Payment, String> {
        let mut payments = self.payments.lock().unwrap();
        if let Some(payment) = payments.get_mut(id) {
            payment.status = status.to_string();
            Ok(payment.clone())
        } else {
            Err("Payment not found".to_string())
        }
    }

    fn get_payments_by_user_id(&self, user_id: &str) -> Result<Vec<Payment>, String> {
        let payments = self.payments.lock().unwrap();
        let user_payments: Vec<Payment> = payments.values()
            .filter(|p| p.user_id == user_id)
            .cloned()
            .collect();
        Ok(user_payments)
    }

    fn get_all_payments(&self) -> Result<Vec<Payment>, String> {
        let payments = self.payments.lock().unwrap();
        Ok(payments.values().cloned().collect())
    }
}
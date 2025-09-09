use crate::models::payment::{Payment, NewPayment};
use crate::repositories::payment::PaymentRepository;
use std::sync::Arc;

pub struct PaymentService {
    repository: Arc<dyn PaymentRepository>,
}

impl PaymentService {
    pub fn new(repository: Arc<dyn PaymentRepository>) -> Self {
        PaymentService { repository }
    }

    pub fn create_payment(&self, new_payment: NewPayment) -> Result<Payment, String> {
        let payment = new_payment.to_payment();
        self.repository.create_payment(payment)
    }

    pub fn get_payment_by_id(&self, id: &str) -> Result<Payment, String> {
        self.repository.get_payment_by_id(id)
    }

    pub fn get_payments_by_user_id(&self, user_id: &str) -> Result<Vec<Payment>, String> {
        self.repository.get_payments_by_user_id(user_id)
    }

    pub fn get_all_payments(&self) -> Result<Vec<Payment>, String> {
        self.repository.get_all_payments()
    }

    pub fn update_payment_status(&self, id: &str, status: &str) -> Result<Payment, String> {
        self.repository.update_payment_status(id, status)
    }
}
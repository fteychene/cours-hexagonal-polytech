//! Fournis : faux paiement et fausses notifications qui ENREGISTRENT les appels.
use crate::domain::model::Reservation;
use crate::domain::ports::{Notifier, Payment, PaymentError};

#[derive(Default)]
pub struct RecordingPayment {
    pub charges: Vec<(String, u64)>,
}

impl Payment for RecordingPayment {
    fn charge(&mut self, buyer_id: &str, amount_cents: u64) -> Result<(), PaymentError> {
        self.charges.push((buyer_id.to_string(), amount_cents));
        Ok(())
    }
}

#[derive(Default)]
pub struct RecordingNotifier {
    pub confirmed: Vec<Reservation>,
}

impl Notifier for RecordingNotifier {
    fn reservation_confirmed(&mut self, reservation: &Reservation) {
        self.confirmed.push(reservation.clone());
    }
}

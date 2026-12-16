//! Adapters driven « de prod » : horloge système, paiement et mails simulés dans la console.
use std::time::SystemTime;

use crate::domain::model::Reservation;
use crate::domain::ports::{Clock, Notifier, Payment, PaymentError};

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
}

pub struct ConsolePayment;

impl Payment for ConsolePayment {
    fn charge(&mut self, buyer_id: &str, amount_cents: u64) -> Result<(), PaymentError> {
        println!("[paiement] {amount_cents} cents débités pour {buyer_id}");
        Ok(())
    }
}

pub struct ConsoleNotifier;

impl Notifier for ConsoleNotifier {
    fn reservation_confirmed(&mut self, r: &Reservation) {
        println!("[mail] confirmation envoyée à {} ({})", r.buyer_id, r.id);
    }
}

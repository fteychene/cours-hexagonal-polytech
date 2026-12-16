use std::time::SystemTime;

use ex02_hexagonal::adapters::fakes::{RecordingNotifier, RecordingPayment};
use ex02_hexagonal::adapters::memory::{ControllableClock, InMemoryStore};
use ex02_hexagonal::domain::model::{Category, Concert, Status};
use ex02_hexagonal::domain::pay::{PayError, pay_reservation};
use ex02_hexagonal::domain::reserve::{ReserveError, ReserveRequest, reserve_tickets};

fn concert() -> Concert {
    Concert {
        id: "c1".into(),
        name: "Test".into(),
        capacity_fosse: 10,
        capacity_gradin: 5,
        base_price_cents: 4500,
    }
}

fn req(category: Category, quantity: u32, buyer: &str) -> ReserveRequest {
    ReserveRequest { concert_id: "c1".into(), category, quantity, buyer_id: buyer.into() }
}

#[test]
fn une_reservation_payee_avant_10_minutes_est_confirmee() {
    let mut store = InMemoryStore::new(vec![concert()]);
    let mut clock = ControllableClock::starting_at(SystemTime::UNIX_EPOCH);
    let mut payment = RecordingPayment::default();
    let mut notifier = RecordingNotifier::default();

    let reservation = reserve_tickets(&mut store, &clock, req(Category::Fosse, 2, "alice")).unwrap();
    clock.advance_minutes(9);
    let paid = pay_reservation(&mut store, &clock, &mut payment, &mut notifier, &reservation.id).unwrap();

    assert_eq!(paid.status, Status::Paid);
    assert_eq!(payment.charges, vec![("alice".to_string(), 9000)]);
    assert_eq!(notifier.confirmed.len(), 1);
}

#[test]
fn une_reservation_non_payee_apres_10_minutes_ne_peut_plus_etre_payee() {
    let mut store = InMemoryStore::new(vec![concert()]);
    let mut clock = ControllableClock::starting_at(SystemTime::UNIX_EPOCH);
    let mut payment = RecordingPayment::default();
    let mut notifier = RecordingNotifier::default();

    let reservation = reserve_tickets(&mut store, &clock, req(Category::Fosse, 2, "alice")).unwrap();
    clock.advance_minutes(10);
    let result = pay_reservation(&mut store, &clock, &mut payment, &mut notifier, &reservation.id);

    assert_eq!(result, Err(PayError::Expired));
    assert!(payment.charges.is_empty());
}

#[test]
fn bonus_une_reservation_expiree_libere_ses_places() {
    let mut store = InMemoryStore::new(vec![concert()]);
    let mut clock = ControllableClock::starting_at(SystemTime::UNIX_EPOCH);

    reserve_tickets(&mut store, &clock, req(Category::Gradin, 5, "alice")).unwrap();
    assert_eq!(
        reserve_tickets(&mut store, &clock, req(Category::Gradin, 1, "bob")),
        Err(ReserveError::SoldOut)
    );

    clock.advance_minutes(10);
    assert!(reserve_tickets(&mut store, &clock, req(Category::Gradin, 1, "bob")).is_ok());
}

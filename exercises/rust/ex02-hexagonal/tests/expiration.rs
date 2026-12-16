// Exercice 2
// 1. Implémentez InMemoryStore et ControllableClock dans src/adapters/memory.rs
// 2. Écrivez les tests ci-dessous, retirez les #[ignore], puis : cargo test -p ex02-hexagonal
//
// Faux paiement et fausses notifications : src/adapters/fakes.rs

#[allow(unused_imports)]
use ex02_hexagonal::adapters::fakes::{RecordingNotifier, RecordingPayment};
#[allow(unused_imports)]
use ex02_hexagonal::adapters::memory::{ControllableClock, InMemoryStore};
#[allow(unused_imports)]
use ex02_hexagonal::domain::model::{Category, Concert, Status};
#[allow(unused_imports)]
use ex02_hexagonal::domain::pay::{PayError, pay_reservation};
#[allow(unused_imports)]
use ex02_hexagonal::domain::reserve::{ReserveRequest, reserve_tickets};

/// Un concert pour vos tests.
#[allow(dead_code)]
fn concert() -> Concert {
    Concert {
        id: "c1".into(),
        name: "Test".into(),
        capacity_fosse: 10,
        capacity_gradin: 5,
        base_price_cents: 4500,
    }
}

#[test]
#[ignore = "exercice 2 : à écrire"]
fn une_reservation_payee_avant_10_minutes_est_confirmee() {
    todo!()
}

#[test]
#[ignore = "exercice 2 : à écrire"]
fn une_reservation_non_payee_apres_10_minutes_ne_peut_plus_etre_payee() {
    todo!()
}

#[test]
#[ignore = "bonus exercice 2 : à écrire"]
fn bonus_une_reservation_expiree_libere_ses_places() {
    todo!()
}

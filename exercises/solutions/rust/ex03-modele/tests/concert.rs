// Corrigé — ces tests n'ont besoin d'AUCUN adapter : ni store, ni horloge.
use std::time::SystemTime;

use ex03_modele::domain::model::{Category, Concert, Reservation, Status};
use ex03_modele::domain::reserve::ReserveError;

const NOW: SystemTime = SystemTime::UNIX_EPOCH;

fn concert() -> Concert {
    Concert { id: "c1".into(), name: "Test".into(), capacity_fosse: 10, capacity_gradin: 5, base_price_cents: 4500 }
}

fn paid(category: Category, quantity: u32) -> Reservation {
    Reservation {
        id: "r".into(),
        concert_id: "c1".into(),
        category,
        quantity,
        buyer_id: "x".into(),
        status: Status::Paid,
        unit_price_cents: 4500,
        expires_at: NOW,
        paid_at: Some(NOW),
    }
}

#[test]
fn concert_refuse_plus_de_6_billets() {
    assert_eq!(concert().reserve(Category::Fosse, 7, "alice", &[], NOW), Err(ReserveError::TooManyTickets));
}

#[test]
fn concert_refuse_la_survente() {
    let existing = [paid(Category::Gradin, 5)];
    assert_eq!(concert().reserve(Category::Gradin, 1, "bob", &existing, NOW), Err(ReserveError::SoldOut));
}

#[test]
fn concert_majore_le_prix_au_dela_de_80_pourcent() {
    let existing = [paid(Category::Gradin, 4)];
    let r = concert().reserve(Category::Gradin, 1, "bob", &existing, NOW).unwrap();
    assert_eq!(r.unit_price_cents, 5400);
}

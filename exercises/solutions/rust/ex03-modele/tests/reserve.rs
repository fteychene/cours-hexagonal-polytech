// Ces tests passent AVANT et doivent toujours passer APRÈS votre refactoring.
use std::time::SystemTime;

use ex03_modele::adapters::memory::{ControllableClock, InMemoryStore};
use ex03_modele::domain::model::{Category, Concert};
use ex03_modele::domain::reserve::{ReserveError, ReserveRequest, reserve_tickets};

fn setup() -> (InMemoryStore, ControllableClock) {
    let concert = Concert {
        id: "c1".into(),
        name: "Test".into(),
        capacity_fosse: 10,
        capacity_gradin: 5,
        base_price_cents: 4500,
    };
    (InMemoryStore::new(vec![concert]), ControllableClock::starting_at(SystemTime::UNIX_EPOCH))
}

fn req(category: Category, quantity: u32) -> ReserveRequest {
    ReserveRequest { concert_id: "c1".into(), category, quantity, buyer_id: "alice".into() }
}

#[test]
fn refuse_plus_de_6_billets() {
    let (mut store, clock) = setup();
    assert_eq!(reserve_tickets(&mut store, &clock, req(Category::Fosse, 7)), Err(ReserveError::TooManyTickets));
}

#[test]
fn refuse_la_survente() {
    let (mut store, clock) = setup();
    reserve_tickets(&mut store, &clock, req(Category::Gradin, 4)).unwrap();
    assert_eq!(reserve_tickets(&mut store, &clock, req(Category::Gradin, 2)), Err(ReserveError::SoldOut));
}

#[test]
fn majore_le_prix_au_dela_de_80_pourcent() {
    let (mut store, clock) = setup();
    reserve_tickets(&mut store, &clock, req(Category::Gradin, 4)).unwrap(); // 4/5 = 80 %
    let r = reserve_tickets(&mut store, &clock, req(Category::Gradin, 1)).unwrap();
    assert_eq!(r.unit_price_cents, 5400);
}

#[test]
fn une_reservation_expiree_libere_ses_places() {
    let (mut store, mut clock) = setup();
    reserve_tickets(&mut store, &clock, req(Category::Gradin, 5)).unwrap();
    clock.advance_minutes(10);
    assert!(reserve_tickets(&mut store, &clock, req(Category::Gradin, 1)).is_ok());
}

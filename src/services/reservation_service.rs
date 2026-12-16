//! Le « service métier », version controller / service / repository classique.
use std::time::{SystemTime, UNIX_EPOCH};

use axum::http::StatusCode;
use rusqlite::Connection;
use uuid::Uuid;

use crate::entities::ReservationEntity;
use crate::repositories::reservation_repository::ReservationRepository;

pub type ServiceResult<T> = Result<T, (StatusCode, String)>;

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64
}

fn db_error(e: rusqlite::Error) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}

pub fn reserve(
    conn: &Connection,
    concert_id: &str,
    category: &str,
    quantity: i64,
    buyer_id: &str,
) -> ServiceResult<ReservationEntity> {
    if quantity < 1 {
        return Err((StatusCode::BAD_REQUEST, "Quantité invalide".into()));
    }
    if quantity > 6 {
        return Err((StatusCode::BAD_REQUEST, "Max 6 billets".into()));
    }

    let repo = ReservationRepository::new(conn);
    let concert = repo
        .find_concert(concert_id)
        .map_err(db_error)?
        .ok_or((StatusCode::NOT_FOUND, "Concert inconnu".to_string()))?;
    let capacity = match category {
        "fosse" => concert.capacity_fosse,
        "gradin" => concert.capacity_gradin,
        _ => return Err((StatusCode::BAD_REQUEST, "Catégorie inconnue".into())),
    };

    let now = now_ms();
    let taken = repo.taken_seats(concert_id, category, now).map_err(db_error)?;
    if taken + quantity > capacity {
        return Err((StatusCode::CONFLICT, "Complet".into()));
    }

    // prix dynamique : +20 % au-delà de 80 % de remplissage
    let surge = taken * 100 >= capacity * 80;
    let unit_price_cents = if surge { concert.base_price_cents * 120 / 100 } else { concert.base_price_cents };

    let reservation = ReservationEntity {
        id: Uuid::new_v4().to_string(),
        concert_id: concert_id.into(),
        category: category.into(),
        quantity,
        buyer_id: buyer_id.into(),
        status: "PENDING".into(),
        unit_price_cents,
        expires_at: now + 10 * 60 * 1000,
        paid_at: None,
    };
    repo.insert(&reservation).map_err(db_error)?;
    Ok(reservation)
}

pub fn pay(conn: &Connection, reservation_id: &str) -> ServiceResult<ReservationEntity> {
    let repo = ReservationRepository::new(conn);
    let mut reservation = repo
        .find(reservation_id)
        .map_err(db_error)?
        .ok_or((StatusCode::NOT_FOUND, "Réservation inconnue".to_string()))?;
    if reservation.status != "PENDING" {
        return Err((StatusCode::CONFLICT, format!("Réservation déjà {}", reservation.status)));
    }
    if reservation.expires_at <= now_ms() {
        reservation.status = "EXPIRED".into();
        repo.update(&reservation).map_err(db_error)?;
        return Err((StatusCode::GONE, "Réservation expirée".into()));
    }

    // « appel » au prestataire de paiement
    println!(
        "[paiement] {} cents débités pour {}",
        reservation.quantity * reservation.unit_price_cents,
        reservation.buyer_id
    );

    reservation.status = "PAID".into();
    reservation.paid_at = Some(now_ms());
    repo.update(&reservation).map_err(db_error)?;

    // « envoi » du mail de confirmation
    println!("[mail] confirmation envoyée à {}", reservation.buyer_id);
    Ok(reservation)
}

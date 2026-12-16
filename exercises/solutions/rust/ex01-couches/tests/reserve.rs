// Corrigé (un parmi d'autres) — et c'est justement le problème.
//
// Le service prend une `&Connection` : pour tester une règle métier, il faut une base.
// On s'en sort avec une base SQLite en mémoire + le schéma… c'est toujours une base.
// Et l'assertion porte sur un code HTTP, pas sur une règle métier.
use axum::http::StatusCode;
use ex01_couches::db::SCHEMA;
use ex01_couches::services::reservation_service::reserve;
use rusqlite::Connection;

#[test]
fn refuse_une_commande_de_7_billets() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(SCHEMA).unwrap();

    let (status, message) = reserve(&conn, "c1", "fosse", 7, "alice").unwrap_err();

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(message, "Max 6 billets");
}
